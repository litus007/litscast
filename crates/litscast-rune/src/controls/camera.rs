//! The output lives on the engine's computer. Use its operating system and
//! capabilities even when this window is connected from another platform.

use litscast_protocol::api::Method;
use litscast_protocol::hello::EngineOs;
use litscast_protocol::virtual_camera::{
    SIZES, Target, VirtualCameraRemoval, VirtualCameraSettings, VirtualCameraState as Camera,
    VirtualCameraStatus,
};
use rune::{El, Tx, col, row};
use serde_json::json;

use super::{close_button, enabled, failed, picker, ready, request, sheet, switch, warning};
use crate::palette::Item;
use crate::{App, engine, kit, model};

fn state(s: &App) -> Camera {
    s.session.vcam.as_ref().map_or(Camera::Stopped, |x| x.state)
}

fn on(s: &App) -> bool {
    matches!(state(s), Camera::Running | Camera::Starting)
}

fn unavailable(s: &App) -> Option<&str> {
    let camera = s.session.vcam.as_ref();
    if let Some(reason) = camera
        .and_then(|x| x.unavailable_reason.as_deref())
        .filter(|x| !x.is_empty())
    {
        return Some(reason);
    }
    if engine::os() == EngineOs::Windows && !on(s) {
        // A missing status or an old publisher-only engine is not evidence
        // that applications can open the camera.
        match camera {
            None => return Some("Esperant l’estat de la càmera del motor de Windows."),
            Some(x) if x.transport != "windows-directshow" || !x.removable => {
                return Some("El motor de Windows no ha informat cap càmera DirectShow instal·lada.");
            }
            _ => {}
        }
    }
    None
}

fn can_open(s: &App) -> bool {
    ready(s) || (s.connected() && engine::os() == EngineOs::Windows)
}

fn idle(s: &App) -> bool {
    can_open(s) && !s.session.busy_vcam && matches!(state(s), Camera::Stopped | Camera::Failed)
}

fn configurable(s: &App) -> bool {
    idle(s) && s.session.setup.is_some()
}

fn can_toggle(s: &App) -> bool {
    s.connected()
        && !s.session.busy_vcam
        && (on(s) || (configurable(s) && unavailable(s).is_none() && !s.session.editing()))
}

pub(crate) fn open(s: &mut App) {
    s.controls.expanded.clear();
    s.open_dialog("controls:camera", "");
    if engine::os() == EngineOs::Windows {
        s.refresh_status();
    }
}

fn toggle(s: &mut App) {
    if !can_toggle(s) {
        return;
    }
    let start = !on(s);
    if start {
        if s.pressed_twice("camera") {
            return;
        }
    } else {
        // Never suppress stopping the virtual camera.
        s.note_pressed("camera");
    }
    let before = s.session.vcam.clone();
    s.controls.starting_camera = start;
    s.session.busy_vcam = true;
    let method = if start {
        Method::VirtualCameraStart
    } else {
        Method::VirtualCameraStop
    };
    request::<VirtualCameraStatus>(s, method, move |s, reply| {
        s.session.busy_vcam = false;
        match reply {
            Ok(camera) if s.session.vcam == before => s.session.vcam = Some(camera),
            Ok(_) => {}
            Err(e) => {
                let needs_setup = e.message.contains("not installed")
                    || e.message.contains("Login Items & Extensions");
                failed(
                    s,
                    if start {
                        "No s’ha pogut iniciar la càmera virtual"
                    } else {
                        "No s’ha pogut aturar la càmera virtual"
                    },
                    e,
                );
                if needs_setup && s.dialog.is_empty() && s.connected() {
                    open(s);
                }
            }
        }
        s.refresh_status();
    });
}

fn label(s: &App) -> &'static str {
    if s.controls.installing_camera {
        return "Setting up…";
    }
    if s.session.removing_vcam {
        return "Removing…";
    }
    if s.session.busy_vcam {
        return if s.controls.starting_camera {
            "Iniciant…"
        } else {
            "Aturant…"
        };
    }
    match state(s) {
        Camera::Starting => "Iniciant…",
        Camera::Stopping => "Aturant…",
        _ if s.controls.dock_width < 196. => "Virtual Cam",
        _ => "Càmera virtual",
    }
}

fn action(s: &App) -> &'static str {
    if on(s) {
        "Atura la càmera virtual"
    } else {
        "Inicia la càmera virtual"
    }
}

pub(super) fn actions(s: &App, place: &'static str, out: &mut Vec<Item>) {
    let running = on(s);
    let ready = can_toggle(s) && !matches!(state(s), Camera::Stopping);
    out.push(
        Item::new(
            "output/camera/run/on",
            "Inicia la càmera virtual",
            place,
            toggle,
        )
        .also(&["virtual webcam", "start virtual cam"])
        .unless(running, "En marxa")
        .when(ready),
    );
    out.push(
        Item::new(
            "output/camera/run/off",
            "Atura la càmera virtual",
            place,
            toggle,
        )
        .also(&["stop virtual cam"])
        .careful()
        .running()
        .unless(!running, "Aturat")
        .when(ready),
    );
}

pub(super) fn buttons(s: &App) -> El {
    let target = if unavailable(s).is_some() && !on(s) {
        open
    } else {
        toggle
    };
    let button = switch("controls-camera", "camera", label(s), on(s), target)
        .grow(1.0)
        .min_w(0.0)
        .label(if unavailable(s).is_some() {
            "Configuració de la càmera virtual"
        } else {
            action(s)
        })
        .help(unavailable(s).unwrap_or_else(|| action(s)));
    row()
        .items_center()
        .gap(4.0)
        .child(enabled(
            button,
            can_toggle(s) || (idle(s) && unavailable(s).is_some()),
        ))
        .child(enabled(
            kit::icon(
                "controls-camera-settings",
                if unavailable(s).is_some() || state(s) == Camera::Failed {
                    "warning"
                } else {
                    "settings"
                },
                "Ajustos de la càmera virtual",
                open,
            )
            .size(28., 28.)
            .fill(kit::control()),
            can_open(s),
        ))
}

fn install(s: &mut App) {
    if !idle(s) || !engine::is_local() || !s.session.vcam.as_ref().is_some_and(|v| v.installable) {
        return;
    }
    s.session.busy_vcam = true;
    s.controls.installing_camera = true;
    request::<VirtualCameraStatus>(s, Method::VirtualCameraInstall, |s, result| {
        s.session.busy_vcam = false;
        s.controls.installing_camera = false;
        match result {
            Ok(camera) => {
                s.session.vcam = Some(camera);
                s.toast("Càmera Litscast registrada en aquest compte de Windows.");
            }
            Err(e) => failed(s, "No s’ha pogut configurar la càmera Litscast", e),
        }
        s.refresh_status();
    });
}

fn remove(s: &mut App) {
    if !idle(s) || !engine::is_local() || !s.session.vcam.as_ref().is_some_and(|v| v.removable) {
        return;
    }
    s.session.busy_vcam = true;
    s.session.removing_vcam = true;
    request::<VirtualCameraRemoval>(s, Method::VirtualCameraRemove, |s, result| {
        s.session.busy_vcam = false;
        s.session.removing_vcam = false;
        match result {
            Ok(reply) => {
                let title = if reply.restart_needed {
                    "Reinicia per acabar d’eliminar la càmera virtual"
                } else {
                    "Càmera virtual eliminada"
                };
                if engine::os() == EngineOs::Windows {
                    s.toast(reply.message);
                } else {
                    s.toast(format!("{title}. {}", reply.message));
                }
            }
            Err(e) => failed(s, "No s’ha pogut eliminar la càmera virtual", e),
        }
        s.refresh_status();
    });
}

// A different target replaces all target-specific ids. Explicit nulls matter:
// this is a merge patch, and the protocol rejects even unused leftover ids.
fn change(s: &mut App, field: &str, id: &str) {
    if !configurable(s) {
        return;
    }
    let Some(setup) = s.session.setup.as_deref() else {
        return;
    };
    let mut v = setup.virtual_camera.clone();
    match field {
        "target" => {
            let old = v.target;
            v.scene = None;
            v.source = None;
            v.canvas = None;
            if old == Target::Canvas {
                (v.width, v.height) = (None, None);
            }
            v.target = match id {
                "program" => Target::Program,
                "preview" => Target::Preview,
                "vertical" => Target::Vertical,
                "scene" => {
                    v.scene = setup.scenes.first().map(|x| x.id.clone());
                    Target::Scene
                }
                "source" => {
                    v.source = setup
                        .sources
                        .iter()
                        .find(|x| x.kind.has_video())
                        .map(|x| x.id.clone());
                    Target::Source
                }
                _ => {
                    let Some(canvas) = id.strip_prefix("canvas:") else {
                        return;
                    };
                    v.canvas = Some(canvas.to_owned());
                    Target::Canvas
                }
            };
            if v.target == Target::Canvas {
                (v.width, v.height) = (None, None);
                let (w, h) = v.size(setup);
                if !SIZES.contains(&(w, h)) {
                    let (w, h) = if h > w { (1080, 1920) } else { (1920, 1080) };
                    (v.width, v.height) = (Some(w), Some(h));
                }
            }
        }
        "scene" if v.target == Target::Scene => v.scene = Some(id.into()),
        "source" if v.target == Target::Source => v.source = Some(id.into()),
        "size" => {
            let size = SIZES.iter().find(|(w, h)| format!("{w}x{h}") == id);
            v.width = size.map(|x| x.0);
            v.height = size.map(|x| x.1);
        }
        _ => return,
    }
    if v == setup.virtual_camera {
        return;
    }
    if let Some(issue) = v.issues(setup).first() {
        s.error(issue.message.clone());
        return;
    }
    s.edit(json!({"virtual_camera": {
        "target": v.target, "scene": v.scene, "source": v.source,
        "canvas": v.canvas, "width": v.width, "height": v.height,
    }}));
}

fn settings(s: &App, v: &VirtualCameraSettings) -> El {
    let Some(setup) = s.session.setup.as_deref() else {
        return col();
    };
    let mut targets = vec![
        ("program".into(), "Program".into()),
        ("preview".into(), "Studio preview".into()),
    ];
    if !setup.scenes.is_empty() {
        targets.push(("scene".into(), "Una escena".into()));
    }
    if setup.sources.iter().any(|x| x.kind.has_video()) {
        targets.push(("source".into(), "Una font".into()));
    }
    for canvas in s.session.extra_canvases() {
        let id = if canvas.is_vertical() {
            "vertical".into()
        } else {
            format!("canvas:{canvas}")
        };
        targets.push((id, format!("{} program", s.session.canvas_label(canvas))));
    }
    let target = match v.target {
        Target::Program => "program".into(),
        Target::Preview => "preview".into(),
        Target::Scene => "scene".into(),
        Target::Source => "source".into(),
        Target::Vertical => "vertical".into(),
        Target::Canvas => format!("canvas:{}", v.canvas.as_deref().unwrap_or_default()),
    };
    let mut body = col().gap(8.).child(picker(
        s,
        "camera-target",
        "Shows",
        &target,
        targets,
        |s, id| change(s, "target", id),
    ));
    if v.target == Target::Scene {
        let scenes = setup
            .scenes
            .iter()
            .map(|sc| (sc.id.clone(), model::scene_name(sc).to_owned()))
            .collect();
        body.push_child(picker(
            s,
            "camera-scene",
            "Scene",
            v.scene.as_deref().unwrap_or_default(),
            scenes,
            |s, id| change(s, "scene", id),
        ));
    } else if v.target == Target::Source {
        let sources = setup
            .sources
            .iter()
            .filter(|src| src.kind.has_video())
            .map(|src| (src.id.clone(), model::source_name(src).to_owned()))
            .collect();
        body.push_child(picker(
            s,
            "camera-source",
            "Source",
            v.source.as_deref().unwrap_or_default(),
            sources,
            |s, id| change(s, "source", id),
        ));
    }
    let canvas = VirtualCameraSettings {
        width: None,
        height: None,
        ..v.clone()
    };
    let (w, h) = canvas.size(setup);
    let mut sizes = vec![(String::new(), format!("Canvas · {w} × {h}"))];
    sizes.extend(
        SIZES
            .iter()
            .map(|(w, h)| (format!("{w}x{h}"), format!("{w} × {h}"))),
    );
    let size = v
        .width
        .zip(v.height)
        .map(|(w, h)| format!("{w}x{h}"))
        .unwrap_or_default();
    body.push_child(picker(
        s,
        "camera-size",
        "Mida de sortida",
        &size,
        sizes,
        |s, id| change(s, "size", id),
    ));
    enabled(body, configurable(s))
}

pub(super) fn dialog(s: &App) -> El {
    let mut body = col().gap(10.).w_full();
    let camera = s.session.vcam.as_ref();
    if let Some(setup) = s.session.setup.as_deref() {
        let v = &setup.virtual_camera;
        let (w, h, fps) = match camera {
            Some(x) if on(s) && x.width > 0 => (x.width, x.height, x.fps),
            _ => {
                let (w, h) = v.size(setup);
                (w, h, v.fps(setup))
            }
        };
        let name = match state(s) {
            Camera::Starting => "Iniciant",
            Camera::Stopping => "Aturant…",
            Camera::Running => "En marxa",
            Camera::Stopped => "Aturada",
            Camera::Failed => "Ha fallat",
        };
        body.push_child(kit::title(format!("{name} · {w} × {h} a {fps} fps")));
        body.push_child(settings(s, v));
    }
    if let Some(x) = camera.filter(|x| x.state == Camera::Running) {
        if x.transport == "windows-pipe-nv12" {
            body.push_child(kit::muted("Diagnostic pipe only.").wrap());
        } else if let Some(name) = &x.destination {
            body.push_child(kit::label(format!("Enviant a {name}")).wrap());
        }
        body.push_child(
            kit::mono(format!(
                "{} enviats · {} repetits · {} perduts",
                litscast_protocol::counted(x.frames_sent, "fotograma"),
                x.frames_repeated,
                x.frames_dropped
            ))
            .wrap(),
        );
        if let Some(limit) = x.governor_fps {
            let msg = match limit {
                0 if x.frames_sent == 0 => {
                    "La qualitat automàtica ha pausat els fotogrames en directe abans de la primera imatge.".into()
                }
                0 => {
                    "La qualitat automàtica manté l’última imatge per protegir la gravació.".into()
                }
                fps => format!(
                    "La qualitat automàtica ha baixat la càmera a {fps} fps per protegir la gravació."
                ),
            };
            body.push_child(kit::label(msg).color(warning()).wrap());
        }
        body.push_child(kit::muted("Atura la càmera per canviar-ne la sortida.").wrap());
    }
    let reason = unavailable(s);
    if let Some(reason) = reason {
        body.push_child(kit::label(reason).color(warning()).wrap());
        if reason.contains("v4l2loopback")
            && let Some((_, command)) = reason.split_once("then run: ")
        {
            let command = command.trim().to_owned();
            body.push_child(kit::button("camera-copy", "Copia l’ordre", |_| {}).on_press(
                move |s: &mut App, tx: &mut Tx| {
                    tx.copy(command.clone());
                    s.toast("Ordre copiada.");
                },
            ));
        }
    }
    if let Some(e) = camera
        .and_then(|x| x.last_error.as_deref())
        .filter(|e| !e.is_empty() && !reason.is_some_and(|r| e.contains(r)))
    {
        body.push_child(kit::label(e).color(warning()).wrap());
    }
    if engine::is_local() && camera.is_some_and(|x| x.installable) {
        let repair = camera.is_some_and(|x| x.removable);
        let label = if repair {
            "Repara la càmera Litscast…"
        } else {
            "Instal·la la càmera Litscast…"
        };
        let button = kit::button("camera-install", label, move |s| {
            s.confirm(
                if repair { "Reparar la càmera Litscast?" } else { "Instal·lar la càmera Litscast?" },
                "Això registra la càmera Litscast per a aplicacions DirectShow de 32 i 64 bits en el teu compte de Windows. La càmera està aturada fins que la inicies.",
                install,
            );
        });
        body.push_child(enabled(button, idle(s)));
    }
    if engine::is_local() && camera.is_some_and(|x| x.removable) {
        let button = kit::quiet("camera-remove", "Elimina la càmera virtual…", |s| {
            let message = if engine::os() == EngineOs::Windows {
                "Les aplicacions DirectShow del teu compte de Windows ja no llistaran la càmera Litscast."
            } else {
                "Això elimina l’extensió de càmera de Litscast."
            };
            s.confirm("Eliminar la càmera virtual?", message, remove);
        });
        body.push_child(enabled(button, idle(s)));
    }
    let footer = row()
        .gap(8.)
        .justify_end()
        .child(close_button())
        .child(enabled(
            kit::primary("camera-toggle", action(s), toggle),
            can_toggle(s),
        ));
    sheet(s, "Càmera virtual", 460., body, footer)
}
