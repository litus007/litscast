//! Prototip de la màscara pròpia de càmera remota de Litscast.
//!
//! Reutilitza OBS Ninja (VDO.Ninja) com a transport WebRTC, però l'usuari
//! només veu pàgines de Litscast: configuració de la sala, enllaç d'invitació
//! i vista per a la font `browser`. Les pàgines incrusten el navegador
//! d'OBS Ninja amb la interfície tancada (`cleanoutput`, `hideheader`,
//! `noheader`, `transparent`).

use std::collections::HashMap;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex, atomic::{AtomicUsize, Ordering}};
use std::time::{Duration, Instant};

use anyhow::{Context, Result};



struct Config {
    base: Mutex<String>,
    vdo: String,
    hub: Hub,
}

/// Connections served at once; more are dropped.
const MAX_CONNECTIONS: usize = 32;
/// Rooms kept at once. Creating a room is unauthenticated (the first
/// caller sets its password), so without a cap a flood of invented room
/// names grows memory without bound and squats names.
const MAX_ROOMS: usize = 64;

#[derive(Default)]
struct Hub {
    rooms: Mutex<HashMap<String, Room>>,
}

struct Room {
    pw: String,
    created: Instant,
    active: bool,
    mic_on: bool,
    cam_on: bool,
    kicked: bool,
    last_seen: Option<Instant>,
    queue: Vec<(u64, &'static str)>,
    next_seq: u64,
}

impl Room {
    fn new(pw: String) -> Self {
        Self {
            pw,
            created: Instant::now(),
            active: false,
            mic_on: true,
            cam_on: true,
            kicked: false,
            last_seen: None,
            queue: Vec::new(),
            next_seq: 0,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct RoomStatus {
    pub connected: bool,
    pub active: bool,
    pub kicked: bool,
    pub mic: bool,
    pub cam: bool,
    pub pending: usize,
}

pub struct RemoteCameraServer {
    port: u16,
    config: Arc<Config>,
}

impl RemoteCameraServer {
    /// Starts the mask server on a background thread. Port 0 chooses a free
    /// port, which `local_url` reports.
    pub fn start(bind: &str, port: u16, public_url: Option<&str>, vdo: &str) -> Result<Self> {
        let listener = TcpListener::bind((bind, port))
            .with_context(|| format!("no s'ha pogut obrir {bind}:{port}"))?;
        listener.set_nonblocking(true)?;
        let port = listener.local_addr()?.port();
        let base = public_url
            .map(|url| url.trim().trim_end_matches('/').to_string())
            .filter(|url| !url.is_empty())
            .unwrap_or_else(|| format!("http://127.0.0.1:{port}"));
        let config = Arc::new(Config {
            base: Mutex::new(base),
            vdo: vdo.trim_end_matches('/').to_string(),
            hub: Hub::default(),
        });
        let worker = Arc::clone(&config);
        std::thread::Builder::new()
            .name("litscast-remote-camera".into())
            .spawn(move || {
                // One thread per connection, capped: a slow or silent
                // client must not block the guest's polling behind it,
                // and a flood must not spawn threads without bound.
                let live = Arc::new(AtomicUsize::new(0));
                loop {
                    match listener.accept() {
                        Ok((mut stream, _)) => {
                            if live.fetch_add(1, Ordering::SeqCst) >= MAX_CONNECTIONS {
                                live.fetch_sub(1, Ordering::SeqCst);
                                continue;
                            }
                            let worker = Arc::clone(&worker);
                            let live_conn = Arc::clone(&live);
                            let spawned = std::thread::Builder::new()
                                .name("litscast-remote-camera-conn".into())
                                .spawn(move || {
                                    let _ = stream.set_nonblocking(false);
                                    let _ = stream
                                        .set_read_timeout(Some(Duration::from_secs(5)));
                                    let _ = stream
                                        .set_write_timeout(Some(Duration::from_secs(5)));
                                    if let Err(error) = handle(&mut stream, &worker) {
                                        eprintln!("error en una petició: {error:#}");
                                    }
                                    live_conn.fetch_sub(1, Ordering::SeqCst);
                                });
                            if spawned.is_err() {
                                live.fetch_sub(1, Ordering::SeqCst);
                            }
                        }
                        Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                            std::thread::sleep(Duration::from_millis(10));
                        }
                        Err(_) => break,
                    }
                }
            })
            .context("no s'ha pogut iniciar el fil de la càmera remota")?;
        Ok(Self { port, config })
    }

    pub fn port(&self) -> u16 {
        self.port
    }

    pub fn local_url(&self) -> String {
        format!("http://127.0.0.1:{}/", self.port)
    }

    pub fn vdo(&self) -> &str {
        &self.config.vdo
    }

    pub fn base(&self) -> String {
        self.config
            .base
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .clone()
    }

    pub fn set_public_url(&self, url: &str) {
        let url = url.trim().trim_end_matches('/');
        let base = if url.is_empty() {
            format!("http://127.0.0.1:{}", self.port)
        } else {
            url.to_string()
        };
        *self
            .config
            .base
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner()) = base;
    }

    pub fn status(&self, room_id: &str, pw: &str) -> Option<RoomStatus> {
        if !valid_room(room_id) || !valid_password(pw) {
            return None;
        }
        let rooms = self
            .config
            .hub
            .rooms
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        match rooms.get(room_id) {
            Some(room) if same_password(&room.pw, pw) => {
                let fresh = room
                    .last_seen
                    .is_some_and(|seen| seen.elapsed() < Duration::from_secs(6));
                Some(RoomStatus {
                    connected: room.active && fresh && !room.kicked,
                    active: room.active && fresh,
                    kicked: room.kicked,
                    mic: room.mic_on,
                    cam: room.cam_on,
                    pending: room.queue.len(),
                })
            }
            _ => None,
        }
    }

    pub fn command(&self, room_id: &str, pw: &str, action: &str) -> bool {
        if !valid_room(room_id) || !valid_password(pw) {
            return false;
        }
        let Some(action) = parse_action(action) else {
            return false;
        };
        let mut rooms = self
            .config
            .hub
            .rooms
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let Some(room) = admit(&mut rooms, room_id, pw) else {
            return false;
        };
        room.next_seq += 1;
        room.queue.push((room.next_seq, action));
        if room.queue.len() > 32 {
            room.queue.remove(0);
        }
        if action == "kick" {
            room.kicked = true;
        }
        true
    }
}

/// A random code from `alphabet`, for room names and passwords.
pub fn new_code(length: usize, alphabet: &str) -> String {
    let alphabet: Vec<char> = alphabet.chars().collect();
    if alphabet.is_empty() || length == 0 {
        return String::new();
    }
    // Room names and passwords are credentials: draw them from the OS
    // random generator, rejecting bytes that would bias the choice.
    // Failing loudly beats minting a guessable password.
    let limit = 256 - (256 % alphabet.len());
    let mut out = String::with_capacity(length);
    let mut bytes = [0u8; 32];
    while out.chars().count() < length {
        getrandom::fill(&mut bytes).expect("the OS random generator is unavailable");
        for byte in bytes {
            if usize::from(byte) < limit {
                out.push(alphabet[usize::from(byte) % alphabet.len()]);
                if out.chars().count() == length {
                    break;
                }
            }
        }
    }
    out
}

fn handle(stream: &mut TcpStream, config: &Config) -> Result<()> {
    // Read until the header block ends (it may arrive in pieces), capped.
    let mut buffer: Vec<u8> = Vec::new();
    let mut chunk = [0u8; 4096];
    loop {
        let read = stream.read(&mut chunk)?;
        if read == 0 {
            break;
        }
        buffer.extend_from_slice(&chunk[..read]);
        if buffer.windows(4).any(|w| w == b"\r\n\r\n") || buffer.len() >= 16 * 1024 {
            break;
        }
    }
    if buffer.is_empty() {
        return Ok(());
    }
    let request = String::from_utf8_lossy(&buffer);
    let line = request.lines().next().unwrap_or_default();
    let mut parts = line.split_whitespace();
    let method = parts.next().unwrap_or_default();
    let target = parts.next().unwrap_or("/");
    let (path, raw_query) = target.split_once('?').unwrap_or((target, ""));
    let query = decode_query(raw_query);
    match path {
        "/api/command" => {
            if method != "POST" {
                return respond(stream, "405 Method Not Allowed", "text/plain; charset=utf-8", "Només POST");
            }
            return api_command(stream, config, &query);
        }
        "/api/room" => {
            if method != "GET" {
                return respond(stream, "405 Method Not Allowed", "text/plain; charset=utf-8", "Només GET");
            }
            return api_room(stream, config, &query);
        }
        "/api/status" => {
            if method != "GET" {
                return respond(stream, "405 Method Not Allowed", "text/plain; charset=utf-8", "Només GET");
            }
            return api_status(stream, config, &query);
        }
        _ => {}
    }
    if method != "GET" && method != "HEAD" {
        return respond(stream, "405 Method Not Allowed", "text/plain; charset=utf-8", "Només GET");
    }
    if path == "/logo.png" {
        let body = if method == "HEAD" { &[][..] } else { LOGO };
        return respond_bytes(stream, "200 OK", "image/png", body);
    }
    let (status, body) = match path {
        "/" | "/host" | "/index.html" => ("200 OK", render_page(HOST_HTML, config)),
        "/join" => ("200 OK", render_page(JOIN_HTML, config)),
        "/view" => ("200 OK", render_page(VIEW_HTML, config)),
        "/health" => ("200 OK", "ok".to_string()),
        _ => ("404 Not Found", render_page(NOT_FOUND_HTML, config)),
    };
    let body = if method == "HEAD" { String::new() } else { body };
    respond(stream, status, "text/html; charset=utf-8", &body)
}

fn valid_room(id: &str) -> bool {
    !id.is_empty() && id.len() <= 30 && id.bytes().all(|byte| byte.is_ascii_alphanumeric())
}

fn valid_password(pw: &str) -> bool {
    !pw.is_empty() && pw.len() <= 80
}

fn parse_action(value: &str) -> Option<&'static str> {
    match value {
        "mic_on" => Some("mic_on"),
        "mic_off" => Some("mic_off"),
        "cam_on" => Some("cam_on"),
        "cam_off" => Some("cam_off"),
        "cam_toggle" => Some("cam_toggle"),
        "kick" => Some("kick"),
        _ => None,
    }
}

fn decode_query(query: &str) -> HashMap<String, String> {
    let mut map = HashMap::new();
    for pair in query.split('&').filter(|pair| !pair.is_empty()) {
        let (key, value) = pair.split_once('=').unwrap_or((pair, ""));
        map.insert(percent_decode(key), percent_decode(value));
    }
    map
}

fn percent_decode(value: &str) -> String {
    let bytes = value.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'+' => {
                out.push(b' ');
                i += 1;
            }
            b'%' if i + 2 < bytes.len() => {
                let hex = std::str::from_utf8(&bytes[i + 1..i + 3]).ok();
                match hex.and_then(|hex| u8::from_str_radix(hex, 16).ok()) {
                    Some(byte) => {
                        out.push(byte);
                        i += 3;
                    }
                    None => {
                        out.push(b'%');
                        i += 1;
                    }
                }
            }
            byte => {
                out.push(byte);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn prune_rooms(rooms: &mut HashMap<String, Room>) {
    rooms.retain(|_, room| match room.last_seen {
        Some(seen) => seen.elapsed() < Duration::from_secs(3600),
        // Created but never joined: a squatted or abandoned name frees
        // itself quickly instead of being kept forever.
        None => room.created.elapsed() < Duration::from_secs(600),
    });
}

/// The room for `room_id`, creating it under `pw` if it is new and there
/// is room for it. `None` when the password is wrong or the cap is hit.
fn admit<'a>(
    rooms: &'a mut HashMap<String, Room>,
    room_id: &str,
    pw: &str,
) -> Option<&'a mut Room> {
    prune_rooms(rooms);
    if !rooms.contains_key(room_id) && rooms.len() >= MAX_ROOMS {
        return None;
    }
    let room = rooms
        .entry(room_id.to_string())
        .or_insert_with(|| Room::new(pw.to_string()));
    same_password(&room.pw, pw).then_some(room)
}

/// Compare without an early exit on the first differing byte.
fn same_password(expected: &str, given: &str) -> bool {
    let (expected, given) = (expected.as_bytes(), given.as_bytes());
    let mut diff = expected.len() ^ given.len();
    for index in 0..expected.len().max(given.len()) {
        diff |= usize::from(
            expected.get(index).copied().unwrap_or(0) ^ given.get(index).copied().unwrap_or(0),
        );
    }
    diff == 0
}

fn api_command(stream: &mut TcpStream, config: &Config, query: &HashMap<String, String>) -> Result<()> {
    let room_id = query.get("room").map(String::as_str).unwrap_or("");
    let pw = query.get("pw").map(String::as_str).unwrap_or("");
    let Some(action) = query.get("action").and_then(|value| parse_action(value)) else {
        return respond(
            stream,
            "400 Bad Request",
            "application/json; charset=utf-8",
            r#"{"error":"action"}"#,
        );
    };
    if !valid_room(room_id) || !valid_password(pw) {
        return respond(
            stream,
            "400 Bad Request",
            "application/json; charset=utf-8",
            r#"{"error":"room"}"#,
        );
    }
    let mut rooms = config
        .hub
        .rooms
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    let Some(room) = admit(&mut rooms, room_id, pw) else {
        return respond(
            stream,
            "403 Forbidden",
            "application/json; charset=utf-8",
            r#"{"error":"password"}"#,
        );
    };
    room.next_seq += 1;
    room.queue.push((room.next_seq, action));
    if room.queue.len() > 32 {
        room.queue.remove(0);
    }
    if action == "kick" {
        room.kicked = true;
    }
    drop(rooms);
    respond(stream, "200 OK", "application/json; charset=utf-8", r#"{"ok":true}"#)
}

fn api_room(stream: &mut TcpStream, config: &Config, query: &HashMap<String, String>) -> Result<()> {
    let room_id = query.get("room").map(String::as_str).unwrap_or("");
    let pw = query.get("pw").map(String::as_str).unwrap_or("");
    if !valid_room(room_id) || !valid_password(pw) {
        return respond(
            stream,
            "400 Bad Request",
            "application/json; charset=utf-8",
            r#"{"error":"room"}"#,
        );
    }
    let since: u64 = query
        .get("since")
        .and_then(|value| value.parse().ok())
        .unwrap_or(0);
    let active = query.get("active").is_some_and(|value| value == "1");
    let mic_on = query.get("mic").map_or(true, |value| value != "0");
    let cam_on = query.get("cam").map_or(true, |value| value != "0");
    let mut rooms = config
        .hub
        .rooms
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    let Some(room) = admit(&mut rooms, room_id, pw) else {
        return respond(
            stream,
            "403 Forbidden",
            "application/json; charset=utf-8",
            r#"{"error":"password"}"#,
        );
    };
    room.last_seen = Some(Instant::now());
    if !room.kicked {
        room.active = active;
    }
    room.mic_on = mic_on;
    room.cam_on = cam_on;
    let commands: Vec<serde_json::Value> = room
        .queue
        .iter()
        .filter(|(seq, _)| *seq > since)
        .map(|(seq, action)| serde_json::json!({"seq": seq, "action": action}))
        .collect();
    room.queue.retain(|(seq, _)| *seq > since);
    let kicked = room.kicked;
    drop(rooms);
    let body = serde_json::json!({"commands": commands, "kicked": kicked}).to_string();
    respond(stream, "200 OK", "application/json; charset=utf-8", &body)
}

fn api_status(stream: &mut TcpStream, config: &Config, query: &HashMap<String, String>) -> Result<()> {
    let room_id = query.get("room").map(String::as_str).unwrap_or("");
    let pw = query.get("pw").map(String::as_str).unwrap_or("");
    if !valid_room(room_id) || !valid_password(pw) {
        return respond(
            stream,
            "400 Bad Request",
            "application/json; charset=utf-8",
            r#"{"error":"room"}"#,
        );
    }
    let rooms = config
        .hub
        .rooms
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    let (connected, active, kicked, mic_on, cam_on, pending) = match rooms.get(room_id) {
        Some(room) if same_password(&room.pw, pw) => {
            let fresh = room
                .last_seen
                .is_some_and(|seen| seen.elapsed() < Duration::from_secs(6));
            (
                room.active && fresh && !room.kicked,
                room.active && fresh,
                room.kicked,
                room.mic_on,
                room.cam_on,
                room.queue.len(),
            )
        }
        Some(_) => {
            return respond(
                stream,
                "403 Forbidden",
                "application/json; charset=utf-8",
                r#"{"error":"password"}"#,
            );
        }
        None => (false, false, false, true, true, 0),
    };
    drop(rooms);
    let body = serde_json::json!({
        "connected": connected,
        "active": active,
        "kicked": kicked,
        "mic": mic_on,
        "cam": cam_on,
        "pending": pending,
    })
    .to_string();
    respond(stream, "200 OK", "application/json; charset=utf-8", &body)
}

fn respond(stream: &mut TcpStream, status: &str, content_type: &str, body: &str) -> Result<()> {
    let response = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    stream.write_all(response.as_bytes())?;
    stream.flush()?;
    Ok(())
}

const LOGO: &[u8] = include_bytes!("../../../assets/litscast-logo.png");

fn respond_bytes(stream: &mut TcpStream, status: &str, content_type: &str, body: &[u8]) -> Result<()> {
    let head = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nCache-Control: max-age=3600\r\nConnection: close\r\n\r\n",
        body.len()
    );
    stream.write_all(head.as_bytes())?;
    stream.write_all(body)?;
    stream.flush()?;
    Ok(())
}

fn render_page(template: &str, config: &Config) -> String {
    let base = config
        .base
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .clone();
    template
        .replace("__PAGE_STYLE__", PAGE_STYLE)
        .replace("__VDO_ORIGIN__", &js_string(&config.vdo))
        .replace("__DEFAULT_BASE__", &js_string(&base))
}

fn js_string(value: &str) -> String {
    serde_json::to_string(value)
        .unwrap_or_else(|_| "\"\"".into())
        .replace('<', "\\u003c")
}

#[cfg(test)]
fn enc(value: &str) -> String {
    let mut out = String::new();
    for byte in value.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~') {
            out.push(byte as char);
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

/// Enllaç de publicació per a l'invitat, amb la interfície d'OBS Ninja tancada.
#[cfg(test)]
fn push_url(
    vdo: &str,
    id: &str,
    password: &str,
    name: &str,
    quality: &str,
    bitrate: &str,
) -> String {
    format!(
        "{vdo}/?push={}&room={}&password={}&label={}&quality={}&videobitrate={}&consent&autostart&webcam&cleanoutput&hideheader&noheader&transparent",
        enc(id),
        enc(id),
        enc(password),
        enc(name),
        enc(quality),
        enc(bitrate)
    )
}

/// Enllaç de visualització per a la font `browser` de Litscast.
#[cfg(test)]
fn view_url(
    vdo: &str,
    id: &str,
    password: &str,
    quality: &str,
    bitrate: &str,
    preview: bool,
) -> String {
    let audio = if preview { "&noaudio" } else { "" };
    format!(
        "{vdo}/?view={}&room={}&password={}&quality={}&videobitrate={}&solo&cleanoutput&hideheader&noheader&transparent{audio}",
        enc(id),
        enc(id),
        enc(password),
        enc(quality),
        enc(bitrate)
    )
}

const PAGE_STYLE: &str = r#"
*{box-sizing:border-box}html,body{margin:0;min-height:100%;background:#14110e;color:#f4efe5;font-family:system-ui,-apple-system,'Segoe UI',Roboto,sans-serif}
body{display:flex;flex-direction:column}header{display:flex;align-items:center;gap:12px;padding:14px 18px;background:#1d1914;border-bottom:1px solid #33291f}
.logo{width:34px;height:34px;border-radius:9px;object-fit:cover;display:block;flex:none}
h1{font-size:19px;margin:0;font-weight:700}.sub{color:#b9ac9b;font-size:13px;margin-top:2px}
.badge{margin-left:auto;border:1px solid #f5b942;color:#f5b942;border-radius:999px;padding:4px 10px;font-size:12px;white-space:nowrap}
main{flex:1;width:100%;max-width:1060px;margin:0 auto;padding:20px;display:grid;gap:18px}
.card{background:#1c1712;border:1px solid #342a20;border-radius:14px;padding:18px}
h2{font-size:14px;text-transform:uppercase;letter-spacing:.08em;color:#c9bda9;margin:0 0 12px}
label{display:block;font-size:13px;color:#d8cdbb;margin:0 0 5px}
input,select{width:100%;padding:11px 12px;border-radius:9px;border:1px solid #4a3b2d;background:#120f0b;color:#f4efe5;font-size:16px;min-width:0}
input:focus,select:focus{outline:2px solid #f5b942;outline-offset:1px}
.row{display:grid;grid-template-columns:repeat(auto-fit,minmax(170px,1fr));gap:12px}
.field{margin-bottom:12px}.actions{display:flex;flex-wrap:wrap;gap:10px;margin-top:6px}
button{cursor:pointer;border:0;border-radius:10px;padding:12px 16px;font-size:15px;font-weight:700;background:#2a231c;color:#f4efe5}
button:hover{filter:brightness(1.12)}button:disabled{opacity:.45;cursor:not-allowed;filter:none}button.primary{background:#f5b942;color:#1a1208}button.danger{background:#c94d4d;color:#fff}
.hint{color:#b9ac9b;font-size:13px;line-height:1.45}.linkrow{display:flex;gap:8px;margin-top:6px}.linkrow input{font-size:13px}.linkrow button{white-space:nowrap;padding:10px 12px}
.stage{position:relative;background:#000;border:1px solid #342a20;border-radius:14px;overflow:hidden;aspect-ratio:16/9;width:100%}
.stage iframe{position:absolute;inset:0;width:100%;height:100%;border:0;background:#000}
.stage .empty{position:absolute;inset:0;display:grid;place-items:center;color:#8d8070;font-size:14px;padding:20px;text-align:center}
.guest main{max-width:900px;padding:0 0 18px;gap:0}.guest .bar{position:relative;z-index:2;display:flex;align-items:center;gap:10px;padding:12px 16px;background:#1d1914;border-bottom:1px solid #33291f}
.guest .bar .name{font-weight:700;overflow:hidden;text-overflow:ellipsis;white-space:nowrap}
.guest .stage{border-radius:0;border-left:0;border-right:0}
.guest .controls{padding:14px 16px;display:flex;flex-wrap:wrap;gap:10px;align-items:center;background:#1d1914}
.guest .controls button{flex:1;min-width:160px}
#viewPage{background:#000;overflow:hidden}#viewPage iframe{position:fixed;inset:0;width:100%;height:100%;border:0;background:#000}
#viewLoading{position:fixed;inset:0;display:grid;place-items:center;color:#777;font-family:system-ui,sans-serif;font-size:13px;pointer-events:none}
.view-logo{position:fixed;right:14px;bottom:14px;width:56px;height:56px;border-radius:12px;z-index:5;opacity:.92;pointer-events:none;box-shadow:0 2px 10px rgba(0,0,0,.55)}
@media (max-width:640px){.badge{display:none}main{padding:14px}.guest .controls button{min-width:100%}}
"#;

const HOST_HTML: &str = r##"<!doctype html>
<html lang="ca"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>Litscast · Càmera remota</title><style>__PAGE_STYLE__</style></head>
<body>
<header><img class="logo" src="/logo.png" alt="Litscast"><div><h1>Litscast · Càmera remota</h1><div class="sub">Convida algú a compartir la càmera del seu mòbil o ordinador</div></div><span class="badge">Màscara pròpia</span></header>
<main>
<section class="card">
<h2>1. Sala i invitació</h2>
<div class="row">
<div class="field"><label for="guest">Nom de l'invitat</label><input id="guest" value="Convidat" maxlength="40"></div>
<div class="field"><label for="quality">Qualitat</label><select id="quality"><option value="720p">720p · 2,5 Mb/s</option><option value="1080p" selected>1080p · 4,5 Mb/s</option><option value="360p">360p · 1,2 Mb/s</option></select></div>
<div class="field"><label for="base">Adreça pública per als enllaços</label><input id="base" placeholder="http://192.168.0.10:8787"></div>
</div>
<div class="actions"><button id="newRoom">Genera una sala nova</button><button id="reload">Actualitza els enllaços</button></div>
<div class="field" style="margin-top:14px"><label>Enllaç per a l'invitat (obre'l al navegador del mòbil o ordinador)</label><div class="linkrow"><input id="invite" readonly><button id="copyInvite">Copia</button></div></div>
<div class="field"><label>Adreça per a la font Navegador de Litscast</label><div class="linkrow"><input id="viewLink" readonly><button id="copyView">Copia</button></div></div>
<p class="hint" id="warn" style="display:none;color:#f0a35e"></p>
<p class="hint">Afegeix aquesta adreça com a font <b>Navegador</b> a l'escena de Litscast. La vista mostra només el vídeo de l'invitat, amb la marca de Litscast. Si l'invitat encara no ha començat, la imatge apareix quan comparteixi la càmera.</p>
</section>
<iframe id="directorFrame" allow="autoplay; fullscreen" title="Director de la càmera remota" style="position:absolute;width:0;height:0;border:0;visibility:hidden" aria-hidden="true"></iframe>
<section class="card">
<h2>2. Vista prèvia</h2>
<div class="stage"><div class="empty" id="previewEmpty">Prem «Carrega la vista prèvia» per veure la càmera remota aquí mateix.</div><iframe id="previewFrame" allow="autoplay; fullscreen; camera; microphone" title="Vista prèvia de la càmera remota"></iframe></div>
<div class="actions"><button id="loadPreview" class="primary">Carrega la vista prèvia</button><button id="stopPreview">Atura la vista prèvia</button></div>
<p class="hint" id="previewStatus">La vista prèvia no porta so per evitar acoblament; la font Navegador de Litscast sí que el rep.</p>
</section>
<section class="card">
<h2>3. Controls de l'amfitrió</h2>
<p class="hint" id="guestState">Cap invitat connectat. Els controls s'activen quan l'invitat comença a compartir.</p>
<div class="actions"><button id="micBtn" disabled>Silencia el micròfon</button><button id="camBtn" disabled>Atura la càmera</button><button id="kickBtn" class="danger" disabled>Expulsa l'invitat</button></div>
<p class="hint" id="controlStatus">Les ordres arriben a la pàgina de l'invitat en un segon.</p>
</section>
</main>
<script>
const DEFAULT_BASE = __DEFAULT_BASE__;
const VDO = __VDO_ORIGIN__;
const frameOrigin = new URL(VDO).origin;
const $ = id => document.getElementById(id);
const enc = encodeURIComponent;
function randomChars(n, alphabet) {
  const bytes = new Uint8Array(n);
  crypto.getRandomValues(bytes);
  let out = '';
  for (const b of bytes) out += alphabet[b % alphabet.length];
  return out;
}
const state = { id: '', pw: '' };
function newRoom() {
  state.id = 'litscast' + randomChars(10, 'abcdefghijklmnopqrstuvwxyz0123456789');
  state.pw = randomChars(12, 'ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz23456789');
  $('directorFrame').src = `${VDO}/?director=${enc(state.id)}&password=${enc(state.pw)}&cleanoutput&hideheader&noheader&transparent`;
}
function cleanBase() {
  return ($('base').value.trim() || DEFAULT_BASE).replace(/\/+$/, '');
}
function bitrate() {
  return $('quality').selectedOptions[0] && $('quality').value === '1080p' ? '4500' : ($('quality').value === '360p' ? '1200' : '2500');
}
function inviteUrl() {
  const params = `id=${enc(state.id)}&pw=${enc(state.pw)}&name=${enc($('guest').value.trim() || 'Convidat')}&quality=${enc($('quality').value)}&bitrate=${enc(bitrate())}`;
  return `${cleanBase()}/join?${params}`;
}
function viewUrl(preview) {
  return `${location.origin}/view?id=${enc(state.id)}&pw=${enc(state.pw)}&quality=${enc($('quality').value)}&bitrate=${enc(bitrate())}` + (preview ? '&preview=1' : '');
}
function refreshLinks() {
  $('invite').value = inviteUrl();
  $('viewLink').value = viewUrl(false);
  const base = cleanBase();
  const local = /^https?:\/\/(127\.0\.0\.1|localhost)(:|\/|$)/.test(base);
  const insecure = /^http:\/\//.test(base) && !local;
  $('warn').style.display = (local || insecure) ? '' : 'none';
  $('warn').textContent = local
    ? 'Aquesta adreça només funciona en aquest ordinador. Per convidar un mòbil o un altre ordinador, posa una adreça HTTPS de túnel a «Adreça pública».'
    : (insecure ? 'Aquesta adreça és HTTP. Els navegadors bloquegen la càmera i el micròfon fora de localhost; fes servir una adreça HTTPS (túnel) per convidar algú.' : '');
}
async function copy(input) {
  input.select();
  try { await navigator.clipboard.writeText(input.value); }
  catch (e) { document.execCommand('copy'); }
  const old = input.value; input.value = 'Copiat!';
  setTimeout(() => { input.value = old; }, 900);
}
const hostState = { connected: false, mic: true, cam: true, kicked: false, timer: 0 };
async function hostApi(path, extra = {}, method = 'GET') {
  const qs = new URLSearchParams({ room: state.id, pw: state.pw, ...extra });
  const res = await fetch(`${path}?${qs}`, { method, cache: 'no-store' });
  if (!res.ok) throw new Error('api');
  return res.json();
}
function renderControls() {
  const on = hostState.connected && !hostState.kicked;
  $('micBtn').disabled = !on;
  $('camBtn').disabled = !on;
  $('kickBtn').disabled = !on;
  $('micBtn').textContent = hostState.mic ? 'Silencia el micròfon' : 'Activa el micròfon';
  $('camBtn').textContent = hostState.cam ? 'Atura la càmera' : 'Activa la càmera';
  if (hostState.kicked) {
    $('guestState').textContent = "Has expulsat l'invitat. Fes servir una sala nova per convidar-ne un altre.";
  } else if (!hostState.connected) {
    $('guestState').textContent = "Cap invitat connectat. Els controls s'activen quan l'invitat comença a compartir.";
  } else {
    $('guestState').textContent = `Invitat connectat · Micròfon ${hostState.mic ? 'actiu' : 'silenciat'} · Càmera ${hostState.cam ? 'activa' : 'aturada'}`;
  }
}
async function pollHost() {
  try {
    const data = await hostApi('/api/status');
    hostState.connected = !!data.connected;
    hostState.mic = data.mic !== false;
    hostState.cam = data.cam !== false;
    hostState.kicked = !!data.kicked;
  } catch (e) {}
  renderControls();
  clearTimeout(hostState.timer);
  hostState.timer = setTimeout(pollHost, 800);
}
function sendDirector(action, value) {
  const msg = { action, target: state.id };
  if (value !== undefined) msg.value = value;
  try { $('directorFrame').contentWindow.postMessage(msg, frameOrigin); } catch (e) {}
}
async function sendAction(action) {
  if (action === 'mic_off') sendDirector('mic', false);
  else if (action === 'mic_on') sendDirector('mic', true);
  else if (action === 'cam_off') sendDirector('camera', false);
  else if (action === 'cam_on') sendDirector('camera', true);
  else if (action === 'cam_toggle') sendDirector('camera', 'toggle');
  else if (action === 'kick') sendDirector('hangup');
  try { await hostApi('/api/command', { action }, 'POST'); } catch (e) {}
  $('controlStatus').textContent = 'Ordre enviada.';
  setTimeout(() => { $('controlStatus').textContent = 'Les ordres arriben a la pàgina de l\'invitat en un segon.'; }, 1200);
}
$('micBtn').onclick = () => sendAction(hostState.mic ? 'mic_off' : 'mic_on');
$('camBtn').onclick = () => sendAction(hostState.cam ? 'cam_off' : 'cam_on');
$('kickBtn').onclick = () => {
  sendAction('kick');
  $('previewFrame').src = 'about:blank';
  $('previewEmpty').style.display = 'grid';
  $('previewStatus').textContent = 'Invitat expulsat.';
};
$('newRoom').onclick = () => {
  newRoom();
  refreshLinks();
  $('previewFrame').src = 'about:blank';
  $('previewEmpty').style.display = 'grid';
  hostState.connected = false;
  hostState.mic = true;
  hostState.cam = true;
  hostState.kicked = false;
  renderControls();
};
$('reload').onclick = refreshLinks;
$('guest').oninput = refreshLinks;
$('quality').onchange = refreshLinks;
$('base').oninput = refreshLinks;
$('copyInvite').onclick = () => copy($('invite'));
$('copyView').onclick = () => copy($('viewLink'));
$('loadPreview').onclick = () => {
  $('previewEmpty').style.display = 'none';
  $('previewFrame').src = viewUrl(true);
  $('previewStatus').textContent = 'Esperant l\'invitat. Quan premi «Comença a compartir» a la seva pàgina, la imatge sortirà aquí.';
};
$('stopPreview').onclick = () => {
  $('previewFrame').src = 'about:blank';
  $('previewEmpty').style.display = 'grid';
  $('previewStatus').textContent = 'Vista prèvia aturada.';
};
newRoom();
$('base').value = DEFAULT_BASE;
refreshLinks();
renderControls();
pollHost();
</script>
</body></html>"##;

const JOIN_HTML: &str = r##"<!doctype html>
<html lang="ca"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>Litscast · Comparteix la càmera</title><style>__PAGE_STYLE__</style></head>
<body class="guest">
<div class="bar"><img class="logo" src="/logo.png" alt="Litscast"><div><div class="name" id="title">Litscast</div><div class="sub">Càmera remota · invitació</div></div><span class="badge">Litscast</span></div>
<div class="stage"><div class="empty" id="empty">Encara no comparteixes la càmera. Prem el botó de sota per començar.</div><iframe id="frame" allow="camera; microphone; fullscreen; display-capture; autoplay" title="Càmera"></iframe></div>
<div class="controls"><button id="start" class="primary">Comença a compartir</button><button id="stop" class="danger" style="display:none">Atura i tanca</button></div>
<div class="controls" id="shareControls" style="display:none"><button id="micBtn">Micròfon: actiu</button><button id="camBtn">Càmera: activa</button></div>
<div class="controls"><p class="hint" id="status" style="margin:0;flex:1">En prémer, el navegador et demanarà permís per a la càmera i el micròfon. La imatge i el so van directament a l'operador de Litscast.</p></div>
<script>
const VDO = __VDO_ORIGIN__;
const params = new URLSearchParams(location.search);
const id = params.get('id') || '';
const pw = params.get('pw') || '';
const name = params.get('name') || 'Convidat';
const quality = ['720p', '1080p', '360p'].includes(params.get('quality')) ? params.get('quality') : '720p';
const bitrate = params.get('bitrate') || (quality === '1080p' ? '4500' : quality === '360p' ? '1200' : '2500');
const $ = s => document.getElementById(s);
const frameOrigin = new URL(VDO).origin;
let micOn = true;
let camOn = true;
let active = false;
let kicked = false;
let since = 0;
function shareControls(show) {
  $('shareControls').style.display = show ? 'flex' : 'none';
}
function setMic(on) {
  micOn = on;
  if (active) sendCommand({ mic: on });
  $('micBtn').textContent = on ? 'Micròfon: actiu' : 'Micròfon: silenciat';
}
function setCam(on) {
  camOn = on;
  if (active) sendCommand({ camera: on });
  $('camBtn').textContent = on ? 'Càmera: activa' : 'Càmera: aturada';
}
function resetToggles() {
  micOn = true;
  camOn = true;
  $('micBtn').textContent = 'Micròfon: actiu';
  $('camBtn').textContent = 'Càmera: activa';
}
$('title').textContent = name + ' · Litscast';
function pushUrl() {
  const q = `push=${encodeURIComponent(id)}&room=${encodeURIComponent(id)}&password=${encodeURIComponent(pw)}&label=${encodeURIComponent(name)}&quality=${encodeURIComponent(quality)}&videobitrate=${encodeURIComponent(bitrate)}&consent&autostart&webcam&cleanoutput&hideheader&noheader&transparent`;
  return `${VDO}/?${q}`;
}
function stop() {
  active = false;
  $('frame').src = 'about:blank';
  $('start').style.display = '';
  $('stop').style.display = 'none';
  shareControls(false);
  resetToggles();
  $('empty').style.display = 'grid';
  $('empty').textContent = 'Càmera aturada. Pots tancar aquesta pàgina.';
  $('status').textContent = 'Has aturat la càmera.';
}
function sendCommand(command) {
  try { $('frame').contentWindow.postMessage(command, frameOrigin); } catch (e) {}
}
if (!/^[A-Za-z0-9]{1,30}$/.test(id)) {
  $('start').disabled = true;
  $('empty').textContent = 'Falta el codi de la sala o no és vàlid. Demana un enllaç nou a l\'operador.';
  $('status').textContent = 'Aquest enllaç no és complet.';
} else {
  $('start').onclick = () => {
    $('empty').style.display = 'none';
    $('frame').src = pushUrl();
    $('start').style.display = 'none';
    $('stop').style.display = '';
    shareControls(true);
    active = true;
    $('status').textContent = 'Demanant permís per a la càmera i el micròfon…';
  };
  $('stop').onclick = stop;
  $('micBtn').onclick = () => setMic(!micOn);
  $('camBtn').onclick = () => setCam(!camOn);
  function applyAction(action) {
    if (action === 'kick') {
      kicked = true;
      active = false;
      stop();
      $('start').disabled = true;
      $('empty').style.display = 'grid';
      $('empty').textContent = "L'amfitrió t'ha tret de la sessió. Pots tancar aquesta pàgina.";
      $('status').textContent = "Has estat expulsat per l'amfitrió.";
      return;
    }
    if (action === 'mic_on' || action === 'mic_off') {
      setMic(action === 'mic_on');
      $('status').textContent = action === 'mic_on'
        ? "L'amfitrió ha activat el micròfon."
        : "L'amfitrió ha silenciat el micròfon.";
    } else if (action === 'cam_on' || action === 'cam_off') {
      setCam(action === 'cam_on');
      $('status').textContent = action === 'cam_on'
        ? "L'amfitrió ha activat la càmera."
        : "L'amfitrió ha aturat la càmera.";
    } else if (action === 'cam_toggle') {
      setCam(!camOn);
    }
  }
  async function poll() {
    if (kicked) return;
    try {
      const qs = new URLSearchParams({ room: id, pw, since: String(since), active: active ? '1' : '0', mic: micOn ? '1' : '0', cam: camOn ? '1' : '0' });
      const res = await fetch(`/api/room?${qs}`, { cache: 'no-store' });
      if (res.ok) {
        const data = await res.json();
        for (const command of data.commands || []) {
          since = Math.max(since, command.seq || 0);
          applyAction(command.action);
        }
      }
    } catch (e) {}
    setTimeout(poll, 800);
  }
  poll();
  window.addEventListener('message', event => {
    if (kicked || event.source !== $('frame').contentWindow) return;
    if (!event.data || event.data.action !== 'push-connection') return;
    $('status').textContent = event.data.value
      ? 'Connectat amb Litscast. La càmera s\'està enviant.'
      : 'Esperant l\'operador de Litscast…';
  });
}
</script>
</body></html>"##;

const VIEW_HTML: &str = r##"<!doctype html>
<html lang="ca"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>Litscast · Vista de càmera remota</title><style>__PAGE_STYLE__</style></head>
<body id="viewPage">
<div id="viewLoading">Connectant la càmera remota…</div>
<iframe id="frame" allow="autoplay; fullscreen" title="Càmera remota"></iframe>
<img class="view-logo" src="/logo.png" alt="Litscast">
<script>
const VDO = __VDO_ORIGIN__;
const params = new URLSearchParams(location.search);
const id = params.get('id') || '';
const pw = params.get('pw') || '';
const quality = ['720p', '1080p', '360p'].includes(params.get('quality')) ? params.get('quality') : '1080p';
const bitrate = params.get('bitrate') || (quality === '1080p' ? '4500' : quality === '360p' ? '1200' : '2500');
const preview = params.get('preview') === '1';
const frame = document.getElementById('frame');
if (/^[A-Za-z0-9]{1,30}$/.test(id)) {
  const q = `view=${encodeURIComponent(id)}&room=${encodeURIComponent(id)}&password=${encodeURIComponent(pw)}&quality=${encodeURIComponent(quality)}&videobitrate=${encodeURIComponent(bitrate)}&solo&cleanoutput&hideheader&noheader&transparent` + (preview ? '&noaudio' : '');
  frame.src = `${VDO}/?${q}`;
  frame.addEventListener('load', () => { document.getElementById('viewLoading').style.display = 'none'; });
} else {
  document.getElementById('viewLoading').textContent = 'Falta el codi de la sala.';
}
</script>
</body></html>"##;

const NOT_FOUND_HTML: &str = r##"<!doctype html>
<html lang="ca"><head><meta charset="utf-8"><title>Litscast · No trobat</title><style>__PAGE_STYLE__</style></head>
<body><header><img class="logo" src="/logo.png" alt="Litscast"><div><h1>Litscast · Càmera remota</h1></div></header><main><section class="card"><h2>Pàgina no trobada</h2><p class="hint">Torna a la <a href="/" style="color:#f5b942">configuració de càmera remota</a>.</p></section></main></body></html>"##;

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::Arc;
    use std::thread;

    fn config() -> Config {
        Config {
            base: Mutex::new("http://192.168.1.20:8787".into()),
            vdo: "https://vdo.ninja".into(),
            hub: Hub::default(),
        }
    }

    fn spawn_server(config: Config) -> (String, Arc<AtomicBool>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let stop = Arc::new(AtomicBool::new(false));
        let stop_thread = stop.clone();
        thread::spawn(move || {
            listener.set_nonblocking(true).unwrap();
            while !stop_thread.load(Ordering::Relaxed) {
                match listener.accept() {
                    Ok((mut stream, _)) => {
                        let _ = stream.set_nonblocking(false);
                        let _ = handle(&mut stream, &config);
                    }
                    Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                        thread::sleep(Duration::from_millis(10));
                    }
                    Err(_) => break,
                }
            }
        });
        (format!("http://127.0.0.1:{port}"), stop)
    }

    fn http_get(url: &str) -> String {
        ureq::get(url)
            .call()
            .unwrap()
            .body_mut()
            .read_to_string()
            .unwrap()
    }

    fn http_post(base: &str, path: &str) -> String {
        let host = base.trim_start_matches("http://");
        let mut stream = TcpStream::connect(host).unwrap();
        write!(
            stream,
            "POST {path} HTTP/1.1\r\nHost: {host}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
        )
        .unwrap();
        let mut response = String::new();
        stream.read_to_string(&mut response).unwrap();
        response
    }

    #[test]
    fn push_url_hides_obs_ninja_interface_and_encodes_values() {
        let url = push_url(
            "https://vdo.ninja",
            "litscastabc123",
            "p&ss word",
            "Anna Maria",
            "1080p",
            "4500",
        );
        assert!(url.starts_with("https://vdo.ninja/?push=litscastabc123&room=litscastabc123&password=p%26ss%20word&label=Anna%20Maria&quality=1080p&videobitrate=4500&consent&autostart&webcam"));
        assert!(url.contains("&cleanoutput&hideheader&noheader&transparent"));
    }

    #[test]
    fn view_url_is_clean_and_preview_is_muted() {
        let live = view_url("https://vdo.ninja", "room1", "secret", "720p", "2500", false);
        let preview = view_url("https://vdo.ninja", "room1", "secret", "720p", "2500", true);
        assert!(live.contains("view=room1&room=room1&password=secret"));
        assert!(live.contains("&solo&cleanoutput&hideheader&noheader&transparent"));
        assert!(!live.contains("noaudio"));
        assert!(preview.ends_with("&noaudio"));
    }

    #[test]
    fn pages_show_litscast_mask_without_visible_obs_ninja_brand() {
        let host = render_page(HOST_HTML, &config());
        let join = render_page(JOIN_HTML, &config());
        let view = render_page(VIEW_HTML, &config());
        assert!(host.contains("Litscast · Càmera remota"));
        assert!(host.contains("\"http://192.168.1.20:8787\""));
        assert!(host.contains("Aquesta adreça només funciona en aquest ordinador"));
        assert!(host.contains("directorFrame"));
        assert!(host.contains("?director=${enc(state.id)}&password=${enc(state.pw)}"));
        assert!(host.contains("sendDirector('hangup')"));
        assert!(host.contains("sendDirector('mic', false)"));
        assert!(host.contains("sendDirector('camera', false)"));
        assert!(join.contains("Comença a compartir"));
        assert!(join.contains("Micròfon: actiu"));
        assert!(join.contains("postMessage(command, frameOrigin)"));
        assert!(join.contains("&room=${encodeURIComponent(id)}"));
        assert!(join.contains("&consent&autostart&webcam&cleanoutput&hideheader&noheader&transparent"));
        assert!(view.contains("view=${encodeURIComponent(id)}"));
        for page in [host, join, view] {
            assert!(!page.contains("OBS.Ninja"));
            assert!(!page.contains("OBS Ninja"));
            assert!(!page.contains("VDO.Ninja"));
        }
    }

    #[test]
    fn server_answers_mask_routes_and_404() {
        let (base, stop) = spawn_server(config());
        for (path, needle) in [
            ("/", "Litscast · Càmera remota"),
            ("/join", "Comparteix la càmera"),
            ("/view", "Vista de càmera remota"),
            ("/health", "ok"),
        ] {
            let body = http_get(&format!("{base}{path}"));
            assert!(body.contains(needle), "{path}: {body}");
        }
        match ureq::get(&format!("{base}/missing")).call().unwrap_err() {
            ureq::Error::StatusCode(code) => assert_eq!(code, 404),
            other => panic!("expected 404, got {other:?}"),
        }
        stop.store(true, Ordering::Relaxed);
    }

    #[test]
    fn host_controls_reach_guest_and_status_is_reported() {
        let (base, stop) = spawn_server(config());
        let room = "litscastroom1";
        let pw = "secret123456";
        let guest = |since: u64, active: bool, mic: bool, cam: bool| {
            http_get(&format!(
                "{base}/api/room?room={room}&pw={pw}&since={since}&active={}&mic={}&cam={}",
                u8::from(active),
                u8::from(mic),
                u8::from(cam)
            ))
        };

        let body = guest(0, true, true, true);
        assert!(body.contains("\"commands\":[]"), "{body}");

        let status = http_get(&format!("{base}/api/status?room={room}&pw={pw}"));
        assert!(status.contains("\"connected\":true"), "{status}");

        let reply = http_post(&base, &format!("/api/command?room={room}&pw={pw}&action=mic_off"));
        assert!(reply.starts_with("HTTP/1.1 200 OK"), "{reply}");
        let reply = http_post(&base, &format!("/api/command?room={room}&pw={pw}&action=cam_off"));
        assert!(reply.starts_with("HTTP/1.1 200 OK"), "{reply}");

        let body = guest(0, true, false, false);
        assert!(body.contains("\"action\":\"mic_off\""), "{body}");
        assert!(body.contains("\"action\":\"cam_off\""), "{body}");
        let status = http_get(&format!("{base}/api/status?room={room}&pw={pw}"));
        assert!(status.contains("\"mic\":false"), "{status}");
        assert!(status.contains("\"cam\":false"), "{status}");

        let reply = http_post(&base, &format!("/api/command?room={room}&pw={pw}&action=kick"));
        assert!(reply.starts_with("HTTP/1.1 200 OK"), "{reply}");
        let status = http_get(&format!("{base}/api/status?room={room}&pw={pw}"));
        assert!(status.contains("\"kicked\":true"), "{status}");
        assert!(status.contains("\"connected\":false"), "{status}");
        let body = guest(2, true, false, false);
        assert!(body.contains("\"action\":\"kick\""), "{body}");

        let wrong = ureq::get(&format!("{base}/api/status?room={room}&pw=wrong"))
            .call()
            .unwrap_err();
        match wrong {
            ureq::Error::StatusCode(code) => assert_eq!(code, 403),
            other => panic!("expected 403, got {other:?}"),
        }
        let bad = http_post(&base, &format!("/api/command?room={room}&pw={pw}&action=nope"));
        assert!(bad.starts_with("HTTP/1.1 400 Bad Request"), "{bad}");
        stop.store(true, Ordering::Relaxed);
    }

    #[test]
    fn codes_come_from_the_alphabet_at_the_asked_length() {
        let code = new_code(12, "abc123");
        assert_eq!(code.chars().count(), 12);
        assert!(code.chars().all(|c| "abc123".contains(c)), "{code}");
        assert_eq!(new_code(0, "abc"), "");
        assert_eq!(new_code(4, ""), "");
        // Two passwords in a row are not the same code replayed.
        assert_ne!(new_code(16, "abcdefghijklmnopqrstuvwxyz0123456789"),
                   new_code(16, "abcdefghijklmnopqrstuvwxyz0123456789"));
    }

    #[test]
    fn rooms_are_capped_and_passwords_checked() {
        let mut rooms = HashMap::new();
        for index in 0..MAX_ROOMS {
            assert!(admit(&mut rooms, &format!("room{index}"), "pw").is_some());
        }
        assert!(admit(&mut rooms, "one-too-many", "pw").is_none());
        assert!(admit(&mut rooms, "room0", "pw").is_some());
        assert!(admit(&mut rooms, "room0", "wrong").is_none());
        assert!(same_password("secret", "secret"));
        assert!(!same_password("secret", "secre"));
        assert!(!same_password("secret", "secretx"));
        assert!(!same_password("", "x"));
    }
}
