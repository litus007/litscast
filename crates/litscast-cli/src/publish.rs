//! Publishing saved clips: OAuth connections, a background upload queue with
//! retries, and a calendar of scheduled posts.

use std::fs;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use anyhow::{Context, Result, bail};
use clap::{Args, Subcommand};
use litscast_protocol::replay::ClipMetadata;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

#[derive(Args)]
pub struct PublishArgs {
    #[command(subcommand)]
    command: PublishCommand,
}

#[derive(Subcommand)]
enum PublishCommand {
    /// Connect a publishing account. YouTube and Twitch use OAuth's device
    /// code flow (give the app's client id; Twitch also needs no secret).
    /// TikTok takes an access token obtained from its OAuth login.
    Connect {
        /// youtube, twitch or tiktok.
        service: String,
        /// The OAuth app client id (YouTube, Twitch).
        #[arg(long)]
        client_id: Option<String>,
        /// The OAuth app client secret (YouTube device flow). Give `-` to
        /// read it from stdin, out of the process list and shell history.
        #[arg(long)]
        client_secret: Option<String>,
        /// Store this access token directly (for TikTok, or a token obtained
        /// elsewhere). Give `-` to read it from stdin, out of the process
        /// list and shell history.
        #[arg(long)]
        token: Option<String>,
        #[arg(long)]
        json: bool,
    },
    /// Forget a connected account.
    Disconnect {
        service: String,
        #[arg(long)]
        json: bool,
    },
    /// Queue a saved clip for publishing, now or at a later time.
    Add {
        /// Path to the clip file, or to its .clip.json metadata file.
        clip: PathBuf,
        /// youtube, twitch or tiktok.
        #[arg(long)]
        service: String,
        /// When to publish it, local time: `YYYY-MM-DD HH:MM`. Default: as
        /// soon as the queue runs.
        #[arg(long)]
        at: Option<String>,
        /// Override the title written in the clip's metadata.
        #[arg(long)]
        title: Option<String>,
        /// Override the description.
        #[arg(long)]
        description: Option<String>,
        /// A tag (repeat for more); overrides the metadata's tags.
        #[arg(long = "tag", value_name = "TAG")]
        tags: Vec<String>,
        /// YouTube privacy: private (default), unlisted or public.
        #[arg(long)]
        privacy: Option<String>,
        #[arg(long)]
        json: bool,
    },
    /// Show every queued, uploaded and failed publication.
    List {
        #[arg(long)]
        json: bool,
    },
    /// Run the upload queue until stopped (Ctrl-C) or until nothing is due
    /// with --once. Retries failed uploads up to three times.
    Run {
        /// Give up after one pass instead of running in the background.
        #[arg(long)]
        once: bool,
        /// Seconds to wait between passes (default 5).
        #[arg(long, default_value_t = 5)]
        interval: u64,
        #[arg(long)]
        json: bool,
    },
    /// Show publications ordered by date and time.
    Calendar {
        #[arg(long)]
        json: bool,
    },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct Connection {
    service: String,
    access_token: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    refresh_token: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    client_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    client_secret: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    expires_at: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Job {
    id: String,
    clip: String,
    service: String,
    title: String,
    #[serde(default)]
    description: String,
    #[serde(default)]
    tags: Vec<String>,
    #[serde(default)]
    privacy: Option<String>,
    /// Unix seconds; publish when the clock reaches it (0: now).
    scheduled_at: i64,
    /// queued, uploading, uploaded or failed.
    status: String,
    attempts: u32,
    /// Unix seconds; do not retry before this (0: no wait). Backs off
    /// between attempts so a transient outage does not burn all three
    /// tries within seconds.
    #[serde(default)]
    retry_after: i64,
    #[serde(default)]
    error: String,
    #[serde(default)]
    remote_url: String,
    created_at: i64,
    updated_at: i64,
}

#[derive(Debug, Default, Serialize, Deserialize)]
struct Store {
    jobs: Vec<Job>,
}

fn now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

fn timestamp_for(secs: i64) -> String {
    chrono::DateTime::from_timestamp(secs, 0)
        .map(|dt| {
            dt.with_timezone(&chrono::Local)
                .format("%Y-%m-%d %H:%M")
                .to_string()
        })
        .unwrap_or_default()
}

fn parse_local_time(text: &str) -> Result<i64> {
    let text = text.trim();
    let naive = chrono::NaiveDateTime::parse_from_str(text, "%Y-%m-%d %H:%M")
        .or_else(|_| chrono::NaiveDateTime::parse_from_str(text, "%Y-%m-%dT%H:%M"))
        .map_err(|_| anyhow::anyhow!("give a local time like `2026-12-30 18:00`"))?;
    let local = naive
        .and_local_timezone(chrono::Local)
        .single()
        .context("that local time is ambiguous")?;
    Ok(local.timestamp())
}

/// Write `value` as JSON through a temporary file renamed over `path`.
/// With `private`, the temporary file is created owner-only (0600 on Unix)
/// before any secret reaches it, so tokens are never briefly readable by
/// other users, and a pre-existing temporary file (or a symlink planted at
/// that predictable name) is not followed.
fn write_json(path: &Path, value: &(impl Serialize + ?Sized), private: bool) -> Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
        #[cfg(unix)]
        if private {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(parent, fs::Permissions::from_mode(0o700))
                .with_context(|| format!("make {} owner-only", parent.display()))?;
        }
    }
    let tmp = path.with_extension("json.tmp");
    let _ = fs::remove_file(&tmp);
    let mut options = fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(if private { 0o600 } else { 0o644 });
    }
    let mut file = options
        .open(&tmp)
        .with_context(|| format!("create {}", tmp.display()))?;
    file.write_all(serde_json::to_string_pretty(value)?.as_bytes())?;
    file.sync_all()?;
    drop(file);
    fs::rename(&tmp, path).with_context(|| format!("replace {}", path.display()))?;
    Ok(())
}

/// Read a JSON file: a missing file is `None`, but a corrupt or unreadable
/// one is an error. Treating corruption as "empty" would let the next save
/// silently overwrite stored tokens and queued jobs.
fn read_json<T: serde::de::DeserializeOwned>(path: &Path) -> Result<Option<T>> {
    match fs::read_to_string(path) {
        Ok(text) => serde_json::from_str(&text).map(Some).with_context(|| {
            format!(
                "{} is damaged; fix or remove it, then try again (nothing was overwritten)",
                path.display()
            )
        }),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error).with_context(|| format!("read {}", path.display())),
    }
}

/// A server reply with credential-shaped values removed, for error
/// messages that are printed and stored on the job.
fn safe_reply(value: &Value) -> Value {
    match value {
        Value::Object(map) => Value::Object(
            map.iter()
                .map(|(key, item)| {
                    let lower = key.to_ascii_lowercase();
                    let sensitive = [
                        "token",
                        "secret",
                        "password",
                        "authorization",
                        "device_code",
                        "user_code",
                    ]
                    .iter()
                    .any(|word| lower.contains(word));
                    (
                        key.clone(),
                        if sensitive {
                            Value::String("[redacted]".into())
                        } else {
                            safe_reply(item)
                        },
                    )
                })
                .collect(),
        ),
        Value::Array(items) => Value::Array(items.iter().map(safe_reply).collect()),
        other => other.clone(),
    }
}

/// An argument that may be `-`, meaning: read the secret from stdin so it
/// stays out of the process list and shell history.
pub(crate) fn secret_arg(value: Option<String>, what: &str) -> Result<Option<String>> {
    match value.as_deref() {
        Some("-") => {
            let mut text = String::new();
            std::io::Read::read_to_string(&mut std::io::stdin(), &mut text)
                .with_context(|| format!("read the {what} from stdin"))?;
            let text = text.trim().to_string();
            if text.is_empty() {
                bail!("no {what} arrived on stdin");
            }
            Ok(Some(text))
        }
        _ => Ok(value),
    }
}

struct Paths {
    dir: PathBuf,
}

impl Paths {
    fn default() -> Self {
        Self {
            dir: litscast_protocol::api::support_folder().join("publish"),
        }
    }

    #[cfg(test)]
    fn for_dir(dir: &Path) -> Self {
        Self {
            dir: dir.to_path_buf(),
        }
    }

    fn store_path(&self) -> PathBuf {
        self.dir.join("jobs.json")
    }

    fn connections_path(&self) -> PathBuf {
        self.dir.join("connections.json")
    }

    fn load_store(&self) -> Result<Store> {
        Ok(read_json(&self.store_path())?.unwrap_or_default())
    }

    fn save_store(&self, store: &Store) -> Result<()> {
        write_json(&self.store_path(), store, false)
    }

    fn load_connections(&self) -> Result<Vec<Connection>> {
        Ok(read_json(&self.connections_path())?.unwrap_or_default())
    }

    fn save_connections(&self, connections: &[Connection]) -> Result<()> {
        // Tokens and client secrets: owner-only from creation. On Windows
        // this inherits the support folder's ACL; there is no chmod.
        write_json(&self.connections_path(), connections, true)
    }
}

/// HTTP addresses of the publishing services. Tests point these at a local
/// server; normal runs use the real services.
struct Api {
    youtube_token: String,
    twitch_token: String,
    tiktok_token: String,
    youtube_upload: String,
    tiktok_upload: String,
}

impl Default for Api {
    fn default() -> Self {
        Self {
            youtube_token: "https://oauth2.googleapis.com/token".into(),
            twitch_token: "https://id.twitch.tv/oauth2/token".into(),
            tiktok_token: "https://open.tiktokapis.com/v2/oauth/token/".into(),
            youtube_upload: "https://www.googleapis.com/upload/youtube/v3/videos?uploadType=resumable&part=snippet,status".into(),
            tiktok_upload: "https://open.tiktokapis.com/v2/post/publish/video/init/".into(),
        }
    }
}

fn clean_service(service: &str) -> Result<String> {
    match service.trim().to_ascii_lowercase().as_str() {
        "youtube" | "yt" => Ok("youtube".into()),
        "twitch" => Ok("twitch".into()),
        "tiktok" => Ok("tiktok".into()),
        other => bail!("unknown service {other:?}; use youtube, twitch or tiktok"),
    }
}

fn agent() -> ureq::Agent {
    ureq::Agent::config_builder()
        .timeout_connect(Some(Duration::from_secs(15)))
        .timeout_global(Some(Duration::from_secs(600)))
        .http_status_as_error(false)
        .build()
        .new_agent()
}

fn read_body(response: &mut ureq::http::Response<ureq::Body>) -> Result<(u16, String)> {
    let status = response.status().as_u16();
    // Replies are small JSON; cap them so a broken or hostile endpoint
    // cannot exhaust memory (ureq's own default is 10 MB).
    let body = response
        .body_mut()
        .with_config()
        .limit(256 * 1024)
        .lossy_utf8(true)
        .read_to_string()
        .unwrap_or_default();
    Ok((status, body))
}

fn post_form(url: &str, pairs: &[(&str, &str)]) -> Result<(u16, Value)> {
    let body = pairs
        .iter()
        .map(|(k, v)| format!("{}={}", k, urlencode(v)))
        .collect::<Vec<_>>()
        .join("&");
    let mut response = agent()
        .post(url)
        .header("Content-Type", "application/x-www-form-urlencoded")
        .header("Accept", "application/json")
        .send(body.as_str())
        .with_context(|| format!("reach {url}"))?;
    let (status, text) = read_body(&mut response)?;
    let value = serde_json::from_str(&text).unwrap_or_else(|_| json!({"raw": text}));
    Ok((status, value))
}

fn urlencode(text: &str) -> String {
    let mut out = String::new();
    for byte in text.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(byte as char)
            }
            _ => out.push_str(&format!("%{byte:02X}")),
        }
    }
    out
}

fn device_connect(
    service: &str,
    client_id: &str,
    client_secret: Option<&str>,
) -> Result<Connection> {
    let (device_url, token_url, scope) = match service {
        "youtube" => (
            "https://oauth2.googleapis.com/device/code",
            "https://oauth2.googleapis.com/token",
            "https://www.googleapis.com/auth/youtube.upload",
        ),
        "twitch" => (
            "https://id.twitch.tv/oauth2/device",
            "https://id.twitch.tv/oauth2/token",
            "clips:edit",
        ),
        _ => bail!("{service} has no device-code login here; use --token"),
    };
    let mut form = vec![("client_id", client_id), ("scope", scope)];
    if let Some(secret) = client_secret {
        form.push(("client_secret", secret));
    }
    let (status, code) = post_form(device_url, &form)?;
    let device_code = code.get("device_code").and_then(Value::as_str);
    let user_code = code.get("user_code").and_then(Value::as_str).unwrap_or("");
    let verify = code
        .get("verification_uri")
        .or_else(|| code.get("verification_url"))
        .and_then(Value::as_str)
        .unwrap_or("");
    let Some(device_code) = device_code else {
        bail!(
            "{service} refused the login ({status}): {}",
            safe_reply(&code)
        );
    };
    println!("Open {verify} and enter the code: {user_code}");
    let mut interval = code
        .get("interval")
        .and_then(Value::as_u64)
        .unwrap_or(5)
        .clamp(2, 60);
    let expires = code
        .get("expires_in")
        .and_then(Value::as_u64)
        .unwrap_or(1800);
    let began = now();
    loop {
        let left = expires as i64 - (now() - began);
        if left <= 0 {
            bail!("the login code expired; run connect again");
        }
        thread::sleep(Duration::from_secs(interval.min(left as u64)));
        let mut token_form = vec![
            ("client_id", client_id),
            ("device_code", device_code),
            ("grant_type", "urn:ietf:params:oauth:grant-type:device_code"),
        ];
        if let Some(secret) = client_secret {
            token_form.push(("client_secret", secret));
        }
        let (status, token) = post_form(token_url, &token_form)?;
        if status == 200 {
            let access_token = token
                .get("access_token")
                .and_then(Value::as_str)
                .context("the token reply had no access_token")?
                .to_string();
            let expires_in = token.get("expires_in").and_then(Value::as_i64);
            return Ok(Connection {
                service: service.to_string(),
                access_token,
                refresh_token: token
                    .get("refresh_token")
                    .and_then(Value::as_str)
                    .map(str::to_string),
                client_id: Some(client_id.to_string()),
                client_secret: client_secret.map(str::to_string),
                expires_at: expires_in.map(|s| now() + s),
            });
        }
        let error = token.get("error").and_then(Value::as_str).unwrap_or("");
        if error == "slow_down" {
            // RFC 8628: back the polling interval off by five seconds.
            interval = (interval + 5).min(60);
        }
        if error != "authorization_pending" && error != "slow_down" {
            bail!(
                "{service} refused the login ({status}): {}",
                safe_reply(&token)
            );
        }
    }
}

fn connect(
    service: &str,
    client_id: Option<String>,
    client_secret: Option<String>,
    token: Option<String>,
    json: bool,
) -> Result<ExitCode> {
    let service = clean_service(service)?;
    let client_secret = secret_arg(client_secret, "client secret")?;
    let token = secret_arg(token, "access token")?;
    let paths = Paths::default();
    let mut connections = paths.load_connections()?;
    connections.retain(|c| c.service != service);
    let connection = if let Some(access_token) = token {
        Connection {
            service: service.clone(),
            access_token,
            refresh_token: None,
            client_id,
            client_secret,
            expires_at: None,
        }
    } else {
        let Some(client_id) = client_id else {
            bail!("give --client-id for the OAuth login, or --token to store a token");
        };
        device_connect(&service, &client_id, client_secret.as_deref())?
    };
    connections.push(connection);
    paths.save_connections(&connections)?;
    if json {
        println!(
            "{}",
            json!({"service": service, "connected": true, "stored_in": paths.connections_path()})
        );
    } else {
        println!(
            "Connected {service}; token saved in {}",
            paths.connections_path().display()
        );
    }
    Ok(ExitCode::SUCCESS)
}

fn metadata_for(clip: &Path) -> Option<ClipMetadata> {
    let meta_path = if clip.to_string_lossy().ends_with(".clip.json") {
        clip.to_path_buf()
    } else {
        PathBuf::from(format!("{}.clip.json", clip.display()))
    };
    fs::read_to_string(meta_path)
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
}

fn add(
    clip: PathBuf,
    service: &str,
    at: Option<String>,
    title: Option<String>,
    description: Option<String>,
    tags: Vec<String>,
    privacy: Option<String>,
    json: bool,
) -> Result<ExitCode> {
    let service = clean_service(service)?;
    let actual_clip = if clip.to_string_lossy().ends_with(".clip.json") {
        let text = clip.to_string_lossy();
        PathBuf::from(text.trim_end_matches(".clip.json").to_string())
    } else {
        clip.clone()
    };
    if !actual_clip.is_file() {
        bail!("clip not found: {}", actual_clip.display());
    }
    let meta = metadata_for(&actual_clip);
    let title = title
        .or_else(|| meta.as_ref().and_then(|m| m.title.clone()))
        .unwrap_or_else(|| {
            actual_clip
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("Litscast clip")
                .to_string()
        });
    let description = description
        .or_else(|| meta.as_ref().and_then(|m| m.description.clone()))
        .unwrap_or_default();
    let tags = if tags.is_empty() {
        meta.as_ref().map(|m| m.tags.clone()).unwrap_or_default()
    } else {
        tags
    };
    let scheduled_at = match at {
        Some(text) => parse_local_time(&text)?,
        None => 0,
    };
    let privacy = match privacy.as_deref() {
        None => None,
        Some("private" | "unlisted" | "public") => privacy,
        Some(other) => bail!("privacy must be private, unlisted or public, not {other:?}"),
    };
    let paths = Paths::default();
    let mut store = paths.load_store()?;
    let id = format!(
        "pub-{}-{}-{}",
        now(),
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.subsec_nanos())
            .unwrap_or(0)
    );
    let stamp = now();
    store.jobs.push(Job {
        id: id.clone(),
        clip: actual_clip.to_string_lossy().to_string(),
        service,
        title: title.clone(),
        description,
        tags,
        privacy,
        scheduled_at,
        status: "queued".into(),
        attempts: 0,
        retry_after: 0,
        error: String::new(),
        remote_url: String::new(),
        created_at: stamp,
        updated_at: stamp,
    });
    paths.save_store(&store)?;
    if json {
        println!(
            "{}",
            json!({"id": id, "status": "queued", "at": if scheduled_at == 0 { None } else { Some(timestamp_for(scheduled_at)) }})
        );
    } else if scheduled_at == 0 {
        println!("Queued {id}: {title}");
    } else {
        println!("Queued {id} for {}: {title}", timestamp_for(scheduled_at));
    }
    Ok(ExitCode::SUCCESS)
}

fn list(json: bool) -> Result<ExitCode> {
    let store = Paths::default().load_store()?;
    if json {
        println!("{}", serde_json::to_string_pretty(&store.jobs)?);
    } else if store.jobs.is_empty() {
        println!("No publications queued.");
    } else {
        for job in &store.jobs {
            let when = if job.scheduled_at == 0 {
                "now".to_string()
            } else {
                timestamp_for(job.scheduled_at)
            };
            let extra = if !job.remote_url.is_empty() {
                format!(" {}", job.remote_url)
            } else if !job.error.is_empty() {
                format!(" — {}", job.error)
            } else {
                String::new()
            };
            println!(
                "{}  {:<13} {:<8} attempts={}  {}  {}{}",
                job.id, job.service, job.status, job.attempts, when, job.title, extra
            );
        }
    }
    Ok(ExitCode::SUCCESS)
}

fn calendar(json: bool) -> Result<ExitCode> {
    let mut store = Paths::default().load_store()?;
    store
        .jobs
        .sort_by_key(|j| (j.scheduled_at == 0, j.scheduled_at, j.created_at));
    if json {
        println!("{}", serde_json::to_string_pretty(&store.jobs)?);
    } else if store.jobs.is_empty() {
        println!("The publication calendar is empty.");
    } else {
        for job in &store.jobs {
            let when = if job.scheduled_at == 0 {
                "when the queue runs".to_string()
            } else {
                timestamp_for(job.scheduled_at)
            };
            println!(
                "{when}  {:<13} {:<8} {}  {}",
                job.service, job.status, job.title, job.id
            );
        }
    }
    Ok(ExitCode::SUCCESS)
}

/// True when the access token is expired or expires within a minute.
fn needs_refresh(connection: &Connection, now_secs: i64) -> bool {
    connection
        .expires_at
        .is_some_and(|expires| expires <= now_secs + 60)
}

/// Exchange the stored refresh token for a new access token. Google, Twitch
/// and TikTok all use a form POST with the app credentials; TikTok names the
/// client id `client_key`.
fn refresh_token(api: &Api, connection: &mut Connection) -> Result<()> {
    let refresh = connection.refresh_token.clone().with_context(|| {
        format!(
            "the {} token has expired and has no refresh token; run `litscast publish connect {}` again",
            connection.service, connection.service
        )
    })?;
    let client_id = connection.client_id.clone().with_context(|| {
        format!(
            "the {} token has expired and its app client id is missing; run `litscast publish connect {}` again",
            connection.service, connection.service
        )
    })?;
    let client_secret = connection.client_secret.as_deref();
    let (url, pairs): (&str, Vec<(&str, &str)>) = match connection.service.as_str() {
        "youtube" | "twitch" => (
            if connection.service == "youtube" {
                api.youtube_token.as_str()
            } else {
                api.twitch_token.as_str()
            },
            {
                let mut form = vec![
                    ("client_id", client_id.as_str()),
                    ("grant_type", "refresh_token"),
                    ("refresh_token", refresh.as_str()),
                ];
                if let Some(secret) = client_secret {
                    form.push(("client_secret", secret));
                }
                form
            },
        ),
        "tiktok" => {
            let mut form = vec![
                ("client_key", client_id.as_str()),
                ("grant_type", "refresh_token"),
                ("refresh_token", refresh.as_str()),
            ];
            if let Some(secret) = client_secret {
                form.push(("client_secret", secret));
            }
            (api.tiktok_token.as_str(), form)
        }
        other => bail!("{other} has no token refresh"),
    };
    let (status, token) = post_form(url, &pairs)?;
    if !(200..300).contains(&status) {
        bail!(
            "{} refused the token refresh ({status}): {}",
            connection.service,
            safe_reply(&token)
        );
    }
    connection.access_token = token
        .get("access_token")
        .and_then(Value::as_str)
        .context("the token refresh reply had no access_token")?
        .to_string();
    if let Some(new_refresh) = token.get("refresh_token").and_then(Value::as_str) {
        connection.refresh_token = Some(new_refresh.to_string());
    }
    if let Some(expires_in) = token.get("expires_in").and_then(Value::as_i64) {
        connection.expires_at = Some(now() + expires_in);
    }
    Ok(())
}

/// Refresh the token before uploading when it is about to expire. If the
/// upload still answers 401, refresh once and try again.
fn upload_with_refresh(api: &Api, connection: &mut Connection, job: &Job) -> Result<String> {
    if needs_refresh(connection, now()) {
        refresh_token(api, connection)?;
    }
    match process_job(api, connection, job) {
        Err(error) if error.to_string().contains("(401)") && connection.refresh_token.is_some() => {
            refresh_token(api, connection)?;
            process_job(api, connection, job)
        }
        other => other,
    }
}

fn upload_youtube(api: &Api, connection: &Connection, job: &Job, size: u64) -> Result<String> {
    let mime = match job.clip.to_ascii_lowercase().rsplit('.').next() {
        Some("mp4" | "m4v" | "mov") => "video/mp4",
        Some("webm") => "video/webm",
        _ => "application/octet-stream",
    };
    let privacy = job.privacy.as_deref().unwrap_or("private");
    let metadata = json!({
        "snippet": {
            "title": job.title.chars().take(100).collect::<String>(),
            "description": job.description,
            "tags": job.tags,
            "categoryId": "22"
        },
        "status": { "privacyStatus": privacy, "selfDeclaredMadeForKids": false }
    });
    let mut response = agent()
        .post(api.youtube_upload.as_str())
        .header(
            "Authorization",
            &format!("Bearer {}", connection.access_token),
        )
        .header("Content-Type", "application/json; charset=UTF-8")
        .header("X-Upload-Content-Length", &size.to_string())
        .header("X-Upload-Content-Type", mime)
        .send(metadata.to_string().as_str())
        .context("reach YouTube")?;
    let status = response.status().as_u16();
    let location = response
        .headers()
        .get("location")
        .and_then(|v| v.to_str().ok())
        .map(str::to_string);
    if !(200..300).contains(&status) {
        let (_, body) = read_body(&mut response)?;
        bail!("YouTube refused the upload ({status}): {body}");
    }
    let Some(location) = location else {
        bail!("YouTube did not return an upload address");
    };
    // Streamed from disk: a clip can be gigabytes and must not be held
    // in memory to upload it.
    let file = fs::File::open(&job.clip).with_context(|| format!("read {}", job.clip))?;
    let mut response = agent()
        .put(&location)
        .header("Content-Type", mime)
        .header("Content-Length", &size.to_string())
        .send(file)
        .context("upload to YouTube")?;
    let (status, text) = read_body(&mut response)?;
    if !(200..300).contains(&status) {
        bail!("YouTube refused the video ({status}): {text}");
    }
    let value: Value = serde_json::from_str(&text).unwrap_or_default();
    match value.get("id").and_then(Value::as_str) {
        Some(id) => Ok(format!("https://youtu.be/{id}")),
        None => bail!("YouTube did not return a video id: {text}"),
    }
}

fn upload_tiktok(api: &Api, connection: &Connection, job: &Job, size: u64) -> Result<String> {
    let init = json!({
        "post_info": {
            "title": job.title.chars().take(2200).collect::<String>(),
            "privacy_level": "SELF_ONLY",
            "disable_duet": false,
            "disable_comment": false,
            "disable_stitch": false
        },
        "source_info": {
            "source": "FILE_UPLOAD",
            "video_size": size,
            "chunk_size": size,
            "total_chunk_count": 1
        }
    });
    let mut response = agent()
        .post(api.tiktok_upload.as_str())
        .header(
            "Authorization",
            &format!("Bearer {}", connection.access_token),
        )
        .header("Content-Type", "application/json; charset=UTF-8")
        .send(init.to_string().as_str())
        .context("reach TikTok")?;
    let (status, text) = read_body(&mut response)?;
    if !(200..300).contains(&status) {
        bail!("TikTok refused the upload ({status}): {text}");
    }
    let value: Value = serde_json::from_str(&text).unwrap_or_default();
    let upload_url = value
        .pointer("/data/upload_url")
        .and_then(Value::as_str)
        .context("TikTok did not return an upload address")?;
    let file = fs::File::open(&job.clip).with_context(|| format!("read {}", job.clip))?;
    let mut response = agent()
        .put(upload_url)
        .header("Content-Type", "video/mp4")
        .header("Content-Length", &size.to_string())
        .header(
            "Content-Range",
            &format!("bytes 0-{}/{}", size.saturating_sub(1), size),
        )
        .send(file)
        .context("upload to TikTok")?;
    let (status, text) = read_body(&mut response)?;
    if !(200..300).contains(&status) {
        bail!("TikTok refused the video ({status}): {text}");
    }
    let publish_id = value
        .pointer("/data/publish_id")
        .and_then(Value::as_str)
        .unwrap_or("");
    Ok(format!(
        "https://www.tiktok.com/upload?publish_id={publish_id}"
    ))
}

fn process_job(api: &Api, connection: &Connection, job: &Job) -> Result<String> {
    let size = fs::metadata(&job.clip)
        .with_context(|| format!("read {}", job.clip))?
        .len();
    if size == 0 {
        bail!("the clip file is empty");
    }
    match job.service.as_str() {
        "youtube" => upload_youtube(api, connection, job, size),
        "tiktok" => upload_tiktok(api, connection, job, size),
        "twitch" => bail!(
            "Twitch Clips does not accept uploading saved clips; publish it on YouTube or TikTok, or create the clip on Twitch while live"
        ),
        other => bail!("unknown service {other}"),
    }
}

fn run(once: bool, interval: u64, json: bool) -> Result<ExitCode> {
    run_with(once, interval, json, &Paths::default(), &Api::default())
}

fn run_with(once: bool, interval: u64, json: bool, paths: &Paths, api: &Api) -> Result<ExitCode> {
    let sleep = Duration::from_secs(interval.max(1));
    let mut last_note = 0i64;
    loop {
        let mut store = paths.load_store()?;
        let mut connections = paths.load_connections()?;
        let mut changed = false;
        let mut connections_changed = false;
        for job in &mut store.jobs {
            if job.status == "failed" || job.status == "uploaded" {
                continue;
            }
            let now_secs = now();
            if job.status == "uploading" {
                job.status = "queued".into();
            }
            if job.scheduled_at != 0 && now_secs < job.scheduled_at {
                continue;
            }
            if job.retry_after > now_secs {
                continue;
            }
            if job.attempts >= 3 {
                job.status = "failed".into();
                job.error = "three attempts failed".into();
                job.updated_at = now_secs;
                changed = true;
                continue;
            }
            let Some(index) = connections.iter().position(|c| c.service == job.service) else {
                let error = format!(
                    "connect {} first: litscast publish connect {}",
                    job.service, job.service
                );
                if job.status != "queued" || job.error != error {
                    job.status = "queued".into();
                    job.error = error;
                    job.updated_at = now_secs;
                    changed = true;
                }
                if !json && now_secs - last_note > 30 {
                    last_note = now_secs;
                    eprintln!("{}", job.error);
                }
                continue;
            };
            let mut connection = connections[index].clone();
            let before = connection.clone();
            let result = upload_with_refresh(api, &mut connection, job);
            // Any field may have rotated (a new refresh token with the
            // same access token included); losing it strands the account.
            if connection != before {
                connections[index] = connection.clone();
                connections_changed = true;
            }
            changed = true;
            match result {
                Ok(url) => {
                    job.status = "uploaded".into();
                    job.remote_url = url.clone();
                    job.retry_after = 0;
                    job.error.clear();
                    job.updated_at = now();
                    if json {
                        println!(
                            "{}",
                            json!({"id": job.id, "status": "uploaded", "url": url})
                        );
                    } else {
                        println!("Uploaded {} to {}: {url}", job.id, job.service);
                    }
                }
                Err(error) => {
                    job.attempts += 1;
                    // 1 min, then 2 min: a network blip must not spend
                    // all three attempts before it clears.
                    job.retry_after = now() + 60 * (1i64 << (job.attempts - 1).min(4));
                    let mut message = format!("{error:#}");
                    for secret in [
                        Some(connection.access_token.as_str()),
                        connection.refresh_token.as_deref(),
                        connection.client_secret.as_deref(),
                    ]
                    .into_iter()
                    .flatten()
                    .filter(|secret| secret.len() >= 8)
                    {
                        message = message.replace(secret, "[redacted]");
                    }
                    job.error = message;
                    job.status = if job.attempts >= 3 {
                        "failed".into()
                    } else {
                        "queued".into()
                    };
                    job.updated_at = now();
                    if json {
                        println!(
                            "{}",
                            json!({"id": job.id, "status": job.status, "attempts": job.attempts, "error": job.error})
                        );
                    } else {
                        eprintln!(
                            "Upload {} failed (attempt {}): {}",
                            job.id, job.attempts, job.error
                        );
                    }
                }
            }
        }
        if changed {
            paths.save_store(&store)?;
        }
        if connections_changed {
            paths.save_connections(&connections)?;
        }
        if once {
            return Ok(ExitCode::SUCCESS);
        }
        thread::sleep(sleep);
    }
}

pub fn run_publish(args: PublishArgs) -> Result<ExitCode> {
    match args.command {
        PublishCommand::Connect {
            service,
            client_id,
            client_secret,
            token,
            json,
        } => connect(&service, client_id, client_secret, token, json),
        PublishCommand::Disconnect { service, json } => {
            let service = clean_service(&service)?;
            let paths = Paths::default();
            let mut connections = paths.load_connections()?;
            let before = connections.len();
            connections.retain(|c| c.service != service);
            paths.save_connections(&connections)?;
            if json {
                println!(
                    "{}",
                    json!({"service": service, "removed": before != connections.len()})
                );
            } else if before == connections.len() {
                println!("{service} was not connected.");
            } else {
                println!("Forgot {service}.");
            }
            Ok(ExitCode::SUCCESS)
        }
        PublishCommand::Add {
            clip,
            service,
            at,
            title,
            description,
            tags,
            privacy,
            json,
        } => add(clip, &service, at, title, description, tags, privacy, json),
        PublishCommand::List { json } => list(json),
        PublishCommand::Run {
            once,
            interval,
            json,
        } => run(once, interval, json),
        PublishCommand::Calendar { json } => calendar(json),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;
    use std::io::{Read, Write};
    use std::net::{SocketAddr, TcpListener, TcpStream};
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::{Arc, Mutex};
    use std::thread;

    #[derive(Debug, Clone)]
    struct Recorded {
        path: String,
        auth: String,
        body: String,
    }

    struct TestServer {
        base: String,
        requests: Arc<Mutex<Vec<Recorded>>>,
        stop: Arc<AtomicBool>,
        handle: Option<thread::JoinHandle<()>>,
    }

    impl TestServer {
        fn start() -> Self {
            let listener = TcpListener::bind("127.0.0.1:0").unwrap();
            let addr = listener.local_addr().unwrap();
            listener.set_nonblocking(true).unwrap();
            let base = format!("http://127.0.0.1:{}", addr.port());
            let requests = Arc::new(Mutex::new(Vec::new()));
            let stop = Arc::new(AtomicBool::new(false));
            let reqs = Arc::clone(&requests);
            let stopped = Arc::clone(&stop);
            let base_for_thread = base.clone();
            let handle = thread::spawn(move || {
                while !stopped.load(Ordering::SeqCst) {
                    match listener.accept() {
                        Ok((stream, _)) => handle_connection(stream, &base_for_thread, &reqs),
                        Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                            thread::sleep(Duration::from_millis(5));
                        }
                        Err(_) => break,
                    }
                }
            });
            Self {
                base,
                requests,
                stop,
                handle: Some(handle),
            }
        }

        fn api(&self) -> Api {
            Api {
                youtube_token: format!("{}/oauth/token", self.base),
                twitch_token: format!("{}/twitch/token", self.base),
                tiktok_token: format!("{}/tiktok/token", self.base),
                youtube_upload: format!("{}/upload", self.base),
                tiktok_upload: format!("{}/tiktok/upload", self.base),
            }
        }

        fn requests(&self) -> Vec<Recorded> {
            self.requests.lock().unwrap().clone()
        }
    }

    impl Drop for TestServer {
        fn drop(&mut self) {
            self.stop.store(true, Ordering::SeqCst);
            if let Ok(addr) = self
                .base
                .trim_start_matches("http://")
                .parse::<SocketAddr>()
            {
                let _ = TcpStream::connect(addr);
            }
            if let Some(handle) = self.handle.take() {
                let _ = handle.join();
            }
        }
    }

    fn handle_connection(mut stream: TcpStream, base: &str, requests: &Arc<Mutex<Vec<Recorded>>>) {
        let _ = stream.set_nonblocking(false);
        let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
        let mut raw = Vec::new();
        let mut buf = [0u8; 4096];
        let header_end = loop {
            match stream.read(&mut buf) {
                Ok(0) => return,
                Ok(n) => {
                    raw.extend_from_slice(&buf[..n]);
                    if let Some(pos) = raw.windows(4).position(|w| w == b"\r\n\r\n") {
                        break pos + 4;
                    }
                }
                Err(_) => return,
            }
        };
        let headers_text = String::from_utf8_lossy(&raw[..header_end]).to_string();
        let mut lines = headers_text.split("\r\n");
        let mut first = lines.next().unwrap_or("").split_whitespace();
        let _method = first.next().unwrap_or("");
        let path = first.next().unwrap_or("").to_string();
        let mut headers = HashMap::new();
        for line in lines {
            if let Some((key, value)) = line.split_once(':') {
                headers.insert(key.trim().to_ascii_lowercase(), value.trim().to_string());
            }
        }
        let length: usize = headers
            .get("content-length")
            .and_then(|value| value.parse().ok())
            .unwrap_or(0);
        while raw.len() < header_end + length {
            match stream.read(&mut buf) {
                Ok(0) => break,
                Ok(n) => raw.extend_from_slice(&buf[..n]),
                Err(_) => break,
            }
        }
        let body = String::from_utf8_lossy(&raw[header_end..raw.len().min(header_end + length)])
            .to_string();
        let auth = headers.get("authorization").cloned().unwrap_or_default();
        requests.lock().unwrap().push(Recorded {
            path: path.clone(),
            auth: auth.clone(),
            body,
        });

        let (status, extra_headers, response_body) = if path == "/oauth/token"
            || path == "/twitch/token"
            || path == "/tiktok/token"
        {
            (
                200,
                String::new(),
                r#"{"access_token":"fresh-token","refresh_token":"fresh-refresh","expires_in":3600}"#.to_string(),
            )
        } else if path == "/upload" {
            if auth == "Bearer fresh-token" {
                (200, format!("Location: {base}/video\r\n"), "{}".to_string())
            } else {
                (
                    401,
                    String::new(),
                    r#"{"error":"invalid_token"}"#.to_string(),
                )
            }
        } else if path == "/video" {
            (200, String::new(), r#"{"id":"vid123"}"#.to_string())
        } else {
            (404, String::new(), "{}".to_string())
        };
        let reason = match status {
            200 => "OK",
            401 => "Unauthorized",
            _ => "Not Found",
        };
        let response = format!(
            "HTTP/1.1 {status} {reason}\r\nContent-Type: application/json\r\nContent-Length: {}\r\n{extra_headers}Connection: close\r\n\r\n{response_body}",
            response_body.len()
        );
        let _ = stream.write_all(response.as_bytes());
    }

    fn temp_paths(name: &str) -> Paths {
        let dir = std::env::temp_dir().join(format!(
            "litscast-publish-test-{name}-{}-{}",
            std::process::id(),
            now()
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        Paths::for_dir(&dir)
    }

    fn seed(paths: &Paths, access_token: &str, expires_at: i64) {
        let clip = paths.dir.join("clip.mp4");
        fs::write(&clip, b"video-bytes").unwrap();
        let connection = Connection {
            service: "youtube".into(),
            access_token: access_token.into(),
            refresh_token: Some("old-refresh".into()),
            client_id: Some("client-id".into()),
            client_secret: Some("client-secret".into()),
            expires_at: Some(expires_at),
        };
        paths.save_connections(&[connection]).unwrap();
        let stamp = now();
        let job = Job {
            id: "pub-1".into(),
            clip: clip.to_string_lossy().to_string(),
            service: "youtube".into(),
            title: "Test clip".into(),
            description: String::new(),
            tags: vec![],
            privacy: None,
            scheduled_at: 0,
            status: "queued".into(),
            attempts: 0,
            retry_after: 0,
            error: String::new(),
            remote_url: String::new(),
            created_at: stamp,
            updated_at: stamp,
        };
        paths.save_store(&Store { jobs: vec![job] }).unwrap();
    }

    #[test]
    fn expired_token_is_refreshed_before_upload() {
        let server = TestServer::start();
        let api = server.api();
        let paths = temp_paths("expired");
        seed(&paths, "old-token", now() - 120);

        let _ = run_with(true, 1, true, &paths, &api).unwrap();

        let requests = server.requests();
        let token_index = requests
            .iter()
            .position(|r| r.path == "/oauth/token")
            .expect("a token refresh request");
        let upload_index = requests
            .iter()
            .position(|r| r.path == "/upload")
            .expect("an upload request");
        assert!(token_index < upload_index);
        let token = &requests[token_index];
        assert!(token.body.contains("grant_type=refresh_token"));
        assert!(token.body.contains("refresh_token=old-refresh"));
        assert!(token.body.contains("client_id=client-id"));
        assert_eq!(requests[upload_index].auth, "Bearer fresh-token");
        let store = paths.load_store().unwrap();
        assert_eq!(store.jobs[0].status, "uploaded");
        assert_eq!(store.jobs[0].remote_url, "https://youtu.be/vid123");
        let _ = fs::remove_dir_all(&paths.dir);
    }

    #[test]
    fn unauthorized_upload_refreshes_and_retries() {
        let server = TestServer::start();
        let api = server.api();
        let paths = temp_paths("401");
        seed(&paths, "old-token", now() + 3600);

        let _ = run_with(true, 1, true, &paths, &api).unwrap();

        let requests = server.requests();
        let uploads: Vec<_> = requests.iter().filter(|r| r.path == "/upload").collect();
        assert_eq!(uploads.len(), 2);
        assert_eq!(uploads[0].auth, "Bearer old-token");
        assert_eq!(uploads[1].auth, "Bearer fresh-token");
        assert_eq!(
            requests.iter().filter(|r| r.path == "/oauth/token").count(),
            1
        );
        let store = paths.load_store().unwrap();
        assert_eq!(store.jobs[0].status, "uploaded");
        let _ = fs::remove_dir_all(&paths.dir);
    }

    #[test]
    fn refreshed_token_is_saved_to_the_connections_file() {
        let server = TestServer::start();
        let api = server.api();
        let paths = temp_paths("saved");
        seed(&paths, "old-token", now() - 120);

        let _ = run_with(true, 1, true, &paths, &api).unwrap();

        let text = fs::read_to_string(paths.connections_path()).unwrap();
        let saved: Vec<Connection> = serde_json::from_str(&text).unwrap();
        assert_eq!(saved.len(), 1);
        assert_eq!(saved[0].access_token, "fresh-token");
        assert_eq!(saved[0].refresh_token.as_deref(), Some("fresh-refresh"));
        assert!(saved[0].expires_at.unwrap() >= now() + 3500);
        let _ = fs::remove_dir_all(&paths.dir);
    }

    #[test]
    fn corrupt_connections_are_an_error_not_an_empty_list() {
        let paths = temp_paths("corrupt");
        fs::write(paths.connections_path(), "{not json").unwrap();
        let error = paths.load_connections().unwrap_err();
        assert!(format!("{error:#}").contains("damaged"), "{error:#}");
        // The damaged file is left exactly as it was.
        assert_eq!(
            fs::read_to_string(paths.connections_path()).unwrap(),
            "{not json"
        );
        let _ = fs::remove_dir_all(&paths.dir);
    }

    #[cfg(unix)]
    #[test]
    fn connections_file_is_owner_only() {
        use std::os::unix::fs::PermissionsExt;
        let paths = temp_paths("private");
        seed(&paths, "old-token", now() + 3600);
        let mode = fs::metadata(paths.connections_path())
            .unwrap()
            .permissions()
            .mode();
        assert_eq!(mode & 0o777, 0o600);
        let _ = fs::remove_dir_all(&paths.dir);
    }

    #[test]
    fn server_replies_are_redacted_before_they_are_shown() {
        let reply = json!({
            "error": "invalid_grant",
            "access_token": "should-not-appear",
            "nested": {"refresh_token": "nor-this", "detail": "kept"}
        });
        let shown = safe_reply(&reply).to_string();
        assert!(!shown.contains("should-not-appear"), "{shown}");
        assert!(!shown.contains("nor-this"), "{shown}");
        assert!(shown.contains("invalid_grant"), "{shown}");
        assert!(shown.contains("kept"), "{shown}");
    }

    #[test]
    fn a_job_in_backoff_is_not_retried_yet() {
        let server = TestServer::start();
        let api = server.api();
        let paths = temp_paths("backoff");
        seed(&paths, "old-token", now() + 3600);
        let mut store = paths.load_store().unwrap();
        store.jobs[0].attempts = 1;
        store.jobs[0].retry_after = now() + 3600;
        paths.save_store(&store).unwrap();

        let _ = run_with(true, 1, true, &paths, &api).unwrap();

        assert!(server.requests().is_empty());
        let store = paths.load_store().unwrap();
        assert_eq!(store.jobs[0].status, "queued");
        assert_eq!(store.jobs[0].attempts, 1);
        let _ = fs::remove_dir_all(&paths.dir);
    }
}
