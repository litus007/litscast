//! The replay buffer (G.2): the last seconds of the encoded program kept in
//! memory while it runs, saved to a file on request, like OBS's. Its
//! settings are `recording.replay` in a setup (the profile's), and
//! `replay_status` reports what it holds. Each canvas has a buffer of its
//! own (`canvas` in the methods' params; the main one by default): the
//! vertical canvas's keeps its program with the same settings.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::{CanvasId, Issues};

/// Which canvas's replay buffer `replay_start`, `replay_stop`,
/// `replay_save` and `replay_status` mean.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ReplayParams {
    /// `main` (the default: the program) or `vertical` (the setup's
    /// vertical canvas's program, kept with the same
    /// `recording.replay` settings, as its own buffer). One canvas's
    /// buffer starts, stops and saves without touching the other's.
    #[serde(default, skip_serializing_if = "CanvasId::is_main")]
    pub canvas: CanvasId,
}

impl ReplayParams {
    /// The params for `canvas`: none for the main one, as before canvases.
    pub fn of(canvas: CanvasId) -> Option<Self> {
        (!canvas.is_main()).then_some(Self { canvas })
    }
}

/// What `replay_save` writes about a clip: a title, a description and
/// tags, published as `<clip>.clip.json` beside the saved file.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ClipMetadata {
    /// The clip's title.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// The clip's description.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// The clip's tags, without repeats.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<String>,
}

/// Longest clip title, in characters.
pub const MAX_TITLE_CHARS: usize = 200;
/// Longest clip description, in characters.
pub const MAX_DESCRIPTION_CHARS: usize = 5000;
/// Most tags one clip may have.
pub const MAX_TAGS: usize = 30;
/// Longest tag, in characters.
pub const MAX_TAG_CHARS: usize = 50;

impl ClipMetadata {
    /// Trim every field, drop empty ones and repeated tags (ignoring case).
    pub fn cleaned(&self) -> Self {
        let text = |value: &Option<String>| {
            value
                .as_deref()
                .map(str::trim)
                .filter(|value| !value.is_empty())
                .map(str::to_string)
        };
        let mut tags: Vec<String> = Vec::new();
        for tag in &self.tags {
            let tag = tag.trim();
            if tag.is_empty() || tags.iter().any(|seen| seen.to_lowercase() == tag.to_lowercase()) {
                continue;
            }
            tags.push(tag.to_string());
        }
        Self {
            title: text(&self.title),
            description: text(&self.description),
            tags,
        }
    }

    /// True when it names nothing: `replay_save` then writes no metadata file.
    pub fn is_empty(&self) -> bool {
        self.title.is_none() && self.description.is_none() && self.tags.is_empty()
    }

    /// Why it can't be written, naming the field; `None` when it is fine.
    pub fn problem(&self) -> Option<String> {
        if let Some(title) = &self.title {
            let count = title.chars().count();
            if count > MAX_TITLE_CHARS {
                return Some(format!(
                    "title: must be at most {MAX_TITLE_CHARS} characters (got {count})"
                ));
            }
        }
        if let Some(description) = &self.description {
            let count = description.chars().count();
            if count > MAX_DESCRIPTION_CHARS {
                return Some(format!(
                    "description: must be at most {MAX_DESCRIPTION_CHARS} characters (got {count})"
                ));
            }
        }
        if self.tags.len() > MAX_TAGS {
            return Some(format!(
                "tags: at most {MAX_TAGS} tags (got {})",
                self.tags.len()
            ));
        }
        for tag in &self.tags {
            let count = tag.chars().count();
            if count > MAX_TAG_CHARS {
                return Some(format!(
                    "tags: {tag:?} must be at most {MAX_TAG_CHARS} characters (got {count})"
                ));
            }
        }
        None
    }
}

/// Where `replay_save` writes a clip's metadata file: `clip.clip.json`
/// beside the clip itself.
pub fn metadata_path(clip: &std::path::Path) -> std::path::PathBuf {
    clip.with_extension("clip.json")
}

/// The params of `replay_save`: a canvas, and the clip's metadata.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ReplaySaveParams {
    /// `main` (the default) or another canvas, as in [`ReplayParams`].
    #[serde(default, skip_serializing_if = "CanvasId::is_main")]
    pub canvas: CanvasId,
    /// The clip's title, written in the metadata file.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// The clip's description, written in the metadata file.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// The clip's tags, written in the metadata file.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<String>,
}

impl ReplaySaveParams {
    /// Params for `canvas` with no metadata.
    pub fn of(canvas: CanvasId) -> Self {
        Self {
            canvas,
            ..Self::default()
        }
    }

    /// The metadata this save asks for.
    pub fn metadata(&self) -> ClipMetadata {
        ClipMetadata {
            title: self.title.clone(),
            description: self.description.clone(),
            tags: self.tags.clone(),
        }
    }
}

/// The longest replay the buffer can keep, in seconds.
pub const MAX_SECONDS: u32 = 300;
/// The shortest.
pub const MIN_SECONDS: u32 = 5;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ReplaySettings {
    /// How many seconds of the program a save covers, from 5 to 300 (the
    /// saved file starts at the keyframe before them, so it can be up to
    /// a keyframe interval longer).
    #[serde(default = "default_seconds")]
    pub seconds: u32,
    /// The video bitrate, in kb/s, when the buffer encodes the program
    /// itself. Without it, about 0.1 bit per pixel (12 Mb/s at 1080p60),
    /// at most 40 Mb/s. While the setup has a `[stream]`, the buffer
    /// encodes as the stream does (its size, bitrate and keyframes), so a
    /// stream and the buffer share one encoder; this is then unused.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub video_bitrate_kbps: Option<u32>,
    /// The most memory the buffer may use, in MB, from 16 to 8192. If
    /// `seconds` of the program need more (a high bitrate), the oldest
    /// seconds go and `replay_status` says the buffer is short.
    #[serde(default = "default_max_memory_mb")]
    pub max_memory_mb: u32,
}

fn default_seconds() -> u32 {
    30
}

fn default_max_memory_mb() -> u32 {
    1024
}

impl Default for ReplaySettings {
    fn default() -> Self {
        Self {
            seconds: default_seconds(),
            video_bitrate_kbps: None,
            max_memory_mb: default_max_memory_mb(),
        }
    }
}

impl ReplaySettings {
    pub fn is_default(&self) -> bool {
        self == &Self::default()
    }

    /// The video bitrate the buffer encodes at on its own, for a picture of
    /// `width`×`height` at `fps`.
    pub fn bitrate_kbps(&self, width: u32, height: u32, fps: u32) -> u32 {
        self.video_bitrate_kbps.unwrap_or_else(|| {
            let bits = f64::from(width) * f64::from(height) * f64::from(fps) * 0.1;
            ((bits / 1000.0).round() as u32).clamp(1000, 40_000)
        })
    }

    pub(crate) fn check(&self, issues: &mut Issues) {
        if !(MIN_SECONDS..=MAX_SECONDS).contains(&self.seconds) {
            issues.add(
                "recording.replay.seconds",
                format!(
                    "{} is out of range; use {MIN_SECONDS} to {MAX_SECONDS} seconds",
                    self.seconds
                ),
            );
        }
        if let Some(kbps) = self.video_bitrate_kbps
            && !(500..=100_000).contains(&kbps)
        {
            issues.add(
                "recording.replay.video_bitrate_kbps",
                format!("{kbps} is out of range; use 500 to 100000 kb/s, or omit it"),
            );
        }
        if !(16..=8192).contains(&self.max_memory_mb) {
            issues.add(
                "recording.replay.max_memory_mb",
                format!("{} is out of range; use 16 to 8192 MB", self.max_memory_mb),
            );
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ReplayState {
    /// Not running (never started, stopped, or ended: see `last_error`).
    #[default]
    Off,
    /// Keeping the program.
    Running,
    /// It stopped by itself: the encoder failed or the live engine
    /// stopped. `last_error` says why.
    Failed,
}

/// What `replay_status` (and the `replay` event) reports.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct ReplayStatus {
    /// Which canvas's buffer: absent for the main one, `vertical` for the
    /// vertical canvas's.
    #[serde(default, skip_serializing_if = "CanvasId::is_main")]
    pub canvas: CanvasId,
    pub state: ReplayState,
    /// The seconds a save covers, as configured.
    pub seconds: u32,
    /// The seconds of program in memory now, from its oldest keyframe to
    /// the newest frame.
    #[serde(default)]
    pub buffered_seconds: f64,
    /// Memory the buffer's media uses now, and the most it may use.
    #[serde(default)]
    pub memory_bytes: u64,
    #[serde(default)]
    pub max_memory_bytes: u64,
    /// The memory limit has cut the buffer below `seconds` since it
    /// started: a save will be shorter. Lower the bitrate or raise
    /// `recording.replay.max_memory_mb`.
    #[serde(default)]
    pub memory_limited: bool,
    /// The picture kept: H.264 at this size and rate, with AAC stereo.
    #[serde(default)]
    pub width: u32,
    #[serde(default)]
    pub height: u32,
    #[serde(default)]
    pub fps: u32,
    #[serde(default)]
    pub video_kbps: u32,
    #[serde(default)]
    pub keyframe_interval_seconds: u32,
    /// The encoder is shared with a running stream (no extra hardware
    /// encoder session for the buffer).
    #[serde(default)]
    pub shared_encoder: bool,
    /// Program frames the buffer never got (it or its encoder fell
    /// behind), since it started. The program, recordings and the stream
    /// don't lose them.
    #[serde(default)]
    pub dropped_frames: u64,
    /// Program ticks the compositor missed since it started (it was too
    /// busy to draw them): saved replays show the picture before longer
    /// there, as the program itself does. Previews give way while it
    /// happens (the governor's preview limit).
    #[serde(default)]
    pub program_missed_frames: u64,
    /// Program mix chunks lost before encoding, since it started.
    #[serde(default)]
    pub audio_dropouts: u64,
    /// Files saved since it started.
    #[serde(default)]
    pub saves: u32,
    /// The newest file saved, while this daemon runs.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_saved: Option<ReplaySaved>,
    /// When the state last changed (local time, RFC 3339).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub since: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_error: Option<String>,
}

/// A saved replay (`replay_save`'s result, and the `replay_saved` event).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct ReplaySaved {
    /// Which canvas's buffer saved it: absent for the main one.
    #[serde(default, skip_serializing_if = "CanvasId::is_main")]
    pub canvas: CanvasId,
    /// The file: a MOV or MP4 (as `recording.program.encoder.container`),
    /// H.264 and AAC, starting on a keyframe.
    pub path: String,
    /// How long it plays.
    pub seconds: f64,
    /// When the save was asked for (local time, RFC 3339): the file ends
    /// at that moment of the program.
    pub requested_at: String,
    pub frames: u64,
    /// Frame slots in it with no picture of their own (the program or the
    /// buffer missed them; the previous picture shows longer).
    pub dropped_frames: u64,
    pub bytes: u64,
    /// The file is shorter than `recording.replay.seconds`: the buffer
    /// hadn't run that long yet, or the memory limit cut it.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub short: bool,
    /// The metadata file written beside it (title, description, tags)
    /// when the save gave any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub metadata: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn metadata_is_cleaned_and_checked() {
        let raw = ClipMetadata {
            title: Some("  Gol de la victòria  ".into()),
            description: Some("   ".into()),
            tags: vec![" fútbol ".into(), "".into(), "Fútbol".into(), "final".into()],
        };
        assert!(raw.problem().is_none());
        let cleaned = raw.cleaned();
        assert_eq!(cleaned.title.as_deref(), Some("Gol de la victòria"));
        assert_eq!(cleaned.description, None);
        assert_eq!(cleaned.tags, vec!["fútbol".to_string(), "final".to_string()]);
        assert!(!cleaned.is_empty());

        let long_title = ClipMetadata {
            title: Some("x".repeat(MAX_TITLE_CHARS + 1)),
            ..ClipMetadata::default()
        };
        assert!(long_title.problem().unwrap().starts_with("title:"));

        let long_desc = ClipMetadata {
            description: Some("x".repeat(MAX_DESCRIPTION_CHARS + 1)),
            ..ClipMetadata::default()
        };
        assert!(long_desc.problem().unwrap().starts_with("description:"));

        let many_tags = ClipMetadata {
            tags: (0..=MAX_TAGS).map(|i| format!("tag{i}")).collect(),
            ..ClipMetadata::default()
        };
        assert!(many_tags.problem().unwrap().starts_with("tags:"));
    }

    #[test]
    fn save_params_round_trip_and_name_the_metadata_file() {
        let params: ReplaySaveParams = serde_json::from_str(
            r#"{"canvas":"vertical","title":"Clip","description":"Desc","tags":["a"]}"#,
        )
        .unwrap();
        assert_eq!(params.canvas, CanvasId::Vertical);
        assert_eq!(
            params.metadata(),
            ClipMetadata {
                title: Some("Clip".into()),
                description: Some("Desc".into()),
                tags: vec!["a".into()],
            }
        );
        let value = serde_json::to_value(ReplaySaveParams::of(CanvasId::Main)).unwrap();
        assert_eq!(value, serde_json::json!({}));
        assert_eq!(
            metadata_path(std::path::Path::new("/tmp/Replay 1.mp4")),
            std::path::Path::new("/tmp/Replay 1.clip.json")
        );
    }
}
