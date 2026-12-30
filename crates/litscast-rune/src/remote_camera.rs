//! Control de càmeres externes: una màscara simple de VDO.Ninja dins de
//! l'aplicació. La sala es crea sola i els enllaços van directament a
//! vdo.ninja, sense servidor local ni túnel. La sala de control és la mateixa
//! de VDO.Ninja, amb totes les seves opcions.

use litscast_protocol::SourceKind;
use rune::{El, ScrollSpec, col, row};
use serde_json::json;

use crate::{App, desktop, kit, model, sources};

const SOURCE_NAME: &str = "Càmera remota";
const PREFS: &str = "litscast-ui-remote-camera.json";
const VDO: &str = "https://vdo.ninja/";
const QUALITIES: [(&str, &str); 3] = [
    ("360p", "1200"),
    ("720p", "2500"),
    ("1080p", "4500"),
];

#[derive(Default)]
pub struct State {
    room: String,
    pw: String,
    guest: String,
    quality: String,
    source_id: Option<String>,
    control: Option<std::process::Child>,
    note: String,
}

impl Drop for State {
    fn drop(&mut self) {
        if let Some(child) = self.control.as_mut() {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

pub fn open(s: &mut App) {
    if s.remote_camera.room.is_empty() || s.remote_camera.pw.is_empty() {
        if !s.headless {
            let path = desktop::prefs_path().with_file_name(PREFS);
            if let Ok(saved) = desktop::read_prefs(&path) {
                if let Some(room) = saved["room"].as_str().filter(|v| !v.is_empty()) {
                    s.remote_camera.room = room.to_string();
                }
                if let Some(pw) = saved["pw"].as_str().filter(|v| !v.is_empty()) {
                    s.remote_camera.pw = pw.to_string();
                }
                if let Some(guest) = saved["guest"].as_str().filter(|v| !v.is_empty()) {
                    s.remote_camera.guest = guest.to_string();
                }
                if let Some(quality) = saved["quality"]
                    .as_str()
                    .filter(|q| QUALITIES.iter().any(|(name, _)| name == q))
                {
                    s.remote_camera.quality = quality.to_string();
                }
            }
        }
    }
    if s.remote_camera.quality.is_empty() {
        s.remote_camera.quality = "1080p".into();
    }
    if s.remote_camera.guest.is_empty() {
        s.remote_camera.guest = "Convidat".into();
    }
    if s.remote_camera.room.is_empty() || s.remote_camera.pw.is_empty() {
        new_room(s);
    }
    save(s);
    s.open_dialog("remote-camera", "");
    ensure_source(s);
}

fn save(s: &App) {
    if s.headless {
        return;
    }
    let path = desktop::prefs_path().with_file_name(PREFS);
    let state = &s.remote_camera;
    let _ = desktop::write_prefs(
        &path,
        json!({
            "room": state.room,
            "pw": state.pw,
            "guest": state.guest,
            "quality": state.quality,
        }),
    );
}

fn new_room(s: &mut App) {
    s.remote_camera.room = format!(
        "litscast{}",
        new_code(10, "abcdefghijklmnopqrstuvwxyz0123456789")
    );
    s.remote_camera.pw = new_code(
        12,
        "ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz23456789",
    );
    s.remote_camera.note.clear();
}

fn new_code(length: usize, alphabet: &str) -> String {
    use std::hash::{BuildHasher, Hasher};
    use std::sync::atomic::{AtomicU64, Ordering};
    static COUNTER: AtomicU64 = AtomicU64::new(0x9e3779b97f4a7c15);
    let alphabet: Vec<char> = alphabet.chars().collect();
    if alphabet.is_empty() {
        return String::new();
    }
    let mut out = String::with_capacity(length);
    let mut value = 0u64;
    for _ in 0..length {
        if value == 0 {
            let mut hasher = std::collections::hash_map::RandomState::new().build_hasher();
            hasher.write_u64(COUNTER.fetch_add(0x9e3779b97f4a7c15, Ordering::Relaxed));
            if let Ok(now) = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH) {
                hasher.write_u128(now.as_nanos());
            }
            hasher.write_u32(std::process::id());
            value = hasher.finish() | 1;
        }
        let index = (value as usize) % alphabet.len();
        out.push(alphabet[index]);
        value /= alphabet.len() as u64;
    }
    out
}

fn bitrate(quality: &str) -> &'static str {
    QUALITIES
        .iter()
        .find(|(name, _)| *name == quality)
        .map_or("4500", |(_, rate)| *rate)
}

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

/// Enllaç directe de VDO.Ninja per a l'invitat. Obre la mateixa pàgina que
/// la web de VDO.Ninja, amb la sala i la contrasenya ja posades.
fn guest_url(s: &App) -> String {
    let state = &s.remote_camera;
    let name = if state.guest.trim().is_empty() {
        "Convidat"
    } else {
        state.guest.trim()
    };
    format!(
        "{VDO}?room={}&password={}&label={}&quality={}",
        enc(&state.room),
        enc(&state.pw),
        enc(name),
        enc(&state.quality)
    )
}

/// Sala de control oficial de VDO.Ninja, amb totes les seves opcions.
fn control_url(s: &App) -> String {
    let state = &s.remote_camera;
    format!(
        "{VDO}?director={}&password={}&scenerestore",
        enc(&state.room),
        enc(&state.pw)
    )
}

/// Escena de grup de VDO.Ninja per a la font Navegador automàtica.
fn scene_url(s: &App) -> String {
    let state = &s.remote_camera;
    format!(
        "{VDO}?scene=0&room={}&password={}&quality={}&videobitrate={}&cleanoutput&noheader&hideheader&transparent",
        enc(&state.room),
        enc(&state.pw),
        enc(&state.quality),
        bitrate(&state.quality)
    )
}

/// Obre la sala de control dins d'una finestra pròpia de Litscast amb
/// WebView2 (l'ajudant `litscast-browser --control-room`). Si no hi és,
/// cau al navegador del sistema.
fn open_control_room(s: &mut App) {
    let url = control_url(s);
    if let Some(child) = s.remote_camera.control.as_mut() {
        if child.try_wait().ok().flatten().is_none() {
            return;
        }
        s.remote_camera.control = None;
    }
    #[cfg(target_os = "windows")]
    {
        if let Ok(exe) = std::env::current_exe() {
            let helper = exe.with_file_name("litscast-browser.exe");
            if helper.is_file() {
                match std::process::Command::new(helper)
                    .args(["--control-room", &url])
                    .stdin(std::process::Stdio::null())
                    .stdout(std::process::Stdio::null())
                    .stderr(std::process::Stdio::null())
                    .spawn()
                {
                    Ok(child) => {
                        s.remote_camera.control = Some(child);
                        return;
                    }
                    Err(error) => {
                        s.error(format!("No s’ha pogut obrir la sala de control: {error}"));
                        return;
                    }
                }
            }
        }
    }
    open_external(&url);
}

pub(crate) fn open_external(url: &str) {
    if url.is_empty() {
        return;
    }
    #[cfg(target_os = "windows")]
    {
        let _ = std::process::Command::new("rundll32")
            .args(["url.dll,FileProtocolHandler", url])
            .spawn();
    }
    #[cfg(target_os = "macos")]
    {
        let _ = std::process::Command::new("open").arg(url).spawn();
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        let _ = std::process::Command::new("xdg-open").arg(url).spawn();
    }
}

fn current_source(s: &App) -> Option<&str> {
    let setup = s.session.setup.as_deref()?;
    if let Some(id) = s.remote_camera.source_id.as_deref()
        && setup.sources.iter().any(|src| src.id == id)
    {
        return Some(id);
    }
    setup
        .sources
        .iter()
        .find(|src| {
            matches!(src.kind, SourceKind::Browser(_)) && model::source_name(src) == SOURCE_NAME
        })
        .map(|src| src.id.as_str())
}

fn ensure_source(s: &mut App) {
    if !s.connected() || s.session.setup.is_none() {
        return;
    }
    let url = scene_url(s);
    let existing = current_source(s).map(str::to_owned).or_else(|| {
        s.remote_camera
            .source_id
            .clone()
            .filter(|id| current_source(s) == Some(id.as_str()))
    });
    if let Some(id) = existing {
        let unchanged = s
            .session
            .setup
            .as_deref()
            .and_then(|setup| setup.source(&id))
            .is_some_and(|src| {
                matches!(&src.kind, SourceKind::Browser(b) if b.url.as_deref() == Some(url.as_str()))
            });
        s.remote_camera.source_id = Some(id.clone());
        if !unchanged {
            sources::update_remote_camera_url(s, &id, &url);
        }
        return;
    }
    match sources::ensure_remote_camera(s, SOURCE_NAME, &url) {
        Some(id) => s.remote_camera.source_id = Some(id),
        None => s.remote_camera.note =
            "Afegeix una escena perquè la font Navegador de la càmera remota es pugui crear.".into(),
    }
}

/// No hi ha cap servidor local que consultar: tot ho fa VDO.Ninja.
pub fn poll(_s: &mut App, _now: f64, _tx: &mut rune::Tx) -> bool {
    false
}

/// La vista prèvia dins del diàleg surt del mateix flux que les fonts.
pub fn target(s: &App) -> Option<(String, u32, u32, u32)> {
    if s.dialog != "remote-camera" {
        return None;
    }
    let id = current_source(s)?;
    Some((id.to_string(), 960, 540, 30))
}

fn select_quality(s: &mut App, quality: &str) {
    s.remote_camera.quality = quality.to_string();
    save(s);
    ensure_source(s);
}

fn set_guest(s: &mut App, name: String) {
    s.remote_camera.guest = name;
    save(s);
}

/// Crea una escena nova amb la font Navegador de la càmera remota (o la
/// reutilitza si ja existeix) i la posa en antena de seguida.
fn new_scene_with_camera(s: &mut App) {
    if !s.connected() || s.session.setup.is_none() {
        s.remote_camera.note = "Esperant que el motor es torni a connectar.".into();
        return;
    }
    let url = scene_url(s);
    let setup = match s.session.setup.as_deref() {
        Some(setup) => setup,
        None => return,
    };
    let names: Vec<String> = setup
        .scenes
        .iter()
        .map(|scene| model::scene_name(scene).to_owned())
        .collect();
    let scene_name = model::next_name("Càmera remota", names.iter().map(String::as_str));
    let scene_id = model::new_id(&scene_name, model::taken_ids(setup));
    let taken = model::taken_ids(setup);
    let existing = current_source(s).map(str::to_owned);
    let (source_id, new_source) = match existing {
        Some(id) => (id, None),
        None => {
            let id = model::new_id(SOURCE_NAME, taken.iter().copied());
            let source = json!({
                "kind": "browser",
                "id": id,
                "name": SOURCE_NAME,
                "url": url,
                "width": 1280,
                "height": 720,
                "fps": 30,
                "css": "body { background-color: rgba(0, 0, 0, 0); margin: 0px auto; overflow: hidden; }",
                "control_audio": true,
                "shutdown_when_hidden": false,
                "refresh_when_shown": false,
            });
            (id, Some(source))
        }
    };
    let width = 1280_i64;
    let height = 720_i64;
    let cw = i64::from(setup.canvas.width);
    let ch = i64::from(setup.canvas.height);
    let scale = 1.0_f64
        .min(cw as f64 / width as f64)
        .min(ch as f64 / height as f64);
    let item = json!({
        "source": source_id,
        "rect": {"x": (cw - width) / 2, "y": (ch - height) / 2, "width": width, "height": height},
        "fit": "none",
        "style": {"transform": {"scale": scale}},
    });
    let scene = json!({"id": scene_id, "name": scene_name, "items": [item]});
    let mut patch = json!({"scenes": [scene]});
    if let Some(source) = new_source {
        patch["sources"] = json!([source]);
    }
    let mut audio = setup.recording.program.audio.clone();
    if !audio.iter().any(|id| id == &source_id) {
        audio.push(source_id.clone());
        patch["recording"] = json!({"program": {"audio": audio}});
    }
    s.remote_camera.source_id = Some(source_id);
    let target = scene_id;
    let label = scene_name;
    s.edit_then(patch, move |s, ok| {
        if ok {
            s.remote_camera.note = format!("S’ha creat l’escena «{label}» amb la càmera remota.");
            s.choose_scene(&target);
        }
    });
}

pub fn dialog(s: &App) -> Option<El> {
    if s.dialog != "remote-camera" {
        return None;
    }
    let state = &s.remote_camera;
    let source_id = current_source(s).map(str::to_owned);
    let mut body = col().w_full().gap(8.);

    // 1. Sala VDO.Ninja creada automàticament.
    let mut invite = col().w_full().gap(8.).child(
        kit::muted(
            "Aquesta és una màscara de VDO.Ninja: la sala es crea sola i els enllaços van directament a vdo.ninja, sense túnel propi.",
        )
        .wrap(),
    );
    invite = invite.child(
        col()
            .w_full()
            .gap(6.)
            .child(kit::label("Nom de l’invitat"))
            .child(kit::field(
                "remote-camera/guest",
                &state.guest,
                "Convidat",
                |s, value| set_guest(s, value),
            )),
    );
    let mut qualities = row().gap(6.).center_y();
    qualities = qualities.child(kit::muted("Qualitat"));
    for (name, _) in QUALITIES {
        let active = state.quality == name;
        qualities = qualities.child(
            kit::quiet(
                format!("remote-camera/quality/{name}"),
                name,
                move |s| select_quality(s, name),
            )
            .fill(if active {
                kit::selected()
            } else {
                kit::header()
            })
            .role("radio")
            .checked(active),
        );
    }
    invite = invite.child(qualities);
    invite = invite.child(
        kit::muted(format!(
            "Sala: {} · Contrasenya: {}",
            state.room, state.pw
        ))
        .wrap(),
    );
    invite = invite.child(
        col()
            .w_full()
            .gap(6.)
            .child(kit::label("Enllaç per als convidats · copia’l per enviar-lo"))
            .child(kit::field(
                "remote-camera/invite",
                &guest_url(s),
                "",
                |_, _| {},
            ))
            .child(
                kit::muted(
                    "És la pàgina d’invitació de VDO.Ninja: l’invitat pot triar càmera o pantalla i ajustar el micròfon.",
                )
                .wrap(),
            ),
    );
    invite = invite.child(
        row().gap(8.)
            .child(kit::button("remote-camera/new", "Genera una sala nova", |s| {
                new_room(s);
                save(s);
                ensure_source(s);
            }))
            .child(kit::button(
                "remote-camera/guest-open",
                "Obre l’enllaç de l’invitat",
                |s| open_external(&guest_url(s)),
            )),
    );
    body = body.child(
        col()
            .w_full()
            .gap(8.)
            .child(kit::title("Sala i invitació"))
            .child(invite),
    );

    // 2. Sala de control VDO.Ninja (la de la web, amb totes les opcions).
    let control = col()
        .w_full()
        .gap(6.)
        .child(kit::title("Sala de control VDO.Ninja"))
        .child(kit::field(
            "remote-camera/control-url",
            &control_url(s),
            "",
            |_, _| {},
        ))
        .child(
            kit::muted(
                "Obre la sala de control en una finestra de Litscast amb l’aspecte del programa: amaga la marca i el tema de VDO.Ninja i hi tens totes les seves opcions (convidats, escenes, micròfon, càmera, xat i gravació).",
            )
            .wrap(),
        )
        .child(
            row().gap(8.).child(kit::primary(
                "remote-camera/control-open",
                "Obre la sala de control",
                open_control_room,
            )),
        );
    body = body.child(control);

    // 3. Font Navegador automàtica i vista prèvia.
    let mut browser = col()
        .w_full()
        .gap(6.)
        .child(kit::title("Font Navegador automàtica · àudio a la mescla inclòs"));
    if let Some(id) = &source_id {
        browser = browser.child(kit::field(
            "remote-camera/view",
            &scene_url(s),
            "",
            |_, _| {},
        ));
        let height = 100.;
        let picture = if s.feeds.has_picture(id) {
            s.feeds.picture(id).size(height * 16. / 9., height)
        } else {
            col()
                .w_full()
                .h_full()
                .center()
                .child(kit::muted("Esperant la càmera dels convidats…").wrap())
        };
        browser = browser.child(
            col()
                .w_full()
                .h(height + 16.)
                .center()
                .fill(kit::stage())
                .clip_soft(0.)
                .child(picture),
        );
        browser = browser.child(
            row().gap(8.)
                .child(kit::button(
                    "remote-camera/source-refresh",
                    "Actualitza la font",
                    |s| {
                        let id = current_source(s).map(str::to_owned);
                        if let Some(id) = id {
                            let url = scene_url(s);
                            sources::update_remote_camera_url(s, &id, &url);
                        }
                    },
                ))
                .child(kit::primary(
                    "remote-camera/scene-camera",
                    "Crea una escena nova amb la càmera",
                    new_scene_with_camera,
                )),
        );
    } else {
        browser = browser.child(
            kit::muted("Encara no hi ha cap font Navegador per a la càmera remota en aquesta escena.")
                .wrap(),
        );
        browser = browser.child(kit::button(
            "remote-camera/source-create",
            "Crea la font Navegador",
            ensure_source,
        ));
    }
    if !state.note.is_empty() {
        browser = browser.child(kit::muted(&state.note).wrap());
    }
    body = body.child(browser);

    let footer = row().gap(8.).child(kit::primary("remote-camera/close", "Tanca", |s| {
        s.close_dialog()
    }));
    let viewport = col()
        .key("remote-camera/body")
        .w_full()
        .min_h(0.0)
        .max_h((s.height - 210.0).clamp(260.0, 620.0))
        .scroll(ScrollSpec::default())
        .scroll_edge_fade(12.0)
        .child(body.w_full().px(4.0).py(4.0));
    Some(kit::sheet("Control de càmeres externes", 720., viewport, footer))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::desk::Desk;
    use litscast_protocol::SourceKind;

    #[test]
    fn opens_with_its_own_screen_and_creates_the_browser_source() {
        let mut desk = Desk::new();
        desk.rt.update(|s, _| open(s));
        desk.settle();
        assert_eq!(desk.rt.state.dialog, "remote-camera");
        let setup = desk.rt.state.session.setup.as_deref().expect("setup");
        let source = setup
            .sources
            .iter()
            .find(|src| model::source_name(src) == SOURCE_NAME)
            .expect("automatic browser source");
        let SourceKind::Browser(browser) = &source.kind else {
            panic!("not a browser source");
        };
        assert!(browser.control_audio);
        let url = browser.url.as_deref().unwrap_or_default();
        assert!(url.starts_with("https://vdo.ninja/?scene=0&room="), "{url}");
        assert!(
            setup
                .recording
                .program
                .audio
                .iter()
                .any(|id| id == &source.id),
            "browser audio in the program mix"
        );
        let source_id = source.id.clone();
        let room = desk.rt.state.remote_camera.room.clone();
        let pw = desk.rt.state.remote_camera.pw.clone();
        assert!(room.starts_with("litscast"), "{room}");
        assert!(pw.len() >= 12);
        assert!(url.contains(&format!("password={pw}")), "{url}");
        // The dialog renders its own controls and the sheet title.
        desk.rt.frame(1. / 60.);
        assert!(desk.rt.presented("remote-camera/new").is_some());
        assert!(desk.rt.presented("remote-camera/close").is_some());
        assert!(desk.rt.presented("remote-camera/invite").is_some());
        assert!(desk.rt.presented("remote-camera/control-url").is_some());
        assert!(desk.rt.presented("remote-camera/control-open").is_some());
        assert!(desk.rt.presented("remote-camera/scene-camera").is_some());
        assert_eq!(
            target(&desk.rt.state).map(|(id, ..)| id),
            Some(source_id.clone()),
            "the preview asks for the browser source's picture"
        );
        // A new scene with the remote camera is created in one click.
        desk.rt.update(|s, _| new_scene_with_camera(s));
        desk.settle();
        let setup = desk.rt.state.session.setup.as_deref().expect("setup");
        assert!(
            setup.scenes.iter().filter(|scene| {
                scene.items.iter().any(|item| item.source.as_deref() == Some(source_id.as_str()))
            }).count() >= 2,
            "the camera is also in a new scene"
        );
        // Close leaves the screen ready for the next open.
        desk.rt.update(|s, _| s.close_dialog());
        desk.settle();
    }
}
