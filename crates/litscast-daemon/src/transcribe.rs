//! Local speech-to-text helper (`transcribe_start`, `transcribe_stop`,
//! `transcribe_status`): runs a separate program the user chooses (for
//! example a local Whisper build) with the program mix on stdin, and stores
//! each caption line it writes on stdout under a data key that `subtitle`
//! sources show.

use std::collections::BTreeMap;
use std::io::{BufRead, BufReader, Read, Write};
use std::process::{Child, Command, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::thread;
use std::time::Duration;

use litscast_engine::SAMPLE_RATE;
use litscast_protocol::api::RpcError;
use litscast_protocol::transcribe::{
    MAX_CAPTION_CHARS, TranscribeStartParams, TranscribeStatus,
};
use parking_lot::Mutex;
use serde_json::Value;

use crate::Daemon;

/// The rate (and mono, 16-bit samples) a speech recogniser reads.
const INPUT_RATE: u32 = 16_000;

/// How many program mix chunks the helper may fall behind.
const AUDIO_DEPTH: usize = 64;

/// The speech-to-text helper: its newest status and, while it runs, what
/// stops it.
#[derive(Default)]
pub(crate) struct Transcriber {
    status: Arc<Mutex<TranscribeStatus>>,
    running: Mutex<Option<Running>>,
    /// The current run's number. A stopped run's threads see it change and
    /// leave the next run's status and caption alone.
    generation: Arc<AtomicU64>,
}

struct Running {
    stop: Arc<AtomicBool>,
    child: Arc<Mutex<Child>>,
}

fn wrong(message: impl Into<String>) -> RpcError {
    RpcError {
        code: RpcError::WRONG_STATE,
        message: message.into(),
    }
}

fn failed(message: impl Into<String>) -> RpcError {
    RpcError {
        code: RpcError::FAILED,
        message: message.into(),
    }
}

/// Longest helper line kept. A caption is at most
/// [`MAX_CAPTION_CHARS`] characters; this leaves room for multi-byte
/// characters and a timestamp prefix, and anything past it is discarded
/// up to the newline instead of being buffered without bound (a helper
/// that never prints a newline must not grow litscastd's memory).
const MAX_LINE_BYTES: usize = 8192;

/// The next line from `reader`, at most [`MAX_LINE_BYTES`] bytes of it,
/// with the rest of an over-long line skipped. `None` at end of input.
fn next_line(reader: &mut BufReader<impl Read>) -> Option<String> {
    let mut kept: Vec<u8> = Vec::new();
    let mut skipping = false;
    loop {
        let chunk = match reader.fill_buf() {
            Ok(chunk) => chunk,
            Err(error) if error.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(_) => break,
        };
        if chunk.is_empty() {
            break;
        }
        let end = chunk.iter().position(|byte| *byte == b'\n');
        let take = end.map_or(chunk.len(), |at| at + 1);
        if !skipping {
            let room = MAX_LINE_BYTES.saturating_sub(kept.len());
            kept.extend_from_slice(&chunk[..take.min(room)]);
            skipping = take > room;
        }
        reader.consume(take);
        if end.is_some() {
            return Some(String::from_utf8_lossy(&kept).into_owned());
        }
    }
    (!kept.is_empty()).then(|| String::from_utf8_lossy(&kept).into_owned())
}

/// Cut `text` to at most `max` characters, ending with `…` if cut.
fn short(text: &str, max: usize) -> String {
    if text.chars().count() <= max {
        return text.to_string();
    }
    let mut out: String = text.chars().take(max.saturating_sub(1)).collect();
    out.push('…');
    out
}

/// Turn stereo interleaved samples at [`SAMPLE_RATE`] into 16 kHz mono
/// signed 16-bit little-endian PCM, carrying leftover samples into the next
/// chunk. The rate is divided down by averaging each group of samples.
fn resample_to_pcm(carry: &mut Vec<f32>, samples: &[f32]) -> Vec<u8> {
    const STEP: usize = (SAMPLE_RATE / INPUT_RATE) as usize;
    debug_assert!(STEP >= 1 && SAMPLE_RATE % INPUT_RATE == 0);
    for frame in samples.chunks_exact(2) {
        carry.push((frame[0] + frame[1]) * 0.5);
    }
    let count = carry.len() / STEP;
    if count == 0 {
        return Vec::new();
    }
    let mut pcm = Vec::with_capacity(count * 2);
    for group in carry[..count * STEP].chunks_exact(STEP) {
        let mean = group.iter().sum::<f32>() / STEP as f32;
        let value = (mean.clamp(-1.0, 1.0) * f32::from(i16::MAX)).round() as i16;
        pcm.extend_from_slice(&value.to_le_bytes());
    }
    carry.drain(..count * STEP);
    pcm
}

impl Daemon {
    pub(super) fn transcribe_start(
        &self,
        params: TranscribeStartParams,
    ) -> Result<TranscribeStatus, RpcError> {
        if let Some(problem) = params.problem() {
            return Err(RpcError {
                code: RpcError::INVALID_PARAMS,
                message: problem,
            });
        }
        // Refuse a second helper; forget one that already ended.
        {
            let mut running = self.transcribe.running.lock();
            if running.is_some() {
                if self.transcribe.status.lock().running {
                    return Err(wrong(
                        "a transcriber is already running; stop it first (`litscast transcribe \
                         stop`, or MCP's transcribe_stop)",
                    ));
                }
                *running = None;
            }
        }
        let engine = self.state.read().engine.clone().ok_or_else(|| {
            wrong(
                "the live engine isn't running: open a preview or start recording or streaming, \
                 then start the transcriber",
            )
        })?;
        let feed = engine
            .program_audio(AUDIO_DEPTH)
            .map_err(|message| failed(format!("the engine can't share its program sound: {message}")))?;
        let mut child = Command::new(&params.command)
            .args(&params.args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|err| {
                failed(format!(
                    "couldn't start {:?}: {err}",
                    params.command
                ))
            })?;
        let pid = child.id();
        let stdin = child.stdin.take();
        let stdout = child.stdout.take();
        let stderr = child.stderr.take();
        let child = Arc::new(Mutex::new(child));
        let stop = Arc::new(AtomicBool::new(false));
        let status = self.transcribe.status.clone();
        let generation = self.transcribe.generation.fetch_add(1, Ordering::SeqCst) + 1;
        *status.lock() = TranscribeStatus {
            running: true,
            command: Some(params.command.clone()),
            args: params.args.clone(),
            key: Some(params.key.clone()),
            pid: Some(pid),
            ..TranscribeStatus::default()
        };
        if let Some(stderr) = stderr {
            let status = status.clone();
            let _ = thread::Builder::new()
                .name("transcribe-stderr".into())
                .spawn(move || {
                    let mut reader = BufReader::new(stderr);
                    while let Some(line) = next_line(&mut reader) {
                        let line = line.trim();
                        if line.is_empty() {
                            continue;
                        }
                        status.lock().last_error = Some(short(line, MAX_CAPTION_CHARS));
                    }
                });
        }
        {
            let status = status.clone();
            let key = params.key.clone();
            let stop = stop.clone();
            let store = self.data.store.clone();
            let running = self.transcribe.generation.clone();
            let _ = thread::Builder::new()
                .name("transcribe-captions".into())
                .spawn(move || {
                    if let Some(stdout) = stdout {
                        let mut reader = BufReader::new(stdout);
                        while let Some(line) = next_line(&mut reader) {
                            if stop.load(Ordering::SeqCst)
                                || running.load(Ordering::SeqCst) != generation
                            {
                                break;
                            }
                            let line = line.trim();
                            if line.is_empty() {
                                continue;
                            }
                            let caption = short(line, MAX_CAPTION_CHARS);
                            let mut values = BTreeMap::new();
                            values.insert(key.clone(), Value::String(caption.clone()));
                            let _ = store.set(values, Some(false));
                            let mut current = status.lock();
                            current.captions += 1;
                            current.last_caption = Some(caption);
                        }
                    }
                    // A stopped run leaves the next run's caption and status.
                    if running.load(Ordering::SeqCst) == generation {
                        let _ = store.delete(std::slice::from_ref(&key));
                        let mut current = status.lock();
                        current.running = false;
                        current.pid = None;
                    }
                });
        }
        if let Some(mut stdin) = stdin {
            let stop = stop.clone();
            let _ = thread::Builder::new()
                .name("transcribe-audio".into())
                .spawn(move || {
                    let mut carry: Vec<f32> = Vec::new();
                    while !stop.load(Ordering::SeqCst) {
                        match feed.recv_timeout(Duration::from_millis(100)) {
                            Ok(samples) => {
                                let pcm = resample_to_pcm(&mut carry, &samples);
                                if pcm.is_empty() {
                                    continue;
                                }
                                if stdin.write_all(&pcm).and_then(|()| stdin.flush()).is_err() {
                                    break;
                                }
                            }
                            Err(std::sync::mpsc::RecvTimeoutError::Timeout) => continue,
                            Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => break,
                        }
                    }
                    // Close the helper's input so it ends on its own.
                    drop(stdin);
                });
        }
        *self.transcribe.running.lock() = Some(Running {
            stop,
            child,
        });
        Ok(status.lock().clone())
    }

    pub(super) fn transcribe_stop(&self) -> TranscribeStatus {
        let running = self.transcribe.running.lock().take();
        if let Some(running) = running {
            self.transcribe.generation.fetch_add(1, Ordering::SeqCst);
            running.stop.store(true, Ordering::SeqCst);
            {
                let mut child = running.child.lock();
                let _ = child.kill();
                let _ = child.wait();
            }
            if let Some(key) = self.transcribe.status.lock().key.clone() {
                let _ = self.data.store.delete(&[key]);
            }
            let mut status = self.transcribe.status.lock();
            status.running = false;
            status.pid = None;
        }
        self.transcribe.status.lock().clone()
    }

    pub(super) fn transcribe_status(&self) -> TranscribeStatus {
        self.transcribe.status.lock().clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    use std::time::Instant;

    use litscast_engine::record::{ProgramAudioFeed, SessionControl};
    use litscast_protocol::Setup;

    use crate::LiveEngine;

    #[test]
    fn helper_lines_are_bounded_and_the_next_line_survives() {
        let mut input = vec![b'x'; MAX_LINE_BYTES * 3];
        input.push(b'\n');
        input.extend_from_slice("segona línia\n".as_bytes());
        input.extend_from_slice(b"no newline at end");
        let mut reader = BufReader::new(std::io::Cursor::new(input));
        let first = next_line(&mut reader).unwrap();
        assert_eq!(first.len(), MAX_LINE_BYTES);
        assert_eq!(next_line(&mut reader).unwrap(), "segona línia\n");
        assert_eq!(next_line(&mut reader).unwrap(), "no newline at end");
        assert_eq!(next_line(&mut reader), None);
    }

    struct TestEngine(litscast_engine::record::Engine<crate::mic_watch::tests::FakeMicPlatform>);

    impl LiveEngine for TestEngine {
        fn program_audio(&self, depth: usize) -> Result<ProgramAudioFeed, String> {
            self.0
                .program_audio_feed(depth)
                .map_err(|error| error.to_string())
        }
        fn stop(&self) {
            self.0.stop();
        }
        fn update(&self, _setup: &Setup, _revision: u64) -> Result<(), String> {
            Ok(())
        }
        fn info(&self) -> litscast_protocol::api::EngineInfo {
            unreachable!()
        }
        fn levels(&self) -> Vec<litscast_protocol::api::AudioLevel> {
            Vec::new()
        }
        fn silent_sources(&self) -> std::collections::HashSet<String> {
            Default::default()
        }
        fn reconcile_gen(&self) -> u64 {
            1
        }
        fn wait_sources(&self, _ids: &[String], _min_gen: u64, _timeout: Duration) -> bool {
            true
        }
        fn wait_levels(&self, _timeout: Duration) {}
        fn program_failure(&self) -> Option<String> {
            None
        }
        fn canvas_stopped(&self, _canvas: litscast_protocol::CanvasId) -> Option<String> {
            None
        }
        fn on_air_since(&self, _id: &str) -> Option<litscast_engine::Time> {
            None
        }
        fn control(&self) -> Arc<SessionControl> {
            Arc::new(SessionControl::default())
        }
        fn set_preview(&self, _scene: Option<String>) {}
        fn reopen(&self, _id: &str) -> bool {
            false
        }
        fn recording_uses(&self, _id: &str) -> bool {
            false
        }
        fn frame_jpeg(
            &self,
            _target: &str,
            _after: Option<u64>,
            _timeout: Duration,
            _max_width: Option<u32>,
            _quality: f32,
            _fps: Option<u32>,
        ) -> Result<Option<litscast_engine::record::JpegFrame>, String> {
            unreachable!()
        }
        fn monitor_h264_constrained_high(&self) -> bool {
            false
        }
        fn frames(
            &self,
            _target: &str,
            _max_width: Option<u32>,
            _fps: u32,
            _profile: litscast_protocol::api::H264Profile,
        ) -> Result<litscast_engine::record::FrameFeed, String> {
            unreachable!()
        }
        fn opus(&self) -> Result<litscast_engine::record::OpusFeed, String> {
            unreachable!()
        }
        fn shared_frames(
            &self,
            _target: &str,
            _max_size: (Option<u32>, Option<u32>),
            _fps: u32,
            _slots: u32,
            _filtered: bool,
        ) -> Result<litscast_engine::record::SharedFeed<litscast_surfaces::Surface>, String> {
            unreachable!()
        }
        fn record(
            &self,
            _options: &litscast_engine::record::RecordOptions,
        ) -> Result<litscast_protocol::api::Report, anyhow::Error> {
            unreachable!()
        }
        fn resolved(&self) -> Option<litscast_protocol::api::Resolved> {
            None
        }
        fn canvas_refusal(&self, _canvas: &litscast_protocol::Canvas) -> Option<String> {
            None
        }
        fn stream(
            &self,
            _id: &str,
            _settings: litscast_protocol::stream::StreamSettings,
            _key: String,
            _on_change: litscast_engine::stream::OnChange,
        ) -> Result<litscast_engine::stream::Stream, anyhow::Error> {
            unreachable!()
        }
        fn stream_canvas(
            &self,
            _canvas: litscast_protocol::CanvasId,
            _id: &str,
            _settings: litscast_protocol::stream::StreamSettings,
            _key: String,
            _on_change: litscast_engine::stream::OnChange,
        ) -> Result<litscast_engine::stream::Stream, anyhow::Error> {
            unreachable!()
        }
        fn switch_canvas_scene(
            &self,
            _canvas: litscast_protocol::CanvasId,
            _at: litscast_engine::Time,
            _scene: String,
            _transition: litscast_protocol::Transition,
        ) -> Result<Option<(u32, f64)>, String> {
            unreachable!()
        }
        fn canvas_scene(&self, _canvas: litscast_protocol::CanvasId) -> Option<String> {
            None
        }
        fn set_canvas_preview(
            &self,
            _canvas: litscast_protocol::CanvasId,
            _scene: Option<String>,
        ) -> Result<(), String> {
            Ok(())
        }
        fn resolved_canvas(
            &self,
            _canvas: litscast_protocol::CanvasId,
        ) -> Option<litscast_protocol::api::Resolved> {
            None
        }
        fn setup_refusal(&self, _setup: &Setup) -> Option<litscast_protocol::Issue> {
            None
        }
        fn virtual_camera(
            &self,
            _on_change: litscast_engine::record::OnCameraChange,
        ) -> Result<litscast_engine::record::VirtualCamera, anyhow::Error> {
            unreachable!()
        }
        fn replay(
            &self,
            _canvas: litscast_protocol::CanvasId,
            _settings: &litscast_protocol::replay::ReplaySettings,
            _stream: Option<&litscast_protocol::stream::StreamSettings>,
            _on_change: litscast_engine::replay::OnChange,
        ) -> Result<litscast_engine::replay::ReplayBuffer, anyhow::Error> {
            unreachable!()
        }
        fn wait_covered(&self, _limit: Duration) -> litscast_engine::cover::CoverShown {
            unreachable!()
        }
    }

    /// The `caption_helper` example next to the test binary.
    fn helper_program() -> PathBuf {
        let exe = std::env::current_exe().unwrap();
        let profile = exe
            .ancestors()
            .find(|dir| {
                matches!(
                    dir.file_name().and_then(|name| name.to_str()),
                    Some("debug" | "release")
                )
            })
            .expect("the test binary is under target/debug or target/release");
        let path = profile
            .join("examples")
            .join(format!("caption_helper{}", std::env::consts::EXE_SUFFIX));
        assert!(
            path.exists(),
            "build the caption_helper example first: {}",
            path.display()
        );
        path
    }

    fn wait_for(limit: Duration, mut check: impl FnMut() -> bool) -> bool {
        let end = Instant::now() + limit;
        loop {
            if check() {
                return true;
            }
            if Instant::now() >= end {
                return false;
            }
            thread::sleep(Duration::from_millis(20));
        }
    }

    #[test]
    #[ignore = "slow: starts the live engine and a helper process"]
    fn live_engine_audio_reaches_a_real_program_and_its_caption_clears_on_stop() {
        let dir = std::env::temp_dir().join(format!(
            "litscast-transcribe-{}",
            crate::callers::session_token(0)
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let setup = Setup::from_value(serde_json::json!({
            "version": 1,
            "name": "transcribe-test",
            "canvas": {"width": 64, "height": 64, "fps": 30},
            "sources": [{"id": "beep", "kind": "tone", "audio": {"follow_scene": true}}],
            "scenes": [{"id": "main", "items": [{"source": "beep"}]}],
            "recording": {
                "folder": dir.display().to_string(),
                "program": {"encoder": {"codec": "h264"}, "audio": ["beep"]}
            }
        }))
        .unwrap();

        let (opened, _opened_rx) = std::sync::mpsc::channel();
        let now = Arc::new(std::sync::atomic::AtomicI64::new(0));
        let platform = crate::mic_watch::tests::FakeMicPlatform {
            opened,
            now: now.clone(),
        };
        // The platform's clock advances in real time, like a live engine's.
        let stop_clock = Arc::new(AtomicBool::new(false));
        let clock = {
            let stop_clock = stop_clock.clone();
            let origin = Instant::now();
            thread::spawn(move || {
                while !stop_clock.load(Ordering::SeqCst) {
                    now.store(origin.elapsed().as_nanos() as i64, Ordering::SeqCst);
                    thread::sleep(Duration::from_millis(2));
                }
            })
        };

        let daemon = Arc::new(Daemon::default());
        let control = Arc::new(SessionControl::with_data(daemon.data.store.clone()));
        let engine = litscast_engine::record::Engine::start(&platform, &setup, Some(control), None)
            .expect("the engine starts on the fake platform");
        let engine = Arc::new(TestEngine(engine));
        daemon.state.lock().engine = Some(engine.clone());

        let program = helper_program();
        let params = |key: &str| TranscribeStartParams {
            command: program.display().to_string(),
            args: Vec::new(),
            key: key.to_string(),
        };
        let wait = Duration::from_secs(20);
        let caption = |daemon: &Daemon| {
            daemon
                .data
                .store
                .get("subtitle")
                .and_then(|value| value.as_str().map(str::to_string))
        };

        // Start a helper that only writes a line once it hears the engine's tone.
        let started = daemon.transcribe_start(params("subtitle")).unwrap();
        assert!(started.running);
        assert!(
            wait_for(wait, || caption(&daemon).as_deref() == Some("Hola des del motor")),
            "first caption never came; status: {:?}",
            daemon.transcribe_status()
        );
        assert!(
            wait_for(wait, || caption(&daemon).as_deref() == Some("Segona línia")),
            "the caption did not update; status: {:?}",
            daemon.transcribe_status()
        );
        let status = daemon.transcribe_status();
        assert!(status.captions >= 2, "{status:?}");
        assert_eq!(status.last_caption.as_deref(), Some("Segona línia"));

        // Stopping clears the caption and the data key.
        let stopped = daemon.transcribe_stop();
        assert!(!stopped.running);
        assert!(stopped.pid.is_none());
        assert_eq!(caption(&daemon), None, "the caption must be cleared on stop");

        // A stopped run's closing threads must not clear the next run's caption
        // or mark the next run stopped.
        let _ = daemon.transcribe_start(params("subtitle")).unwrap();
        assert!(
            wait_for(wait, || caption(&daemon).is_some()),
            "the second run gave no caption; status: {:?}",
            daemon.transcribe_status()
        );
        thread::sleep(Duration::from_millis(300));
        assert!(
            caption(&daemon).is_some(),
            "the stopped run cleared the new caption"
        );
        assert!(
            daemon.transcribe_status().running,
            "the stopped run marked the new run stopped"
        );
        let stopped = daemon.transcribe_stop();
        assert!(!stopped.running);
        assert_eq!(caption(&daemon), None, "the second stop must clear the caption");

        daemon.state.lock().engine = None;
        engine.stop();
        stop_clock.store(true, Ordering::SeqCst);
        clock.join().unwrap();
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn stereo_48k_becomes_16k_mono_pcm() {
        // 48 kHz: three mono samples make one at 16 kHz.
        let mut carry = Vec::new();
        let mut samples = Vec::new();
        for _ in 0..6 {
            samples.push(0.5_f32);
            samples.push(0.25_f32);
        }
        let pcm = resample_to_pcm(&mut carry, &samples);
        assert_eq!(pcm.len(), 4, "two 16 kHz samples");
        let first = i16::from_le_bytes([pcm[0], pcm[1]]);
        let second = i16::from_le_bytes([pcm[2], pcm[3]]);
        assert_eq!(first, (0.375 * f32::from(i16::MAX)).round() as i16);
        assert_eq!(second, first);
        assert!(carry.is_empty());

        // Leftovers stay for the next chunk.
        let mut carry = Vec::new();
        assert!(resample_to_pcm(&mut carry, &[0.0, 0.0, 0.0, 0.0]).is_empty());
        assert_eq!(carry.len(), 2);
        let pcm = resample_to_pcm(&mut carry, &[1.0, 1.0]);
        assert_eq!(pcm.len(), 2);
        assert!(carry.is_empty());
    }

    #[test]
    fn status_lines_are_cut_with_an_ellipsis() {
        assert_eq!(short("Hola", 10), "Hola");
        let cut = short(&"a".repeat(10), 5);
        assert_eq!(cut.chars().count(), 5);
        assert!(cut.ends_with('…'));
    }
}
