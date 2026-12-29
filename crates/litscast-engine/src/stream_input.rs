//! Internal helpers of the `stream` source: reconnecting after drops and
//! keeping only a short buffer, so the picture stays close to live. The
//! source opener in `source.rs` drives these with an external helper
//! program (ffmpeg by default) that receives and decodes the stream.

use std::collections::VecDeque;
use std::time::Duration;

use litscast_protocol::stream_input::StreamSource;

use crate::Time;

/// The longest wait between reconnect attempts, in seconds.
pub const MAX_RECONNECT_SECONDS: u32 = 30;

/// The reconnect schedule of one stream source.
///
/// The first drop waits `reconnect_seconds`; each further failure in a row
/// waits twice as long, up to 30 seconds. A connection that comes up resets
/// the wait to `reconnect_seconds`.
#[derive(Debug, Clone)]
pub struct Reconnect {
    base_seconds: u32,
    failures: u32,
}

impl Reconnect {
    pub fn new(settings: &StreamSource) -> Self {
        Self {
            base_seconds: settings.reconnect_seconds.clamp(1, 60),
            failures: 0,
        }
    }

    /// The wait before the next attempt, after the stream dropped or an
    /// attempt failed. Counts one more failure in a row.
    pub fn wait_after_drop(&mut self) -> u32 {
        let doublings = self.failures.min(5);
        let wait = self
            .base_seconds
            .saturating_mul(1 << doublings)
            .min(MAX_RECONNECT_SECONDS);
        self.failures = self.failures.saturating_add(1);
        wait
    }

    /// The stream is up again: the next drop waits as the first one.
    pub fn connected(&mut self) {
        self.failures = 0;
    }

    /// How many failures in a row happened since it was last up.
    pub fn failures(&self) -> u32 {
        self.failures
    }
}

/// A bounded low-latency buffer of time-stamped frames.
///
/// It keeps only frames within `buffer_ms` of the newest one, and at most
/// `max_frames` frames. Reading takes the newest frame that is due and
/// drops the older ones it skipped, so the picture never drifts behind live.
#[derive(Debug, Clone)]
pub struct LowLatencyBuffer<T> {
    span_nanos: u128,
    max_frames: usize,
    frames: VecDeque<(Time, T)>,
}

impl<T> LowLatencyBuffer<T> {
    pub fn new(settings: &StreamSource, max_frames: usize) -> Self {
        Self {
            span_nanos: u128::from(settings.buffer_ms.min(2000)) * 1_000_000,
            max_frames: max_frames.max(1),
            frames: VecDeque::new(),
        }
    }

    /// Adds a frame stamped `at`. Older frames beyond `buffer_ms` or
    /// `max_frames` are dropped; returns how many.
    pub fn push(&mut self, at: Time, frame: T) -> usize {
        let mut dropped = 0;
        while let Some(&(oldest, _)) = self.frames.front() {
            let too_old = at.saturating_since(oldest).as_nanos() > self.span_nanos;
            let too_many = self.frames.len() >= self.max_frames;
            if too_old || too_many {
                self.frames.pop_front();
                dropped += 1;
            } else {
                break;
            }
        }
        self.frames.push_back((at, frame));
        dropped
    }

    /// The newest frame due at `now`, dropping any older due frames it
    /// skipped. `None` when no frame is due yet.
    pub fn take(&mut self, now: Time) -> Option<T> {
        while self.frames.len() >= 2 && self.frames[1].0 <= now {
            self.frames.pop_front();
        }
        let due = self.frames.front().is_some_and(|(at, _)| *at <= now);
        if due {
            self.frames.pop_front().map(|(_, frame)| frame)
        } else {
            None
        }
    }

    pub fn len(&self) -> usize {
        self.frames.len()
    }

    pub fn is_empty(&self) -> bool {
        self.frames.is_empty()
    }

    /// Throw away every waiting frame, as after a drop.
    pub fn clear(&mut self) {
        self.frames.clear();
    }
}

/// Where the receiver is now.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IngestState {
    /// Trying to connect (for the first time, or again after a wait).
    Connecting,
    /// The stream is up and frames arrive.
    Live,
    /// The stream dropped; no new attempt before `retry_at`.
    Reconnecting { retry_at: Time },
}

/// The state of one incoming stream: connecting, live, or waiting to
/// reconnect, with its low-latency frame buffer.
#[derive(Debug, Clone)]
pub struct Ingest<T> {
    reconnect: Reconnect,
    state: IngestState,
    buffer: LowLatencyBuffer<T>,
}

impl<T> Ingest<T> {
    pub fn new(settings: &StreamSource, max_frames: usize) -> Self {
        Self {
            reconnect: Reconnect::new(settings),
            state: IngestState::Connecting,
            buffer: LowLatencyBuffer::new(settings, max_frames),
        }
    }

    pub fn state(&self) -> IngestState {
        self.state
    }

    /// The stream came up: it is live, and the next drop waits as the first.
    pub fn connected(&mut self) {
        self.reconnect.connected();
        self.state = IngestState::Live;
    }

    /// The stream dropped (or an attempt failed) at `now`: drops the waiting
    /// frames and returns the seconds until the next attempt.
    pub fn dropped(&mut self, now: Time) -> u32 {
        let wait = self.reconnect.wait_after_drop();
        self.buffer.clear();
        self.state = IngestState::Reconnecting {
            retry_at: now + Duration::from_secs(u64::from(wait)),
        };
        wait
    }

    /// Whether to try connecting at `now`: always while connecting (until
    /// `connected`), and once the reconnect wait is over.
    pub fn retry_due(&mut self, now: Time) -> bool {
        match self.state {
            IngestState::Connecting => true,
            IngestState::Live => false,
            IngestState::Reconnecting { retry_at } => {
                if now >= retry_at {
                    self.state = IngestState::Connecting;
                    true
                } else {
                    false
                }
            }
        }
    }

    /// Adds a decoded frame stamped `at`; returns how many old ones were dropped.
    pub fn push(&mut self, at: Time, frame: T) -> usize {
        self.buffer.push(at, frame)
    }

    /// The newest frame due at `now`, as [`LowLatencyBuffer::take`].
    pub fn take(&mut self, now: Time) -> Option<T> {
        self.buffer.take(now)
    }

    pub fn buffered(&self) -> usize {
        self.buffer.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use litscast_protocol::stream_input::StreamProtocol;

    fn settings(reconnect_seconds: u32, buffer_ms: u32) -> StreamSource {
        StreamSource {
            url: "srt://studio.local:9000".into(),
            reconnect_seconds,
            buffer_ms,
            ..Default::default()
        }
    }

    fn ms(at: u64) -> Time {
        Time::from_nanos(i64::try_from(at * 1_000_000).unwrap())
    }

    #[test]
    fn reconnect_wait_doubles_to_thirty_seconds_and_resets_when_live() {
        let source = settings(2, 200);
        assert!(source.problem().is_none());
        assert_eq!(
            litscast_protocol::stream_input::StreamSource {
                url: "rtmp://host/live".into(),
                ..source.clone()
            }
            .protocol(),
            Some(StreamProtocol::Rtmp)
        );

        let mut reconnect = Reconnect::new(&source);
        let waits: Vec<u32> = (0..7).map(|_| reconnect.wait_after_drop()).collect();
        assert_eq!(waits, [2, 4, 8, 16, 30, 30, 30]);
        assert_eq!(reconnect.failures(), 7);
        reconnect.connected();
        assert_eq!(reconnect.wait_after_drop(), 2);

        // A large base is held at 30 seconds.
        let mut slow = Reconnect::new(&settings(60, 200));
        assert_eq!(slow.wait_after_drop(), 30);
        assert_eq!(slow.wait_after_drop(), 30);
    }

    #[test]
    fn low_latency_buffer_drops_old_frames_and_skips_to_the_newest() {
        let mut buffer = LowLatencyBuffer::new(&settings(2, 100), 8);
        assert_eq!(buffer.push(ms(0), "a"), 0);
        assert_eq!(buffer.push(ms(50), "b"), 0);
        // 150 ms is more than 100 ms after the frame at 0.
        assert_eq!(buffer.push(ms(150), "c"), 1);
        assert_eq!(buffer.len(), 2);
        // At 150 ms both b and c are due: only c is shown, b is skipped.
        assert_eq!(buffer.take(ms(150)), Some("c"));
        assert!(buffer.is_empty());
        // Nothing is due before its time.
        assert_eq!(buffer.push(ms(100), "d"), 0);
        assert_eq!(buffer.take(ms(50)), None);
        assert_eq!(buffer.take(ms(100)), Some("d"));

        // The frame count also bounds the buffer.
        let mut small = LowLatencyBuffer::new(&settings(2, 2000), 2);
        assert_eq!(small.push(ms(0), 1), 0);
        assert_eq!(small.push(ms(10), 2), 0);
        assert_eq!(small.push(ms(20), 3), 1);
        assert_eq!(small.len(), 2);
        assert_eq!(small.take(ms(15)), Some(2));
        assert_eq!(small.take(ms(20)), Some(3));
        assert!(small.is_empty());
    }

    #[test]
    fn ingest_reconnects_after_a_drop_and_clears_the_buffer() {
        let mut ingest = Ingest::new(&settings(2, 200), 8);
        assert_eq!(ingest.state(), IngestState::Connecting);
        assert!(ingest.retry_due(ms(0)));
        ingest.connected();
        assert_eq!(ingest.state(), IngestState::Live);
        assert!(!ingest.retry_due(ms(100)));
        ingest.push(ms(1000), "a");
        ingest.push(ms(1050), "b");
        assert_eq!(ingest.take(ms(1050)), Some("b"));
        ingest.push(ms(1100), "c");
        assert_eq!(ingest.buffered(), 1);

        // Drop at 2 s: wait 2 s, lose the waiting frame.
        assert_eq!(ingest.dropped(ms(2000)), 2);
        assert_eq!(
            ingest.state(),
            IngestState::Reconnecting {
                retry_at: ms(4000)
            }
        );
        assert_eq!(ingest.buffered(), 0);
        assert!(!ingest.retry_due(ms(3999)));
        assert!(ingest.retry_due(ms(4000)));
        assert_eq!(ingest.state(), IngestState::Connecting);
        // The attempt fails before coming up: the wait doubles.
        assert_eq!(ingest.dropped(ms(4000)), 4);
        assert!(!ingest.retry_due(ms(7999)));
        assert!(ingest.retry_due(ms(8000)));
        // Once live again, the next drop waits the base time again.
        ingest.connected();
        assert_eq!(ingest.dropped(ms(9000)), 2);
        assert_eq!(ingest.dropped(ms(11000)), 4);
    }
}
