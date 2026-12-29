use litscast_protocol::SourceKind;
use litscast_protocol::api::{Capacity, ScreenPickParams, ScreenPicked};
use litscast_protocol::change::Difference;
use litscast_protocol::hello::EngineOs;
use litscast_protocol::optimize::{
    Goal, OptimizeParams, Optimized, SpeedTest, SpeedTestParams, mbps,
};
use litscast_protocol::stream::StreamService;
use serde_json::Value;

use super::{
    App, Applied, ApplyParams, Change, El, Method, Page, access, actions, available, call, choice,
    col, el, engine, go, heading, in_use, kit, note, row, segments, separate_call,
};

pub(super) struct State {
    ready: bool,
    goal: Goal,
    service: StreamService,
    server: String,
    speed: Option<SpeedTest>,
    revision: u64,
    result: Option<Box<Optimized>>,
    details: bool,
    picked: Option<ScreenPicked>,
}

impl Default for State {
    fn default() -> Self {
        Self {
            ready: false,
            goal: Goal::Recording,
            service: StreamService::Twitch,
            server: String::new(),
            speed: None,
            revision: 0,
            result: None,
            details: false,
            picked: None,
        }
    }
}

pub(super) fn open(s: &mut App) {
    go(s, Page::Goal);
    prime(s);
}

// A first setup can still be on its way back through App::reload. Read
// stream defaults once, so later status updates don't reset the form.
pub(super) fn prime(s: &mut App) -> bool {
    let opt = &mut s.wizard.optimize;
    if opt.ready {
        return false;
    }
    let Some(setup) = &s.session.setup else {
        return false;
    };
    if let Some(stream) = &setup.stream {
        opt.goal = Goal::Both;
        opt.service = stream.service;
        opt.server = stream.server.clone().unwrap_or_default();
    }
    opt.ready = true;
    true
}

const SERVICES: &[(StreamService, &str)] = &[
    (StreamService::Twitch, "Twitch"),
    (StreamService::Youtube, "YouTube"),
    (StreamService::Facebook, "Facebook"),
    (StreamService::Kick, "Kick"),
    (StreamService::Custom, "Personalitzat"),
];

fn service_name(service: StreamService) -> &'static str {
    SERVICES
        .iter()
        .find(|(id, _)| *id == service)
        .map_or("Personalitzat", |(_, label)| *label)
}

fn service_changed(s: &mut App, service: StreamService) {
    let opt = &mut s.wizard.optimize;
    if opt.service != service {
        opt.service = service;
        opt.speed = None;
        opt.server = s
            .session
            .setup
            .as_ref()
            .and_then(|setup| setup.stream.as_ref())
            .filter(|stream| stream.service == service)
            .and_then(|stream| stream.server.clone())
            .unwrap_or_default();
        s.wizard.error.clear();
    }
}

fn server(opt: &State) -> Option<String> {
    let url = opt.server.trim();
    (!url.is_empty()).then(|| url.to_owned())
}

fn ready(s: &App) -> bool {
    let opt = &s.wizard.optimize;
    if !s.connected() || s.session.setup.is_none() || s.session.editing() || in_use(s) || !opt.ready
    {
        return false;
    }
    if !opt.goal.streams() {
        return true;
    }
    if !engine::is_local() {
        return s
            .session
            .setup
            .as_ref()
            .and_then(|setup| setup.stream.as_ref())
            .is_some_and(|stream| stream.service == opt.service && stream.server == server(opt));
    }
    opt.service.default_server().is_some() || !opt.server.trim().is_empty()
}

fn test_upload(s: &mut App) {
    if !ready(s) {
        return;
    }
    if s.wizard.optimize.service == StreamService::Custom {
        s.confirm("Vols provar aquest servidor?", "Litscast enviarà uns segons de vídeo de farciment. Els espectadors el poden veure si el teu servidor el reenvia a un servei en directe.", test);
    } else {
        test(s);
    }
}

fn test(s: &mut App) {
    if !ready(s) {
        return;
    }
    let opt = &s.wizard.optimize;
    let params = SpeedTestParams {
        service: Some(opt.service),
        server: server(opt),
        seconds: None,
        // `test_upload` confirms with the user before calling `test` for Custom.
        allow_live: opt.service == StreamService::Custom,
        ..Default::default()
    };
    s.wizard.optimize.speed = None;
    let revision = s.session.revision;
    separate_call(
        s,
        "Provant la velocitat de pujada…",
        Method::SpeedTest(Box::new(params)),
        move |s, speed: SpeedTest| {
            if s.session.revision == revision {
                s.wizard.optimize.speed = Some(speed);
            } else {
                s.wizard.error = "Els ajustos de retransmissió han canviat. Torna-ho a provar.".into();
            }
        },
    );
}

fn benchmark(s: &mut App) {
    if !ready(s) {
        return;
    }
    let opt = &s.wizard.optimize;
    let streams = opt.goal.streams();
    let params = OptimizeParams {
        goal: opt.goal,
        service: streams.then_some(opt.service),
        server: if streams { server(opt) } else { None },
        upload_kbps: opt
            .speed
            .as_ref()
            .filter(|_| streams)
            .and_then(|speed| speed.upload_kbps),
        folder: None,
        apply: false,
    };
    let revision = s.session.revision;
    separate_call(
        s,
        "Provant els codificadors i la velocitat de gravació…",
        Method::Optimize(Box::new(params)),
        move |s, result: Optimized| {
            if s.session.revision != revision || s.session.editing() {
                s.wizard.error = "La configuració ha canviat durant la prova. Torna-la a executar.".into();
                return;
            }
            let opt = &mut s.wizard.optimize;
            if let Some(speed) = &result.speed {
                opt.speed = Some(speed.clone());
            }
            opt.revision = revision;
            opt.result = Some(Box::new(result));
            go(s, Page::Summary);
        },
    );
}

fn apply(s: &mut App) {
    let opt = &s.wizard.optimize;
    let Some(result) = &opt.result else { return };
    if !ready(s) || opt.revision != s.session.revision || result.differences.is_empty() {
        return;
    }
    // Keep the revision used by the benchmark. Never rebase a complete
    // recommended setup onto a newer edit, even during a pending reload.
    let revision = opt.revision;
    let params = ApplyParams {
        message: None,
        by: Some("app".into()),
        revision,
        change: Change::Setup(Box::new(result.setup.clone())),
        live: false,
    };
    call(
        s,
        "Aplicant la configuració…",
        Method::Apply(Box::new(params)),
        move |s, applied: Applied| {
            s.history.made(applied.version.as_deref(), applied.revision);
            // `wizard::call` skips this closure on error or when the wizard is
            // closed; also skip no-op or gapped applies so `remember(None)`
            // never leaves a dangling step to capture a later external edit.
            if revision.checked_add(1) == Some(applied.revision)
                && !applied.changes.is_empty()
                && s.session.revision == revision
                && !s.session.editing()
                && !s.session.confirmed_gap
            {
                s.session.remember(None);
            }
            s.reload();
            s.refresh_status();
            s.close_dialog();
            s.toast("S’ha aplicat la configuració recomanada.");
        },
    );
}

fn speed_line(speed: &SpeedTest) -> El {
    let measured = match speed.upload_kbps {
        Some(kbps) => format!(
            "{}{} up",
            if speed.capped { "At least " } else { "" },
            mbps(kbps)
        ),
        None => "No mesurat".into(),
    };
    col()
        .gap(3.)
        .child(
            kit::label(format!(
                "{measured} · Retransmet a {}",
                mbps(speed.recommended_kbps)
            ))
            .wrap(),
        )
        .children(speed.reason.iter().map(note))
}

fn stream_options(s: &App) -> El {
    let opt = &s.wizard.optimize;
    let mut body = col().gap(8.).child(kit::title("Servei de retransmissió"));
    if engine::is_local() {
        for services in SERVICES.chunks(if s.width < 542. { 3 } else { 5 }) {
            body = body.child(segments(
                services[0].0.id(),
                "Servei",
                opt.service,
                services,
                service_changed,
            ));
        }
        if opt.service.default_server().is_none() {
            body = body.child(
                kit::field(
                    "wizard/server",
                    &opt.server,
                    "rtmps://host/app",
                    |s, value| {
                        s.wizard.optimize.server = value;
                        s.wizard.optimize.speed = None;
                    },
                )
                .label("URL del servidor de retransmissió"),
            );
        }
    } else if s
        .session
        .setup
        .as_ref()
        .is_some_and(|setup| setup.stream.is_some())
    {
        body = body.child(kit::label(format!(
            "{} · Configurat a l’ordinador de gravació",
            service_name(opt.service)
        )));
    } else {
        return body.child(note(
            "Primer configura un servei de retransmissió a l’ordinador de gravació.",
        ));
    }
    let mut line = row().gap(12.).center_y().child(available(
        kit::button("wizard/test", "Prova la pujada", test_upload),
        ready(s),
    ));
    if let Some(speed) = &opt.speed {
        line = line.child(speed_line(speed).grow(1.).min_w(0.));
    } else {
        line = line.child(
            note(match opt.service {
                StreamService::Custom => "Només Prova la pujada envia vídeo a un servidor personalitzat.",
                StreamService::Twitch => {
                    "L’optimització pot provar la pujada en el mode de prova d’amplada de banda de Twitch."
                }
                _ => "Aquest servei no té mode de prova. Litscast farà servir un bitrate conservador.",
            })
            .grow(1.)
            .min_w(0.),
        );
    }
    body.child(line)
}

fn screen_picker(s: &App) -> Option<El> {
    if engine::os() != EngineOs::Linux || !engine::is_local() {
        return None;
    }
    let setup = s.session.setup.as_ref()?;
    let screen = setup
        .sources
        .iter()
        .find(|src| matches!(src.kind, SourceKind::Display(_) | SourceKind::Window(_)))?;
    let source = screen.id.clone();
    let mut line = row().gap(12.).center_y();
    if let Some(picked) = &s.wizard.optimize.picked {
        let text = if picked.width > 0 && picked.height > 0 {
            format!("Compartint {}×{}", picked.width, picked.height)
        } else {
            "Pantalla seleccionada".into()
        };
        line = line.child(kit::label(text).grow(1.));
    } else {
        line = line.child(note("Tria què vols compartir abans de provar la captura de pantalla.").grow(1.));
    }
    Some(line.child(available(
        kit::button("wizard/pick-screen", "Tria una pantalla…", move |s| {
            let pick = ScreenPickParams {
                source: source.clone(),
            };
            separate_call(
                s,
                "Esperant una pantalla…",
                Method::ScreenPick(pick),
                |s, picked: ScreenPicked| {
                    s.wizard.optimize.picked = Some(picked);
                    s.refresh_status();
                },
            );
        }),
        !in_use(s),
    )))
}

pub(super) fn goal(s: &App) -> (El, El) {
    let opt = &s.wizard.optimize;
    let mut body = col()
        .gap(10.)
        .child(heading("Què vols fer?"))
        .children(screen_picker(s));
    let goals = [
        (
            Goal::Recording,
            "Grava",
            "Prioritza la qualitat i els fitxers separats per font.",
        ),
        (
            Goal::Streaming,
            "Retransmet",
            "Fa servir la teva velocitat de pujada per triar un bitrate i una resolució.",
        ),
        (
            Goal::Both,
            "Grava i retransmet",
            "Mantén fitxers separats per font mentre retransmets.",
        ),
    ];
    body = body.child(col().gap(2.).role("radiogroup").label("Objectiu").children(
        goals.into_iter().map(|(goal, name, detail)| {
            choice(
                format!("wizard/goal/{}", goal.id()),
                name,
                detail,
                opt.goal == goal,
                move |s| {
                    s.wizard.optimize.goal = goal;
                    s.wizard.error.clear();
                },
            )
        }),
    ));
    if opt.goal.streams() {
        body = body.child(stream_options(s));
    }
    if in_use(s) {
        body = body.child(note(
            "Atura la gravació i la retransmissió abans d’executar la prova.",
        ));
    } else if !opt.ready {
        body = body.child(note("Carregant la teva configuració…"));
    }
    if !s.wizard.notes.is_empty() {
        let label = if opt.details {
            "Amaga les notes de la configuració"
        } else {
            "Mostra les notes de la configuració"
        };
        body = body.child(kit::quiet("wizard/notes", label, |s| {
            s.wizard.optimize.details ^= true
        }));
        if opt.details {
            body = body.children(s.wizard.notes.iter().map(note));
        }
    }
    let footer = row()
        .w_full()
        .gap(8.)
        .center_y()
        .child(kit::quiet("wizard/goal-access", "Permisos…", |s| {
            access::open(s, access::From::Goal)
        }))
        .child(el().grow(1.))
        .child(kit::button("wizard/skip", "Omet", App::close_dialog))
        .child(available(
            kit::primary("wizard/optimize", "Optimitza", benchmark),
            ready(s),
        ));
    (body, footer)
}

fn change_value(path: &str, value: Option<&Value>) -> String {
    match value {
        None | Some(Value::Null) => "—".into(),
        Some(Value::Bool(on)) => if *on { "Activat" } else { "Desactivat" }.into(),
        Some(Value::Number(n)) if path.ends_with("video_bitrate_kbps") => {
            mbps(n.as_u64().unwrap_or_default() as u32)
        }
        Some(Value::Number(n)) if path == "canvas.fps" => format!("{n} fps"),
        Some(Value::Number(n)) => n.to_string(),
        Some(Value::String(_)) if path.ends_with(".server") => "Configurat".into(),
        Some(Value::String(text)) => match text.as_str() {
            "hevc" => "HEVC".into(),
            "h264" => "H.264".into(),
            "youtube" => "YouTube".into(),
            other => other.replace('_', " "),
        },
        Some(Value::Array(items)) => items
            .iter()
            .filter_map(Value::as_str)
            .collect::<Vec<_>>()
            .join(", "),
        Some(Value::Object(item)) => {
            let service = item
                .get("service")
                .and_then(Value::as_str)
                .and_then(|id| StreamService::from_id(id).ok());
            let mut label = service.map_or("Configurat", service_name).to_string();
            if let Some(kbps) = item.get("video_bitrate_kbps").and_then(Value::as_u64) {
                label.push_str(&format!(" · {}", mbps(kbps as u32)));
            }
            label
        }
    }
}

fn change(d: &Difference) -> El {
    let name = match d.path.as_str() {
        "canvas.fps" => "Freqüència de fotogrames",
        "recording.program.enabled" => "Fitxer del programa",
        "recording.program.encoder.codec" => "Còdec del programa",
        "recording.program.encoder.quality" => "Qualitat del programa",
        "recording.program.encoder.bit_depth" => "Profunditat de bits del programa",
        "recording.program.width" => "Amplada del programa",
        "recording.program.height" => "Alçada del programa",
        "recording.iso.enabled" => "ISO files",
        "recording.iso.sources" => "Fonts ISO",
        "recording.iso.encoder.codec" => "Còdec ISO",
        "recording.iso.encoder.quality" => "Qualitat ISO",
        "recording.iso.encoder.bit_depth" => "Profunditat de bits ISO",
        "stream" => "Retransmet",
        "stream.service" => "Servei",
        "stream.server" => "Servidor",
        "stream.video_bitrate_kbps" => "Bitrate de la retransmissió",
        "stream.width" => "Amplada de la retransmissió",
        "stream.height" => "Alçada de la retransmissió",
        path => path,
    };
    let before = change_value(&d.path, d.from.as_ref());
    let after = change_value(&d.path, d.to.as_ref());
    row()
        .center_y()
        .gap(8.)
        .px(10.)
        .py(6.)
        .fill(kit::inset())
        .child(kit::label(name).w(156.).wrap_anywhere())
        .child(note(before).grow(1.).min_w(0.))
        .child(kit::muted("→"))
        .child(
            kit::label(after)
                .grow(1.)
                .min_w(0.)
                .wrap_anywhere()
                .color(kit::accent()),
        )
}

pub(super) fn summary(s: &App) -> (El, El) {
    let back = kit::button("wizard/review-back", "Enrere", |s| go(s, Page::Goal));
    let opt = &s.wizard.optimize;
    let Some(result) = &opt.result else {
        return (note("Sense resultat de la prova."), back);
    };
    let tuning = &result.tuning;
    let mut verdict = match tuning.capacity {
        Some(Capacity::Fits) => "Els codificadors tenen marge de sobres.",
        Some(Capacity::NoMargin) => "Els codificadors segueixen el ritme amb poc marge.",
        Some(Capacity::CannotKeepUp) => "La configuració original era massa exigent.",
        None => "Sense estimació de capacitat.",
    }
    .to_string();
    if tuning.realtime_factor > 0. {
        verdict.push_str(&format!(" {:.1}× real time.", tuning.realtime_factor));
    }
    let mut body = col()
        .gap(10.)
        .child(heading(&result.summary))
        .child(note(verdict));
    if let Some(recommendation) = &tuning.recommendation {
        body = body.child(note(recommendation));
    }
    if result.goal.streams()
        && let Some(speed) = &opt.speed
    {
        body = body.child(speed_line(speed));
    }
    let stale = s.session.revision != opt.revision || s.session.editing();
    let ok = if stale {
        body = body.child(note("La configuració ha canviat. Torna enrere i optimitza de nou."));
        kit::button("wizard/discard", "Tanca", App::close_dialog)
    } else if result.differences.is_empty() {
        body = body.child(note("La teva configuració ja coincideix amb la recomanació."));
        kit::primary("wizard/done", "Fet", App::close_dialog)
    } else {
        if in_use(s) {
            body = body.child(note(
                "Atura la gravació i la retransmissió per aplicar aquesta configuració.",
            ));
        }
        body = body.child(
            col()
                .gap(1.)
                .children(result.differences.iter().map(change)),
        );
        available(
            kit::primary("wizard/apply", "Aplica la configuració", apply),
            ready(s),
        )
    };
    body = body.children(
        result
            .notes
            .iter()
            .filter(|n| Some(*n) != opt.speed.as_ref().and_then(|t| t.reason.as_ref()))
            .map(note),
    );
    (body, actions(back, ok))
}
