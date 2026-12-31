//! Multi-studio: follow another Litscast (the master) through its
//! obs-websocket server and keep this computer's scenes, source visibility
//! and sound in step with it, over the local network.

use std::collections::{HashMap, HashSet, VecDeque};
use std::net::{TcpStream, ToSocketAddrs};
use std::thread;
use std::time::Duration;

use anyhow::{Context, Result, bail};
use base64::Engine as _;
use clap::{Args, Subcommand};
use litscast_protocol::CanvasId;
use litscast_protocol::api::{Applied, ApplyParams, Live, Method};
use litscast_protocol::change::Change;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use tungstenite::protocol::WebSocketConfig;
use tungstenite::stream::MaybeTlsStream;
use tungstenite::{Message, WebSocket};

use crate::client::{AudioChange, Client};

/// A master that says nothing for this long is pinged; one that does not
/// answer the ping either is treated as lost and reconnected (with a full
/// resync), instead of blocking the follower forever.
const READ_TIMEOUT: Duration = Duration::from_secs(30);
const CONNECT_TIMEOUT: Duration = Duration::from_secs(5);
/// Scene and input lists are the largest replies; this is generous for
/// them and stops a broken or hostile endpoint exhausting memory.
const MAX_MESSAGE: usize = 4 << 20;
/// Events that arrive while a request is outstanding are queued, not
/// dropped; past this many the follower reconnects and resyncs rather
/// than silently losing changes.
const MAX_PENDING: usize = 256;

#[derive(Args)]
pub struct StudioArgs {
    #[command(subcommand)]
    command: StudioCommand,
}

#[derive(Subcommand)]
enum StudioCommand {
    /// Follow a master Litscast on the local network: switch scenes, show
    /// or hide sources, and mute or change volume as the master does. Both
    /// computers need the same scenes and sources (same names).
    Follow {
        /// The master's obs-websocket address: `192.168.0.16:4455` or
        /// `ws://192.168.0.16:4455`.
        #[arg(long)]
        master: String,
        /// The master's obs-websocket password (from `litscast websocket
        /// enable --bind 0.0.0.0`). Give `-` to read it from stdin, out of
        /// the process list and shell history.
        #[arg(long)]
        password: String,
        #[arg(long)]
        json: bool,
    },
}

pub fn run(args: StudioArgs) -> Result<std::process::ExitCode> {
    match args.command {
        StudioCommand::Follow {
            master,
            password,
            json,
        } => {
            let password =
                crate::publish::secret_arg(Some(password), "password")?.unwrap_or_default();
            follow(&master, &password, json)
        }
    }
}

/// Normalise a master address to a WebSocket URL, defaulting the port to
/// obs-websocket's 4455 (not the WebSocket default of 80). Bare IPv6
/// addresses are bracketed; userinfo is refused so a password cannot ride
/// in the address and end up in logs.
fn ws_url(master: &str) -> Result<String> {
    let master = master.trim();
    if master.is_empty() || master.chars().any(|c| c.is_whitespace() || c.is_control()) {
        bail!("give the master's address, like 192.168.0.16:4455");
    }
    let (scheme, rest) = match master.split_once("://") {
        Some((scheme, rest)) if scheme.eq_ignore_ascii_case("ws") => ("ws", rest),
        Some((scheme, rest)) if scheme.eq_ignore_ascii_case("wss") => ("wss", rest),
        Some(_) => bail!("the master's address must start with ws:// or wss://"),
        None => ("ws", master),
    };
    let (authority, path) = match rest.find('/') {
        Some(at) => (&rest[..at], &rest[at..]),
        None => (rest, ""),
    };
    if authority.contains('@') {
        bail!("the master's address must not contain a user name or password; use --password");
    }
    if authority.is_empty() {
        bail!("the master's address has no host");
    }
    let authority = if let Some(bracketed) = authority.strip_prefix('[') {
        // [::1] or [::1]:4455.
        let (host, after) = bracketed
            .split_once(']')
            .context("the master's IPv6 address has an unclosed '['")?;
        match after {
            "" => format!("[{host}]:4455"),
            _ if after.starts_with(':') => authority.to_string(),
            _ => bail!("unexpected characters after the master's host"),
        }
    } else if authority.matches(':').count() > 1 {
        // A bare IPv6 address without a port.
        format!("[{authority}]:4455")
    } else if authority.contains(':') {
        authority.to_string()
    } else {
        format!("{authority}:4455")
    };
    Ok(format!("{scheme}://{authority}{path}"))
}

fn follow(master: &str, password: &str, json: bool) -> Result<std::process::ExitCode> {
    let url = ws_url(master)?;
    let mut client = Client::connect_or_launch().context("connect to the local Litscast")?;
    let mut wait = 2u64;
    loop {
        match Master::open(&url, password) {
            Ok(mut remote) => {
                wait = 2;
                if !json {
                    eprintln!("connected to master {url}");
                }
                if let Err(error) = remote.sync_all(&mut client)
                    && !json
                {
                    eprintln!("initial sync failed: {error:#}");
                }
                if let Err(error) = remote.listen(&mut client, json)
                    && !json
                {
                    eprintln!("lost master {url}: {error:#}; retrying in {wait} s");
                }
            }
            Err(error) => {
                if !json {
                    eprintln!("cannot reach master {url}: {error:#}; retrying in {wait} s");
                }
            }
        }
        thread::sleep(Duration::from_secs(wait));
        wait = (wait * 2).min(15);
    }
}

type Ws = WebSocket<MaybeTlsStream<TcpStream>>;

enum Read {
    Message(Option<Value>),
    /// Nothing arrived within [`READ_TIMEOUT`].
    Timeout,
}

/// The next JSON message from the master, answering pings. `Message(None)`
/// for messages that are not text or JSON.
fn read_json(ws: &mut Ws) -> Result<Read> {
    loop {
        match ws.read() {
            Ok(Message::Text(text)) => {
                return Ok(Read::Message(serde_json::from_str(text.as_str()).ok()));
            }
            Ok(Message::Ping(payload)) => ws.send(Message::Pong(payload))?,
            Ok(Message::Close(frame)) => bail!("master closed the connection: {frame:?}"),
            Ok(_) => {}
            Err(tungstenite::Error::Io(error))
                if matches!(
                    error.kind(),
                    std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut
                ) =>
            {
                return Ok(Read::Timeout);
            }
            Err(error) => return Err(error.into()),
        }
    }
}

fn op(message: &Value) -> u64 {
    message.get("op").and_then(Value::as_u64).unwrap_or(99)
}

struct Master {
    ws: Ws,
    next_id: u64,
    /// Master scene name to (scene item id to source name).
    items: HashMap<String, HashMap<i64, String>>,
    /// Events that arrived while a request (or the handshake) was
    /// outstanding, in order. Dropping them lost scene changes made
    /// during the initial sync.
    pending: VecDeque<Value>,
    /// The local setup as last read or applied, so a volume drag does not
    /// re-read the whole setup for every step. Invalidated on any failed
    /// apply, which then retries once against a fresh read.
    local: Option<(u64, litscast_protocol::Setup)>,
    /// Names already warned about, so a missing source is said once.
    warned: HashSet<String>,
}

impl Master {
    fn open(url: &str, password: &str) -> Result<Self> {
        let config = WebSocketConfig::default()
            .max_message_size(Some(MAX_MESSAGE))
            .max_frame_size(Some(MAX_MESSAGE));
        let (mut ws, _) = if let Some(rest) = url.strip_prefix("ws://") {
            // Connect ourselves so a silent address fails in seconds
            // instead of hanging the follower on the OS timeout.
            let authority = rest.split('/').next().unwrap_or(rest);
            let mut last: Option<std::io::Error> = None;
            let mut stream = None;
            for addr in authority
                .to_socket_addrs()
                .with_context(|| format!("look up {authority}"))?
            {
                match TcpStream::connect_timeout(&addr, CONNECT_TIMEOUT) {
                    Ok(tcp) => {
                        stream = Some(tcp);
                        break;
                    }
                    Err(error) => last = Some(error),
                }
            }
            let tcp = stream.ok_or_else(|| {
                anyhow::anyhow!(
                    "connect to {url}: {}",
                    last.map_or_else(|| "no address".into(), |e| e.to_string())
                )
            })?;
            tungstenite::client::client_with_config(url, MaybeTlsStream::Plain(tcp), Some(config))
                .map_err(|error| anyhow::anyhow!("connect to {url}: {error}"))?
        } else {
            tungstenite::client::connect_with_config(url, Some(config), 0)
                .with_context(|| format!("connect to {url}"))?
        };
        set_timeouts(&mut ws)?;
        let mut pending = VecDeque::new();
        loop {
            let message = match read_json(&mut ws)? {
                Read::Message(Some(message)) => message,
                Read::Message(None) => continue,
                Read::Timeout => bail!("the master did not answer the handshake"),
            };
            match op(&message) {
                0 => {
                    let mut d = json!({
                        "rpcVersion": 1,
                        "eventSubscriptions": 140u64,
                    });
                    if let Some(auth) = message.pointer("/d/authentication")
                        && !password.is_empty()
                    {
                        let salt = auth.get("salt").and_then(Value::as_str).unwrap_or("");
                        let challenge = auth.get("challenge").and_then(Value::as_str).unwrap_or("");
                        let b64 = base64::engine::general_purpose::STANDARD;
                        let secret =
                            b64.encode(Sha256::digest(format!("{password}{salt}").as_bytes()));
                        let token =
                            b64.encode(Sha256::digest(format!("{secret}{challenge}").as_bytes()));
                        d["authentication"] = json!(token);
                    }
                    let identify = json!({ "op": 1, "d": d });
                    ws.send(Message::Text(identify.to_string().into()))?;
                }
                2 => {
                    return Ok(Self {
                        ws,
                        next_id: 1,
                        items: HashMap::new(),
                        pending,
                        local: None,
                        warned: HashSet::new(),
                    });
                }
                5 => {
                    if pending.len() >= MAX_PENDING {
                        bail!("the master sent too many events during the handshake");
                    }
                    pending.push_back(message);
                }
                _ => {}
            }
        }
    }

    fn request(&mut self, request_type: &str, data: Value) -> Result<Option<Value>> {
        let id = format!("sync-{}", self.next_id);
        self.next_id += 1;
        let message = json!({
            "op": 6,
            "d": { "requestType": request_type, "requestId": id, "requestData": data }
        });
        self.ws.send(Message::Text(message.to_string().into()))?;
        loop {
            let value = match read_json(&mut self.ws)? {
                Read::Message(Some(value)) => value,
                Read::Message(None) => continue,
                Read::Timeout => bail!("the master did not answer {request_type}"),
            };
            match op(&value) {
                7 => {
                    let d = value.get("d").cloned().unwrap_or(Value::Null);
                    if d.get("requestId").and_then(Value::as_str) == Some(id.as_str()) {
                        let ok = d
                            .pointer("/requestStatus/result")
                            .and_then(Value::as_bool)
                            .unwrap_or(false);
                        return Ok(if ok {
                            d.get("responseData").cloned()
                        } else {
                            None
                        });
                    }
                }
                5 => {
                    if self.pending.len() >= MAX_PENDING {
                        bail!("too many master events queued; reconnecting to resync");
                    }
                    self.pending.push_back(value);
                }
                9 => bail!("master closed the connection"),
                _ => {}
            }
        }
    }

    fn sync_all(&mut self, local: &mut Client) -> Result<()> {
        let scenes = self.request("GetSceneList", json!({}))?.unwrap_or_default();
        if let Some(current) = scenes
            .get("currentProgramSceneName")
            .and_then(Value::as_str)
        {
            let current = current.to_string();
            let result = self.apply_scene(local, &current);
            self.report("scene", &current, result);
        }
        for name in scene_names(&scenes) {
            if let Some(items) = self.request("GetSceneItemList", json!({"sceneName": name}))? {
                self.remember_items(&name, &items);
                self.apply_items(local, &name, &items);
            }
        }
        let Some(inputs) = self
            .request("GetInputList", json!({}))?
            .and_then(|value| value.get("inputs").cloned())
            .and_then(|value| value.as_array().cloned())
        else {
            return Ok(());
        };
        for input in inputs {
            let Some(name) = input.get("inputName").and_then(Value::as_str) else {
                continue;
            };
            let name = name.to_string();
            if let Some(muted) = self
                .request("GetInputMute", json!({"inputName": name}))?
                .and_then(|value| value.get("inputMuted").and_then(Value::as_bool))
            {
                let result = self.apply_audio(
                    local,
                    &name,
                    AudioChange {
                        muted: Some(muted),
                        ..Default::default()
                    },
                );
                self.report("source", &name, result);
            }
            if let Some(db) = self
                .request("GetInputVolume", json!({"inputName": name}))?
                .and_then(|value| value.get("inputVolumeDb").and_then(Value::as_f64))
            {
                let result = self.apply_audio(
                    local,
                    &name,
                    AudioChange {
                        gain_db: Some(db),
                        ..Default::default()
                    },
                );
                self.report("source", &name, result);
            }
        }
        Ok(())
    }

    fn remember_items(&mut self, scene: &str, data: &Value) {
        let map = self.items.entry(scene.to_string()).or_default();
        let Some(list) = data.get("sceneItems").and_then(Value::as_array) else {
            return;
        };
        for item in list {
            if let (Some(id), Some(name)) = (
                item.get("sceneItemId").and_then(Value::as_i64),
                item.get("sourceName").and_then(Value::as_str),
            ) {
                map.insert(id, name.to_string());
            }
        }
    }

    fn apply_items(&mut self, local: &mut Client, scene: &str, data: &Value) {
        let Some(list) = data.get("sceneItems").and_then(Value::as_array) else {
            return;
        };
        let items: Vec<(String, bool)> = list
            .iter()
            .filter_map(|item| {
                Some((
                    item.get("sourceName").and_then(Value::as_str)?.to_string(),
                    item.get("sceneItemEnabled").and_then(Value::as_bool)?,
                ))
            })
            .collect();
        for (name, enabled) in items {
            let result = self.apply_visibility(local, scene, &name, enabled);
            self.report("source", &name, result);
        }
    }

    fn source_of_item(&mut self, scene: &str, item_id: i64) -> Option<String> {
        if let Some(name) = self
            .items
            .get(scene)
            .and_then(|map| map.get(&item_id))
            .cloned()
        {
            return Some(name);
        }
        let items = self
            .request("GetSceneItemList", json!({"sceneName": scene}))
            .ok()??;
        self.remember_items(scene, &items);
        self.items.get(scene)?.get(&item_id).cloned()
    }

    fn listen(&mut self, local: &mut Client, json: bool) -> Result<()> {
        let mut pinged = false;
        loop {
            let value = if let Some(value) = self.pending.pop_front() {
                value
            } else {
                match read_json(&mut self.ws)? {
                    Read::Message(Some(value)) => {
                        pinged = false;
                        value
                    }
                    Read::Message(None) => continue,
                    Read::Timeout => {
                        if pinged {
                            bail!("the master stopped answering");
                        }
                        pinged = true;
                        self.ws.send(Message::Ping(Vec::new().into()))?;
                        continue;
                    }
                }
            };
            if op(&value) == 9 {
                bail!("master closed the connection");
            }
            if op(&value) != 5 {
                continue;
            }
            let d = value.get("d").cloned().unwrap_or(Value::Null);
            let kind = d.get("eventType").and_then(Value::as_str).unwrap_or("");
            let data = d.get("eventData").cloned().unwrap_or(Value::Null);
            if json {
                println!("{}", json!({"event": kind, "data": data}));
            }
            self.handle_event(local, kind, &data);
        }
    }

    fn handle_event(&mut self, local: &mut Client, kind: &str, data: &Value) {
        match kind {
            "CurrentProgramSceneChanged" => {
                if let Some(name) = data.get("sceneName").and_then(Value::as_str) {
                    let name = name.to_string();
                    let result = self.apply_scene(local, &name);
                    self.report("scene", &name, result);
                }
            }
            "InputMuteStateChanged" => {
                if let (Some(name), Some(muted)) = (
                    data.get("inputName").and_then(Value::as_str),
                    data.get("inputMuted").and_then(Value::as_bool),
                ) {
                    let name = name.to_string();
                    let result = self.apply_audio(
                        local,
                        &name,
                        AudioChange {
                            muted: Some(muted),
                            ..Default::default()
                        },
                    );
                    self.report("source", &name, result);
                }
            }
            "InputVolumeChanged" => {
                if let (Some(name), Some(db)) = (
                    data.get("inputName").and_then(Value::as_str),
                    data.get("inputVolumeDb").and_then(Value::as_f64),
                ) {
                    let name = name.to_string();
                    let result = self.apply_audio(
                        local,
                        &name,
                        AudioChange {
                            gain_db: Some(db),
                            ..Default::default()
                        },
                    );
                    self.report("source", &name, result);
                }
            }
            "SceneItemEnableStateChanged" => {
                let Some(scene) = data.get("sceneName").and_then(Value::as_str) else {
                    return;
                };
                let Some(item_id) = data.get("sceneItemId").and_then(Value::as_i64) else {
                    return;
                };
                let Some(enabled) = data.get("sceneItemEnabled").and_then(Value::as_bool) else {
                    return;
                };
                let scene = scene.to_string();
                if let Some(source) = self.source_of_item(&scene, item_id) {
                    let result = self.apply_visibility(local, &scene, &source, enabled);
                    self.report("source", &source, result);
                }
            }
            _ => {}
        }
    }

    /// Say once why a master name could not be followed, instead of
    /// silently drifting out of step.
    fn report(&mut self, kind: &str, name: &str, result: Result<(), String>) {
        match result {
            Ok(()) => {
                self.warned.remove(&format!("{kind}:{name}"));
            }
            Err(why) if self.warned.insert(format!("{kind}:{name}")) => {
                eprintln!("not following {kind} {name:?}: {why}");
            }
            Err(_) => {}
        }
    }

    fn setup(&mut self, local: &mut Client) -> Result<&(u64, litscast_protocol::Setup), String> {
        if self.local.is_none() {
            let live: Live = local
                .call(Method::Get(None))
                .map_err(|error| error.to_string())?;
            let setup = live
                .setup
                .ok_or_else(|| "there is no live setup on this computer".to_string())?;
            self.local = Some((live.revision, setup));
        }
        Ok(self.local.as_ref().expect("just filled"))
    }

    /// Apply a patch at the cached revision; on failure, re-read once
    /// (someone may have edited this computer meanwhile) and retry.
    fn apply_patch(&mut self, local: &mut Client, patch: Value) -> Result<(), String> {
        for attempt in 0..2 {
            let revision = self.setup(local)?.0;
            match local.call::<Applied>(Method::Apply(Box::new(ApplyParams {
                message: None,
                by: Some("studio sync".into()),
                revision,
                change: Change::Patch(patch.clone()),
                live: false,
            }))) {
                Ok(applied) => {
                    if let Some((cached, _)) = &mut self.local {
                        *cached = applied.revision;
                    }
                    return Ok(());
                }
                Err(error) => {
                    self.local = None;
                    if attempt == 1 {
                        return Err(error.to_string());
                    }
                }
            }
        }
        unreachable!("the loop returns on its second attempt")
    }

    fn apply_scene(&mut self, local: &mut Client, name: &str) -> Result<(), String> {
        let scene = {
            let (_, setup) = self.setup(local)?;
            setup
                .scenes
                .iter()
                .find(|s| matches(&s.id, &s.name, name))
                .map(|s| s.id.clone())
        };
        let Some(scene) = scene else {
            self.local = None;
            return Err("no scene with that name on this computer".into());
        };
        local
            .call::<Value>(Method::SwitchScene {
                scene,
                transition: None,
                canvas: CanvasId::Main,
            })
            .map(|_| ())
            .map_err(|error| {
                self.local = None;
                error.to_string()
            })
    }

    fn apply_audio(
        &mut self,
        local: &mut Client,
        name: &str,
        change: AudioChange,
    ) -> Result<(), String> {
        let source = {
            let (_, setup) = self.setup(local)?;
            setup
                .sources
                .iter()
                .find(|s| s.kind.has_audio() && matches(&s.id, &s.name, name))
                .map(|s| s.id.clone())
        };
        let Some(source) = source else {
            self.local = None;
            return Err("no audio source with that name on this computer".into());
        };
        let settings = change.to_settings().map_err(|error| error.to_string())?;
        self.apply_patch(
            local,
            json!({ "sources": [{ "id": source, "audio": settings }] }),
        )
    }

    fn apply_visibility(
        &mut self,
        local: &mut Client,
        scene: &str,
        source: &str,
        visible: bool,
    ) -> Result<(), String> {
        let ids = {
            let (_, setup) = self.setup(local)?;
            let scene_id = setup
                .scenes
                .iter()
                .find(|s| matches(&s.id, &s.name, scene))
                .map(|s| s.id.clone());
            let source_id = setup
                .sources
                .iter()
                .find(|s| matches(&s.id, &s.name, source))
                .map(|s| s.id.clone());
            scene_id.zip(source_id)
        };
        let Some((scene_id, source_id)) = ids else {
            self.local = None;
            return Err("no such scene or source on this computer".into());
        };
        self.apply_patch(
            local,
            json!({
                "scenes": [{
                    "id": scene_id,
                    "items": [{ "source": source_id, "visible": visible }]
                }]
            }),
        )
    }
}

fn set_timeouts(ws: &mut Ws) -> Result<()> {
    let tcp = match ws.get_mut() {
        MaybeTlsStream::Plain(tcp) => tcp,
        // The cli crate enables tungstenite's native-tls feature.
        MaybeTlsStream::NativeTls(tls) => tls.get_mut(),
        _ => bail!("unsupported transport to the master"),
    };
    tcp.set_read_timeout(Some(READ_TIMEOUT))?;
    tcp.set_write_timeout(Some(READ_TIMEOUT))?;
    tcp.set_nodelay(true)?;
    Ok(())
}

fn scene_names(scenes: &Value) -> Vec<String> {
    scenes
        .get("scenes")
        .and_then(Value::as_array)
        .map(|list| {
            list.iter()
                .filter_map(|scene| scene.get("sceneName").and_then(Value::as_str))
                .map(str::to_string)
                .collect()
        })
        .unwrap_or_default()
}

fn display_name(id: &str, name: &Option<String>) -> String {
    name.clone().unwrap_or_else(|| id.to_string())
}

fn matches(id: &str, name: &Option<String>, wanted: &str) -> bool {
    id == wanted || display_name(id, name) == wanted
}

#[cfg(test)]
mod tests {
    use super::ws_url;

    #[test]
    fn master_addresses_get_the_obs_websocket_port() {
        assert_eq!(ws_url("192.168.0.16").unwrap(), "ws://192.168.0.16:4455");
        assert_eq!(
            ws_url("192.168.0.16:4455").unwrap(),
            "ws://192.168.0.16:4455"
        );
        assert_eq!(
            ws_url("ws://studio.local").unwrap(),
            "ws://studio.local:4455"
        );
        assert_eq!(
            ws_url("wss://studio.local:8443/obs").unwrap(),
            "wss://studio.local:8443/obs"
        );
        assert_eq!(ws_url("::1").unwrap(), "ws://[::1]:4455");
        assert_eq!(ws_url("[::1]").unwrap(), "ws://[::1]:4455");
        assert_eq!(ws_url("[::1]:4455").unwrap(), "ws://[::1]:4455");
    }

    #[test]
    fn master_addresses_refuse_credentials_and_junk() {
        assert!(ws_url("ws://user:pass@192.168.0.16:4455").is_err());
        assert!(ws_url("http://192.168.0.16:4455").is_err());
        assert!(ws_url("").is_err());
        assert!(ws_url("two words").is_err());
    }
}
