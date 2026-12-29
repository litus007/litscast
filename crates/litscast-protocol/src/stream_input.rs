//! Receiving a live stream from another studio (SRT, RTMP or WHIP) with
//! an external helper program (ffmpeg by default).
//!
//! The helper gets the stream URL where its arguments have `{url}`, or as
//! its last argument if none has it. It writes raw frames to its standard
//! output: `width` × `height` pixels, RGBA, one byte per channel, top to
//! bottom, one after another at `fps`. With `receive_audio = true` it also
//! writes sound to its standard error as signed 16-bit little-endian PCM at
//! 48000 Hz (the helper must send it to `pipe:2`, for example with
//! `-f s16le -ar 48000 -ac 2 pipe:2`). The source shows the newest frame
//! and drops the ones it skipped, so the picture stays close to live. It
//! starts the helper again after a drop.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::Issues;

/// The protocol an incoming stream uses, which the URL names.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum StreamProtocol {
    /// Secure Reliable Transport: `srt://host:port`.
    Srt,
    /// RTMP or RTMPS: `rtmp://host/app/key` or `rtmps://...`.
    Rtmp,
    /// WebRTC ingest by WHIP: an `http://` or `https://` URL.
    Whip,
}

fn default_command() -> String {
    "ffmpeg".into()
}

fn reconnect_seconds() -> u32 {
    2
}

fn buffer_ms() -> u32 {
    200
}

fn width() -> u32 {
    1280
}

fn height() -> u32 {
    720
}

fn fps() -> u32 {
    30
}

fn audio_channels() -> u32 {
    2
}

/// Receives a live stream from another computer: SRT, RTMP or WHIP.
///
/// Litscast runs an external helper program (`ffmpeg` by default) with the
/// URL as its last argument. The helper writes raw RGBA frames to its
/// standard output at `width` × `height` and `fps`; Litscast shows the
/// newest one.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct StreamSource {
    /// Where the stream comes from. Its start names the protocol:
    /// `srt://host:port` for SRT, `rtmp://...` or `rtmps://...` for RTMP,
    /// and `http://...` or `https://...` for WHIP.
    pub url: String,
    /// The helper program that receives the stream, with its path if it
    /// isn't in PATH. It writes raw RGBA frames to its standard output.
    #[serde(default = "default_command")]
    pub command: String,
    /// Arguments passed to the helper, like the ffmpeg flags that make it
    /// write raw RGBA frames at the right size and rate (see the setup
    /// guide). `{url}` in an argument is replaced by `url`; if no argument
    /// has it, `url` is passed as the last argument.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub args: Vec<String>,
    /// The frame's width in pixels: 16 to 7680 (default 1280).
    #[serde(default = "width")]
    pub width: u32,
    /// The frame's height in pixels: 16 to 4320 (default 720).
    #[serde(default = "height")]
    pub height: u32,
    /// Frames per second the helper writes: 1 to 120 (default 30).
    #[serde(default = "fps")]
    pub fps: u32,
    /// Seconds to wait before starting the helper again after a drop: 1 to
    /// 60 (default 2). The wait doubles after each failure, up to 30
    /// seconds, and goes back to this once frames arrive.
    #[serde(default = "reconnect_seconds")]
    pub reconnect_seconds: u32,
    /// Milliseconds of frames to keep: 0 to 2000 (default 200). Smaller is
    /// lower latency; larger hides network jitter.
    #[serde(default = "buffer_ms")]
    pub buffer_ms: u32,
    /// Receive sound too. The helper writes signed 16-bit little-endian PCM
    /// at 48000 Hz to its standard error (`pipe:2`), like the ffmpeg
    /// arguments in the setup guide.
    #[serde(default)]
    pub receive_audio: bool,
    /// Sound channels the helper writes: 1 (mono) or 2 (stereo, default).
    #[serde(default = "audio_channels")]
    pub audio_channels: u32,
}

impl Default for StreamSource {
    fn default() -> Self {
        Self {
            url: String::new(),
            command: default_command(),
            args: Vec::new(),
            width: width(),
            height: height(),
            fps: fps(),
            reconnect_seconds: reconnect_seconds(),
            buffer_ms: buffer_ms(),
            receive_audio: false,
            audio_channels: audio_channels(),
        }
    }
}

impl crate::source::Kind for StreamSource {
    const VIDEO: bool = true;

    fn audio(&self) -> bool {
        self.receive_audio
    }

    fn check(&self, path: &str, issues: &mut Issues) {
        if let Some(problem) = self.problem() {
            let (field, message) = problem.split_once(": ").unwrap_or(("url", &problem));
            issues.add(format!("{path}.{field}"), message.to_string());
        }
    }
}

impl StreamSource {
    /// The protocol the URL names, or `None` if its start names none.
    pub fn protocol(&self) -> Option<StreamProtocol> {
        let url = self.url.trim().to_ascii_lowercase();
        if url.starts_with("srt://") {
            Some(StreamProtocol::Srt)
        } else if url.starts_with("rtmp://") || url.starts_with("rtmps://") {
            Some(StreamProtocol::Rtmp)
        } else if url.starts_with("http://") || url.starts_with("https://") {
            Some(StreamProtocol::Whip)
        } else {
            None
        }
    }

    /// Why the settings can't be used, naming the field; `None` if they can.
    pub fn problem(&self) -> Option<String> {
        let url = self.url.trim();
        if url.is_empty() {
            return Some("url: give the stream's URL".into());
        }
        if url.chars().any(|c| c.is_whitespace() || c == '\0') {
            return Some("url: must not contain spaces or NUL bytes".into());
        }
        if self.protocol().is_none() {
            return Some(
                "url: must start with srt://, rtmp://, rtmps://, http:// or https://".into(),
            );
        }
        if self.command.trim().is_empty() {
            return Some("command: give the program that receives the stream".into());
        }
        if self.command.contains('\0') {
            return Some("command: must not contain NUL bytes".into());
        }
        for (i, arg) in self.args.iter().enumerate() {
            if arg.contains('\0') {
                return Some(format!("args[{i}]: must not contain NUL bytes"));
            }
        }
        if !(16..=7680).contains(&self.width) {
            return Some("width: must be from 16 to 7680".into());
        }
        if !(16..=4320).contains(&self.height) {
            return Some("height: must be from 16 to 4320".into());
        }
        if !(1..=120).contains(&self.fps) {
            return Some("fps: must be from 1 to 120".into());
        }
        if !(1..=60).contains(&self.reconnect_seconds) {
            return Some("reconnect_seconds: must be from 1 to 60".into());
        }
        if self.buffer_ms > 2000 {
            return Some("buffer_ms: must be from 0 to 2000".into());
        }
        if !(1..=2).contains(&self.audio_channels) {
            return Some("audio_channels: must be 1 or 2".into());
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stream_source_defaults_protocols_and_checks() {
        let mut source: StreamSource =
            serde_json::from_str(r#"{"url":"srt://studio.local:9000"}"#).unwrap();
        assert_eq!(source.command, "ffmpeg");
        assert!(source.args.is_empty());
        assert_eq!((source.width, source.height, source.fps), (1280, 720, 30));
        assert_eq!(source.reconnect_seconds, 2);
        assert_eq!(source.buffer_ms, 200);
        assert!(!source.receive_audio);
        assert_eq!(source.audio_channels, 2);
        assert!(!crate::source::SourceKind::Stream(source.clone()).has_audio());
        assert_eq!(source.protocol(), Some(StreamProtocol::Srt));
        assert!(source.problem().is_none());

        source.receive_audio = true;
        assert!(crate::source::SourceKind::Stream(source.clone()).has_audio());
        source.audio_channels = 3;
        assert!(source.problem().unwrap().starts_with("audio_channels:"));
        source.audio_channels = 1;
        assert!(source.problem().is_none());
        source.receive_audio = false;
        source.audio_channels = 2;

        for (url, protocol) in [
            ("rtmp://ingest.local/live/key", StreamProtocol::Rtmp),
            ("rtmps://ingest.local/live/key", StreamProtocol::Rtmp),
            ("https://studio.local/whip/endpoint", StreamProtocol::Whip),
        ] {
            source.url = url.into();
            assert_eq!(source.protocol(), Some(protocol), "{url}");
            assert!(source.problem().is_none(), "{url}");
        }

        for (url, field) in [
            ("", "url:"),
            ("udp://studio.local:9000", "url:"),
            ("rtmp://bad url/live", "url:"),
        ] {
            source.url = url.into();
            assert!(source.problem().unwrap().starts_with(field), "{url}");
        }

        source.url = "srt://studio.local:9000".into();
        source.reconnect_seconds = 0;
        assert!(source.problem().unwrap().starts_with("reconnect_seconds:"));
        source.reconnect_seconds = 61;
        assert!(source.problem().unwrap().starts_with("reconnect_seconds:"));
        source.reconnect_seconds = 2;
        source.buffer_ms = 2001;
        assert!(source.problem().unwrap().starts_with("buffer_ms:"));
        source.buffer_ms = 200;
        source.command.clear();
        assert!(source.problem().unwrap().starts_with("command:"));
        source.command = "ffmpeg".into();
        source.args = vec!["bad\0arg".into()];
        assert!(source.problem().unwrap().starts_with("args[0]:"));
        source.args.clear();
        source.width = 8;
        assert!(source.problem().unwrap().starts_with("width:"));
        source.width = 1280;
        source.height = 5000;
        assert!(source.problem().unwrap().starts_with("height:"));
        source.height = 720;
        source.fps = 0;
        assert!(source.problem().unwrap().starts_with("fps:"));
    }
}
