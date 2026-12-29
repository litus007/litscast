//! Multi-studio: follow another Litscast (the master) through its
//! obs-websocket server and keep this computer's scenes, source visibility
//! and sound in step with it, over the local network.

use std::collections::HashMap;
use std::net::TcpStream;
use std::thread;
use std::time::Duration;

use anyhow::{Context, Result, bail};
use base64::Engine as _;
use clap::{Args, Subcommand};
use litscast_protocol::CanvasId;
use litscast_protocol::api::{ApplyParams, Live, Method};
use litscast_protocol::change::Change;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use tungstenite::connect;
use tungstenite::stream::MaybeTlsStream;
use tungstenite::{Message, WebSocket};

use crate::client::{AudioChange, Client, set_audio};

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
        /// enable --bind 0.0.0.0`).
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
        } => follow(&master, &password, json),
    }
}

fn ws_url(master: &str) -> String {
    let master = master.trim();
    if master.starts_with("ws://") || master.starts_with("wss://") {
        master.to_string()
    } else if master.contains(':') {
        format!("ws://{master}")
    } else {
        format!("ws://{master}:4455")
    }
}

fn follow(master: &str, password: &str, json: bool) -> Result<std::process::ExitCode> {
    let url = ws_url(master);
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

/// The next JSON message from the master, answering pings. `None` for
/// messages that are not text or JSON.
fn read_json(ws: &mut Ws) -> Result<Option<Value>> {
    loop {
        match ws.read()? {
            Message::Text(text) => return Ok(serde_json::from_str(text.as_str()).ok()),
            Message::Ping(payload) => ws.send(Message::Pong(payload))?,
            Message::Close(frame) => bail!("master closed the connection: {frame:?}"),
            _ => {}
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
}

impl Master {
    fn open(url: &str, password: &str) -> Result<Self> {
        let (mut ws, _) = connect(url).with_context(|| format!("connect to {url}"))?;
        loop {
            let Some(message) = read_json(&mut ws)? else {
                continue;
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
                        let challenge = auth
                            .get("challenge")
                            .and_then(Value::as_str)
                            .unwrap_or("");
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
                    });
                }
                3 => {}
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
            let Some(value) = read_json(&mut self.ws)? else {
                continue;
            };
            if op(&value) == 7 {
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
            } else if op(&value) == 9 {
                bail!("master closed the connection");
            }
        }
    }

    fn sync_all(&mut self, local: &mut Client) -> Result<()> {
        let scenes = self.request("GetSceneList", json!({}))?.unwrap_or_default();
        if let Some(current) = scenes.get("currentProgramSceneName").and_then(Value::as_str) {
            apply_scene(local, current);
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
            if let Some(muted) = self
                .request("GetInputMute", json!({"inputName": name}))?
                .and_then(|value| value.get("inputMuted").and_then(Value::as_bool))
            {
                apply_audio(local, name, AudioChange { muted: Some(muted), ..Default::default() });
            }
            if let Some(db) = self
                .request("GetInputVolume", json!({"inputName": name}))?
                .and_then(|value| value.get("inputVolumeDb").and_then(Value::as_f64))
            {
                apply_audio(local, name, AudioChange { gain_db: Some(db), ..Default::default() });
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

    fn apply_items(&self, local: &mut Client, scene: &str, data: &Value) {
        let Some(list) = data.get("sceneItems").and_then(Value::as_array) else {
            return;
        };
        for item in list {
            if let (Some(name), Some(enabled)) = (
                item.get("sourceName").and_then(Value::as_str),
                item.get("sceneItemEnabled").and_then(Value::as_bool),
            ) {
                apply_visibility(local, scene, name, enabled);
            }
        }
    }

    fn source_of_item(&mut self, scene: &str, item_id: i64) -> Option<String> {
        if let Some(name) = self.items.get(scene).and_then(|map| map.get(&item_id)).cloned() {
            return Some(name);
        }
        let items = self.request("GetSceneItemList", json!({"sceneName": scene})).ok()??;
        self.remember_items(scene, &items);
        self.items.get(scene)?.get(&item_id).cloned()
    }

    fn listen(&mut self, local: &mut Client, json: bool) -> Result<()> {
        loop {
            let Some(value) = read_json(&mut self.ws)? else {
                continue;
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
                    apply_scene(local, name);
                }
            }
            "InputMuteStateChanged" => {
                if let (Some(name), Some(muted)) = (
                    data.get("inputName").and_then(Value::as_str),
                    data.get("inputMuted").and_then(Value::as_bool),
                ) {
                    apply_audio(local, name, AudioChange { muted: Some(muted), ..Default::default() });
                }
            }
            "InputVolumeChanged" => {
                if let (Some(name), Some(db)) = (
                    data.get("inputName").and_then(Value::as_str),
                    data.get("inputVolumeDb").and_then(Value::as_f64),
                ) {
                    apply_audio(local, name, AudioChange { gain_db: Some(db), ..Default::default() });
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
                if let Some(source) = self.source_of_item(scene, item_id) {
                    apply_visibility(local, scene, &source, enabled);
                }
            }
            _ => {}
        }
    }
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

fn live_setup(local: &mut Client) -> Option<(u64, litscast_protocol::Setup)> {
    let live: Live = local.call(Method::Get(None)).ok()?;
    Some((live.revision, live.setup?))
}

fn display_name(id: &str, name: &Option<String>) -> String {
    name.clone().unwrap_or_else(|| id.to_string())
}

fn matches(id: &str, name: &Option<String>, wanted: &str) -> bool {
    id == wanted || display_name(id, name) == wanted
}

fn apply_scene(local: &mut Client, name: &str) {
    let Some((_, setup)) = live_setup(local) else {
        return;
    };
    let Some(scene) = setup.scenes.iter().find(|s| matches(&s.id, &s.name, name)) else {
        return;
    };
    let _ = local.call::<Value>(Method::SwitchScene {
        scene: scene.id.clone(),
        transition: None,
        canvas: CanvasId::Main,
    });
}

fn apply_audio(local: &mut Client, name: &str, change: AudioChange) {
    let Some((_, setup)) = live_setup(local) else {
        return;
    };
    let Some(source) = setup
        .sources
        .iter()
        .find(|s| s.kind.has_audio() && matches(&s.id, &s.name, name))
    else {
        return;
    };
    let _ = set_audio(local, &source.id, &change);
}

fn apply_visibility(local: &mut Client, scene: &str, source: &str, visible: bool) {
    let Some((revision, setup)) = live_setup(local) else {
        return;
    };
    let Some(scene) = setup.scenes.iter().find(|s| matches(&s.id, &s.name, scene)) else {
        return;
    };
    let Some(source) = setup.sources.iter().find(|s| matches(&s.id, &s.name, source)) else {
        return;
    };
    let patch = json!({
        "scenes": [{
            "id": scene.id,
            "items": [{ "source": source.id, "visible": visible }]
        }]
    });
    let _ = local.call::<Value>(Method::Apply(Box::new(ApplyParams {
        message: None,
        by: Some("studio sync".into()),
        revision,
        change: Change::Patch(patch),
        live: false,
    })));
}
