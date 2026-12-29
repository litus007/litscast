//! Local speech-to-text helper (`transcribe_start`, `transcribe_stop`,
//! `transcribe_status`): a separate program, chosen by the user (for
//! example a local Whisper build), that reads the program mix and writes
//! captions that `subtitle` sources show.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// The data key captions go to when `TranscribeStartParams::key` is absent.
pub const DEFAULT_SUBTITLE_KEY: &str = "subtitle";

/// Longest caption or error line kept in the status, in characters.
pub const MAX_CAPTION_CHARS: usize = 400;

/// What `transcribe_start` runs.
///
/// The program reads 16 kHz mono signed 16-bit little-endian PCM (the
/// program mix) on stdin and writes one caption per line on stdout; each
/// line is stored under `key`, which `subtitle` sources show. A line on
/// stderr is kept as the last error.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct TranscribeStartParams {
    /// The executable or script to run, with its path if it isn't in PATH.
    pub command: String,
    /// Arguments passed to it, such as the model file, language, or
    /// whisper.cpp's flags.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub args: Vec<String>,
    /// The data key each caption line is set to; a valid data key, like
    /// `subtitle` or `subs.pl` (the default is `subtitle`).
    #[serde(default = "default_key", skip_serializing_if = "is_default_key")]
    pub key: String,
}

fn default_key() -> String {
    DEFAULT_SUBTITLE_KEY.to_string()
}

fn is_default_key(key: &str) -> bool {
    key == DEFAULT_SUBTITLE_KEY
}

impl Default for TranscribeStartParams {
    fn default() -> Self {
        Self {
            command: String::new(),
            args: Vec::new(),
            key: default_key(),
        }
    }
}

impl TranscribeStartParams {
    /// Why the params can't be used, naming the field; `None` if they can.
    pub fn problem(&self) -> Option<String> {
        if self.command.trim().is_empty() {
            return Some("command: give the speech-to-text program to run".into());
        }
        if self.command.contains('\0') {
            return Some("command: must not contain NUL bytes".into());
        }
        for (i, arg) in self.args.iter().enumerate() {
            if arg.contains('\0') {
                return Some(format!("args[{i}]: must not contain NUL bytes"));
            }
        }
        crate::data::key_problem(&self.key).map(|problem| format!("key: {problem}"))
    }
}

/// What `transcribe_start`, `transcribe_stop` and `transcribe_status` report.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct TranscribeStatus {
    /// Whether the helper is running now.
    pub running: bool,
    /// The program it runs, and its arguments.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub command: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub args: Vec<String>,
    /// The data key captions go to.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    /// The helper process's id while it runs.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pid: Option<u32>,
    /// Caption lines received since it started.
    #[serde(default)]
    pub captions: u64,
    /// The newest caption line.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_caption: Option<String>,
    /// The newest line the helper wrote on stderr.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_error: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn params_defaults_and_check() {
        let params: TranscribeStartParams = serde_json::from_str(r#"{"command":"whisper"}"#).unwrap();
        assert_eq!(params.key, "subtitle");
        assert!(params.args.is_empty());
        assert!(params.problem().is_none());
        let json = serde_json::to_value(&params).unwrap();
        assert_eq!(json, serde_json::json!({"command": "whisper"}));

        let empty = TranscribeStartParams::default();
        assert!(empty.problem().unwrap().starts_with("command:"));

        let bad_key = TranscribeStartParams {
            command: "whisper".into(),
            args: vec!["--model".into()],
            key: "Not a key".into(),
            ..Default::default()
        };
        assert!(bad_key.problem().unwrap().starts_with("key:"));

        let bad_arg = TranscribeStartParams {
            command: "whisper".into(),
            args: vec!["bad\0arg".into()],
            ..Default::default()
        };
        assert!(bad_arg.problem().unwrap().starts_with("args[0]:"));
    }
}
