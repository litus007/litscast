use litscast_protocol::api::InitParams;
use litscast_protocol::devices::{CameraKind, Devices, Permission};
use litscast_protocol::hello::EngineOs;
use litscast_protocol::init::{InitOptions, Initialized, Layout};
use litscast_protocol::library::{Collection, Profile};
use litscast_protocol::{Codec, Setup};
use rune::FileDialogOptions;

use super::{
    App, El, Method, Page, Tx, access, actions, available, call, choice, col, current, el, engine,
    first_run, go, heading, install, kit, note, optimize, radio, row, segments,
};

pub(super) struct Choices {
    display: String,
    camera: Option<String>,
    microphone: String,
    system_audio: bool,
    layout: Layout,
    size: (u32, u32),
    fps: u32,
    name: String,
    folder: String,
}

impl Default for Choices {
    fn default() -> Self {
        Self {
            display: "main".into(),
            camera: None,
            microphone: "default".into(),
            system_audio: true,
            layout: Layout::BottomRight,
            size: (1920, 1080),
            fps: 60,
            name: "La meva configuració".into(),
            folder: String::new(),
        }
    }
}

fn default_folder() -> &'static str {
    if engine::os() == EngineOs::Macos {
        "~/Movies/Litscast"
    } else {
        "~/Videos/Litscast"
    }
}

pub(super) fn blank(s: &mut App) {
    // InitSetup always creates a display or a placeholder. A blank collection
    // instead has one real scene, no items and no capture devices.
    let mut profile = Profile::starter("Nova");
    profile.recording.folder = default_folder().into();
    let codec = if engine::os() == EngineOs::Linux {
        Codec::H264
    } else {
        Codec::Hevc
    };
    profile.recording.program.encoder.codec = codec;
    profile.recording.iso.encoder.codec = codec;
    let setup = Setup::from_parts(Collection::blank("Nova", 1920, 1080), profile);
    install(s, setup, App::close_dialog);
}

pub(super) fn start(s: &mut App) {
    if first_run(s) {
        access::start_guide(s);
    }
}

pub(super) fn show_devices(s: &mut App) {
    go(s, Page::Devices);
    refresh(s);
}

fn refresh(s: &mut App) {
    call(
        s,
        "Buscant dispositius…",
        Method::Devices,
        |s, list: Devices| {
            let g = &mut s.wizard.guide;
            if !list.displays.iter().any(|d| d.id == g.display) {
                g.display = "main".into();
            }
            if let Some(id) = &g.camera
                && id != "none"
                && !list.cameras.iter().any(|c| c.id == *id && !c.suspended)
            {
                g.camera = Some("none".into());
            }
            if !matches!(g.microphone.as_str(), "none" | "default")
                && !list.microphones.iter().any(|m| m.id == g.microphone)
            {
                g.microphone = "none".into();
            }
            s.session.devices = Some(list);
        },
    );
}

fn group(name: &str) -> El {
    col()
        .min_w(0.)
        .gap(2.)
        .role("radiogroup")
        .label(name)
        .child(kit::title(name).pb(6.))
}

fn screens(g: &Choices, d: &Devices, x11: bool) -> El {
    let mut list = group("Pantalla");
    if d.displays.is_empty() {
        list = list.child(note("No s’ha trobat cap pantalla. La pantalla serà un espai reservat."));
    }
    let has_main = d.displays.iter().any(|display| display.main);
    for (i, display) in d.displays.iter().enumerate() {
        let main = display.main || (!has_main && i == 0);
        let id = if main {
            "main".into()
        } else {
            display.id.clone()
        };
        let mut meta = Vec::new();
        if main {
            meta.push("Pantalla principal".to_string());
        }
        if display.width > 0 && display.height > 0 {
            meta.push(format!("{}×{}", display.width, display.height));
        }
        list = list.child(choice(
            format!("wizard/display/{}", display.id),
            &display.name,
            &meta.join(" · "),
            g.display == id,
            move |s| s.wizard.guide.display = id.clone(),
        ));
    }
    if engine::os() == EngineOs::Linux {
        list = list.child(
            note(if !engine::is_local() {
                "Tria la pantalla a l’ordinador de gravació després de la configuració."
            } else if x11 {
                "Després de la configuració, tria una pantalla al selector X11 de Litscast."
            } else {
                "Després de la configuració, tria una pantalla al diàleg de compartició de l’escriptori."
            })
            .pt(6.),
        );
    }
    list
}

fn cameras(g: &Choices, d: &Devices) -> El {
    let mut list = group("Càmera").child(choice(
        "wizard/camera/auto".into(),
        "Automàtica",
        if d.cameras.is_empty() {
            "No s’ha trobat cap càmera"
        } else {
            "La millor càmera disponible"
        },
        g.camera.is_none(),
        |s| s.wizard.guide.camera = None,
    ));
    for c in d.cameras.iter().filter(|c| c.kind != CameraKind::DeskView) {
        let id = c.id.clone();
        let detail = if c.suspended {
            "No disponible".into()
        } else if d.cameras.iter().filter(|item| item.name == c.name).count() > 1 {
            id.clone()
        } else {
            c.kind.label().replace('_', " ")
        };
        let pick = choice(
            format!("wizard/camera/{id}"),
            &c.name,
            &detail,
            g.camera.as_deref() == Some(id.as_str()),
            move |s| s.wizard.guide.camera = Some(id.clone()),
        );
        list = list.child(available(pick, !c.suspended));
    }
    list.child(choice(
        "wizard/camera/none".into(),
        "Sense càmera",
        "",
        g.camera.as_deref() == Some("none"),
        |s| s.wizard.guide.camera = Some("none".into()),
    ))
}

fn microphones(g: &Choices, d: &Devices) -> El {
    let default = d.microphones.iter().find(|m| m.default).map_or(
        if d.microphones.is_empty() {
            "No s’ha trobat cap micròfon"
        } else {
            "Segueix la configuració del sistema"
        },
        |m| m.name.as_str(),
    );
    let mut list = group("Micròfon").child(choice(
        "wizard/mic/default".into(),
        "Per defecte del sistema",
        default,
        g.microphone == "default",
        |s| s.wizard.guide.microphone = "default".into(),
    ));
    for m in &d.microphones {
        let id = m.id.clone();
        let detail = if d
            .microphones
            .iter()
            .filter(|item| item.name == m.name)
            .count()
            > 1
        {
            m.id.as_str()
        } else {
            m.manufacturer.as_str()
        };
        list = list.child(choice(
            format!("wizard/mic/{id}"),
            &m.name,
            detail,
            g.microphone == id,
            move |s| s.wizard.guide.microphone = id.clone(),
        ));
    }
    list.child(choice(
        "wizard/mic/none".into(),
        "Sense micròfon",
        "",
        g.microphone == "none",
        |s| s.wizard.guide.microphone = "none".into(),
    ))
}

pub(super) fn devices(s: &App) -> (El, El) {
    let g = &s.wizard.guide;
    let mut body = col().gap(14.).child(
        row()
            .center_y()
            .gap(8.)
            .child(heading("Tria les teves fonts").grow(1.))
            .child(kit::quiet("wizard/permissions", "Permisos…", |s| {
                access::open(s, access::From::Devices)
            }))
            .child(kit::button("wizard/refresh", "Actualitza", refresh)),
    );
    if let Some(d) = &s.session.devices {
        let narrow = s.width < 680.;
        let lists = if narrow { col() } else { row() };
        let groups = [
            screens(g, d, s.wizard.access.x11),
            cameras(g, d),
            microphones(g, d),
        ];
        body = body
            .child(
                lists.gap(12.).children(
                    groups
                        .into_iter()
                        .map(|group| if narrow { group } else { group.grow(1.) }),
                ),
            )
            .child(kit::toggle(
                "wizard/system-audio",
                "Captura l’àudio d’escriptori",
                g.system_audio,
                |s| s.wizard.guide.system_audio ^= true,
            ));
        if !matches!(
            d.permissions.screen_recording,
            Permission::Granted | Permission::Unknown
        ) {
            body = body.child(note("Sense accés a la gravació de pantalla, la pantalla serà un espai reservat i l’àudio d’escriptori quedarà fora."));
        }
        if d.notes
            .iter()
            .any(|n| n.starts_with("Dispositius d’àudio PipeWire:"))
        {
            body = body.child(note("L’àudio de PipeWire no està disponible. Comprova que PipeWire s’estigui executant i actualitza els dispositius."));
        }
        body = body.children(
            s.wizard
                .access
                .hints
                .iter()
                .map(|hint| note(hint).selectable(true)),
        );
    } else if s.wizard.busy.is_none() {
        body = body.child(note(
            "Actualitza per comprovar pantalles, càmeres i micròfons.",
        ));
    }
    let back = kit::button("wizard/devices-back", "Enrere", |s| {
        if s.wizard.access.step {
            access::open(s, access::From::Guide);
        } else {
            go(s, Page::Welcome);
        }
    });
    let next = kit::primary("wizard/devices-next", "Següent: disseny", |s| {
        go(s, Page::Layout)
    });
    (
        body,
        actions(back, available(next, s.session.devices.is_some())),
    )
}

fn tile(layout: Layout, label: &str, g: &Choices) -> El {
    let selected = layout == g.layout;
    let top = matches!(layout, Layout::TopLeft | Layout::TopRight);
    let left = matches!(layout, Layout::BottomLeft | Layout::TopLeft);
    let (x, y, w, h) = if layout == Layout::SideBySide {
        (57., 0., 23., 45.)
    } else {
        (
            if left { 4. } else { 54. },
            if top { 4. } else { 27. },
            22.,
            14.,
        )
    };
    let preview = el().size(80., 45.).fill(kit::stage()).a11y_hidden().child(
        el().absolute(x, y)
            .size(w, h)
            .fill(if selected { kit::accent() } else { kit::dim() }),
    );
    radio(
        format!("wizard/layout/{layout:?}"),
        label,
        selected,
        move |s| s.wizard.guide.layout = layout,
    )
    .grow(1.)
    .py(10.)
    .radius(6.)
    .center()
    .child(
        col()
            .center_y()
            .gap(6.)
            .child(preview)
            .child(kit::label(label)),
    )
}

fn browse_folder() -> El {
    kit::button("wizard/browse", "Tria…", |_| {}).on_press(|s: &mut App, tx: &mut Tx| {
        let run = s.wizard.run;
        let options = FileDialogOptions {
            title: "Carpeta d’enregistraments".into(),
            ..Default::default()
        };
        tx.open_folder(options, move |s: &mut App, result, _| {
            if !current(s, run) || s.wizard.page != Page::Layout {
                return;
            }
            match result {
                Ok(Some(path)) => s.wizard.guide.folder = path.to_string_lossy().into_owned(),
                Ok(None) => {}
                Err(e) => s.wizard.error = e.to_string(),
            }
        });
    })
}

pub(super) fn layout(s: &App) -> (El, El) {
    let g = &s.wizard.guide;
    let mut body = col().gap(14.).child(heading("Disseny i gravació"));
    let camera = g.camera.as_deref() != Some("none")
        && s.session
            .devices
            .as_ref()
            .is_some_and(|d| !d.cameras.is_empty());
    if camera {
        let entries = [
            (Layout::BottomRight, "Baix a la dreta"),
            (Layout::BottomLeft, "Baix a l’esquerra"),
            (Layout::TopRight, "Dalt a la dreta"),
            (Layout::TopLeft, "Dalt a l’esquerra"),
            (Layout::SideBySide, "Costat a costat"),
        ];
        let mut tiles = col().role("radiogroup").label("Disposició de la càmera").gap(6.);
        for line in entries.chunks(if s.width < 650. { 2 } else { 5 }) {
            tiles = tiles.child(
                row()
                    .gap(6.)
                    .children(line.iter().map(|&(layout, label)| tile(layout, label, g))),
            );
        }
        body = body.child(tiles);
        if g.size.1 > g.size.0 {
            body = body.child(note("En un llenç vertical, la càmera va a sobre de la pantalla per als dissenys de dalt i a sota en els altres."));
        }
    } else {
        body = body.child(note(
            "La pantalla omple l’escena. Pots afegir una càmera més endavant a Fonts.",
        ));
    }
    let size = segments(
        "canvas",
        "Mida del llenç",
        g.size,
        &[
            ((1920, 1080), "1080p"),
            ((2560, 1440), "1440p"),
            ((3840, 2160), "4K"),
            ((1080, 1920), "Vertical"),
        ],
        |s, size| s.wizard.guide.size = size,
    );
    let fps = segments(
        "rate",
        "Freqüència de fotogrames",
        g.fps,
        &[(30, "30 fps"), (60, "60 fps")],
        |s, fps| s.wizard.guide.fps = fps,
    );
    let format = if s.width < 610. { col() } else { row() };
    body = body.child(
        format
            .gap(16.)
            .child(col().gap(6.).child(kit::title("Mida del llenç")).child(size))
            .child(col().gap(6.).child(kit::title("Freqüència de fotogrames")).child(fps)),
    );
    let mut folder = row().center_y().gap(8.).child(
        kit::field("wizard/folder", &g.folder, default_folder(), |s, text| {
            s.wizard.guide.folder = text
        })
        .label("Carpeta d’enregistraments")
        .grow(1.)
        .min_w(0.),
    );
    if engine::is_local() {
        folder = folder.child(browse_folder());
    }
    body = body
        .child(
            col()
                .gap(6.)
                .child(kit::title("Desa els enregistraments a"))
                .child(folder),
        )
        .child(
            col().gap(6.).child(kit::title("Nom de la configuració")).child(
                kit::field("wizard/name", &g.name, "La meva configuració", |s, text| {
                    s.wizard.guide.name = text
                })
                .label("Nom de la configuració"),
            ),
        );
    let back = kit::button("wizard/layout-back", "Enrere", |s| go(s, Page::Devices));
    let create = kit::primary("wizard/create", "Crea la configuració", create);
    (body, actions(back, create))
}

fn create(s: &mut App) {
    if !first_run(s) {
        return;
    }
    let g = &s.wizard.guide;
    let options = InitOptions {
        display: Some(g.display.clone()),
        camera: g.camera.clone(),
        microphone: Some(g.microphone.clone()),
        system_audio: Some(g.system_audio),
        layout: Some(g.layout),
        width: Some(g.size.0),
        height: Some(g.size.1),
        fps: Some(g.fps),
        name: Some(g.name.trim().to_owned()).filter(|n| !n.is_empty()),
        folder: Some(g.folder.trim().to_owned()).filter(|f| !f.is_empty()),
    };
    let params = InitParams {
        options,
        apply: false,
    };
    call(
        s,
        "Configurant les fonts…",
        Method::InitSetup(Box::new(params)),
        |s, made: Initialized| {
            if let Some(issue) = made.problems.first() {
                s.wizard.error = format!("{}: {}", issue.path, issue.message);
                return;
            }
            s.wizard.notes = made.notes;
            install(s, made.setup, optimize::open);
        },
    );
}
