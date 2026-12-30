//! Càmera remota: pantalla pròpia dins de l'aplicació amb el servidor de la
//! màscara en marxa i una font Navegador creada automàticament a l'escena.
//! Les pàgines són les de Litscast (sense marca d'OBS Ninja) i porten el logo.

use std::time::Duration;

use litscast_protocol::SourceKind;
use litscast_remote_camera::{RemoteCameraServer, RoomStatus, new_code};
use rune::{El, ScrollSpec, Tx, col, row};
use serde_json::json;

use crate::{App, desktop, kit, model, sources};

const SOURCE_NAME: &str = "Càmera remota";
const PREFS: &str = "litscast-ui-remote-camera.json";
const QUALITIES: [(&str, &str); 3] = [
    ("360p", "1200"),
    ("720p", "2500"),
    ("1080p", "4500"),
];

#[derive(Default)]
pub struct State {
    server: Option<RemoteCameraServer>,
    room: String,
    pw: String,
    guest: String,
    quality: String,
    public_url: String,
    source_id: Option<String>,
    status: Option<RoomStatus>,
    polled: Option<std::time::Instant>,
    note: String,
}

pub fn open(s: &mut App) {
    if s.remote_camera.server.is_none() {
        // El mateix port que l'ordre `litscast remote-camera`, perquè el túnel
        // sigui fàcil d'encaminar; si és ocupat, un port lliure qualsevol.
        let server = RemoteCameraServer::start("127.0.0.1", 8787, None, "https://vdo.ninja")
            .or_else(|_| RemoteCameraServer::start("127.0.0.1", 0, None, "https://vdo.ninja"));
        match server {
            Ok(server) => {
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
                        if let Some(url) = saved["public_url"].as_str() {
                            s.remote_camera.public_url = url.to_string();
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
                server.set_public_url(&s.remote_camera.public_url);
                s.remote_camera.note.clear();
                s.remote_camera.polled = None;
                s.remote_camera.server = Some(server);
            }
            Err(error) => {
                s.error(format!("No s’ha pogut iniciar la càmera remota: {error}"));
                return;
            }
        }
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
            "public_url": state.public_url,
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
    s.remote_camera.status = None;
    s.remote_camera.polled = None;
    s.remote_camera.note.clear();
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

fn join_url(s: &App) -> String {
    let state = &s.remote_camera;
    let base = match state.server.as_ref() {
        Some(server) => server.base(),
        None => String::new(),
    };
    let name = if state.guest.trim().is_empty() {
        "Convidat"
    } else {
        state.guest.trim()
    };
    format!(
        "{base}/join?id={}&pw={}&name={}&quality={}&bitrate={}",
        enc(&state.room),
        enc(&state.pw),
        enc(name),
        enc(&state.quality),
        bitrate(&state.quality)
    )
}

fn view_url(s: &App) -> String {
    let state = &s.remote_camera;
    let port = state.server.as_ref().map_or(8787, RemoteCameraServer::port);
    format!(
        "http://127.0.0.1:{port}/view?id={}&pw={}&quality={}&bitrate={}",
        enc(&state.room),
        enc(&state.pw),
        enc(&state.quality),
        bitrate(&state.quality)
    )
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
    let url = view_url(s);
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

pub fn poll(s: &mut App, now: f64, tx: &mut Tx) -> bool {
    if s.dialog != "remote-camera" {
        return false;
    }
    let Some(server) = s.remote_camera.server.as_ref() else {
        return false;
    };
    let due = s
        .remote_camera
        .polled
        .is_none_or(|at| at.elapsed() >= Duration::from_millis(400));
    if due {
        s.remote_camera.polled = Some(std::time::Instant::now());
        let status = server.status(&s.remote_camera.room, &s.remote_camera.pw);
        let changed = status.map(|x| (x.connected, x.active, x.kicked, x.mic, x.cam))
            != s.remote_camera
                .status
                .map(|x| (x.connected, x.active, x.kicked, x.mic, x.cam));
        s.remote_camera.status = status;
        if changed || s.remote_camera.source_id.is_none() {
            // La font pot haver estat esborrada mentrestant.
            if current_source(s).is_none() {
                s.remote_camera.source_id = None;
            }
        }
        tx.wake_after(Duration::from_millis(400));
        if changed {
            return true;
        }
    }
    if s.remote_camera.polled.is_none() || now < 0.0 {
        tx.wake_after(Duration::from_millis(400));
    }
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

fn command(s: &mut App, action: &str) {
    let Some(server) = s.remote_camera.server.as_ref() else {
        return;
    };
    if !server.command(&s.remote_camera.room, &s.remote_camera.pw, action) {
        s.error("No s’ha pogut enviar l’ordre a l’invitat.");
        return;
    }
    s.remote_camera.polled = None;
}

fn select_quality(s: &mut App, quality: &str) {
    s.remote_camera.quality = quality.to_string();
    save(s);
    ensure_source(s);
}

fn set_public_url(s: &mut App, url: String) {
    s.remote_camera.public_url = url;
    if let Some(server) = s.remote_camera.server.as_ref() {
        server.set_public_url(&s.remote_camera.public_url);
    }
    save(s);
}

fn set_guest(s: &mut App, name: String) {
    s.remote_camera.guest = name;
    save(s);
}

pub fn dialog(s: &App) -> Option<El> {
    if s.dialog != "remote-camera" {
        return None;
    }
    let state = &s.remote_camera;
    let Some(server) = state.server.as_ref() else {
        return None;
    };
    let local = server.local_url();
    let source_id = current_source(s).map(str::to_owned);
    let mut body = col().w_full().gap(8.);

    // 1. Connexió i enllaç de l'invitat.
    let mut invite = col().w_full().gap(8.);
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
        col()
            .w_full()
            .gap(6.)
            .child(kit::label("Adreça pública HTTPS del túnel"))
            .child(kit::field(
                "remote-camera/public-url",
                &state.public_url,
                "https://el-teu-tunel.exemple",
                |s, value| set_public_url(s, value),
            ))
            .child(
                kit::muted(format!(
                    "Adreça local del servidor: {local} · Fes un túnel HTTPS cap aquí (per exemple `cloudflared tunnel --url {local}`) i enganxa l’adreça https. Amb HTTP el mòbil bloqueja la càmera i el micròfon."
                ))
                .wrap(),
            ),
    );
    invite = invite.child(
        col()
            .w_full()
            .gap(6.)
            .child(kit::label("Enllaç per a l’invitat · copia’l per enviar-lo"))
            .child(kit::field(
                "remote-camera/invite",
                &join_url(s),
                "",
                |_, _| {},
            )),
    );
    body = body.child(
        col()
            .w_full()
            .gap(10.)
            .child(kit::title("Sala i invitació"))
            .child(invite)
            .child(
                row()
                    .gap(8.)
                    .child(kit::button("remote-camera/new", "Genera una sala nova", |s| {
                        new_room(s);
                        save(s);
                        ensure_source(s);
                    })),
            ),
    );

    // 2. Font Navegador automàtica i vista prèvia.
    let mut browser = col()
        .w_full()
        .gap(6.)
        .child(kit::title("Font Navegador automàtica · àudio a la mescla inclòs"));
    if let Some(id) = &source_id {
        browser = browser.child(kit::field(
            "remote-camera/view",
            &view_url(s),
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
                .child(kit::muted("Esperant la càmera de l’invitat…").wrap())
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
            row().gap(8.).child(kit::button(
                "remote-camera/source-refresh",
                "Actualitza la font",
                |s| {
                    let id = current_source(s).map(str::to_owned);
                    if let Some(id) = id {
                        let url = view_url(s);
                        sources::update_remote_camera_url(s, &id, &url);
                    }
                },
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

    // 3. Controls de l'amfitrió.
    let status = state.status.unwrap_or(RoomStatus {
        connected: false,
        active: false,
        kicked: false,
        mic: true,
        cam: true,
        pending: 0,
    });
    let state_text = if status.connected {
        format!(
            "Invitat connectat · micròfon {} · càmera {}",
            if status.mic { "actiu" } else { "silenciat" },
            if status.cam { "activa" } else { "aturada" }
        )
    } else if status.kicked {
        "Has expulsat l’invitat. Fes una sala nova per convidar algú altre.".into()
    } else if status.active {
        "L’invitat és a punt; esperant que comparteixi la càmera…".into()
    } else {
        "Cap invitat connectat. Els controls s’activen quan l’invitat comença a compartir.".into()
    };
    body = body.child(kit::muted(state_text).wrap());
    let connected = status.connected || status.active;
    let mut footer = row().gap(8.);
    if connected {
        footer = footer
            .child(kit::button(
                "remote-camera/mic",
                if status.mic {
                    "Silencia el micròfon"
                } else {
                    "Activa el micròfon"
                },
                move |s| command(s, if status.mic { "mic_off" } else { "mic_on" }),
            ))
            .child(kit::button(
                "remote-camera/cam",
                if status.cam {
                    "Atura la càmera"
                } else {
                    "Activa la càmera"
                },
                move |s| command(s, if status.cam { "cam_off" } else { "cam_on" }),
            ))
            .child(kit::danger("remote-camera/kick", "Expulsa l’invitat", |s| {
                command(s, "kick")
            }));
    }
    footer = footer.child(kit::primary("remote-camera/close", "Tanca", |s| {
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
    Some(kit::sheet("Càmera remota", 720., viewport, footer))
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
        assert!(url.starts_with("http://127.0.0.1:"), "{url}");
        assert!(url.contains("/view?id="), "{url}");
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
        // The dialog renders its own controls and the sheet title.
        desk.rt.frame(1. / 60.);
        assert!(desk.rt.presented("remote-camera/new").is_some());
        assert!(desk.rt.presented("remote-camera/close").is_some());
        assert!(desk.rt.presented("remote-camera/invite").is_some());
        assert_eq!(
            target(&desk.rt.state).map(|(id, ..)| id),
            Some(source_id),
            "the preview asks for the browser source's picture"
        );
        // Close leaves the server alive for the next open.
        desk.rt.update(|s, _| s.close_dialog());
        desk.settle();
    }
}
