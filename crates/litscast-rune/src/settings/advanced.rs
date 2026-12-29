//! What hardly anyone changes.
use litscast_protocol::api::Method;
use litscast_protocol::hello::EngineOs;
use litscast_protocol::{CanvasId, PanLaw};
use rune::{El, row};

use super::rows::{Field, bands, button, choices, optional, setting, toggle, units};
use super::{App, Draft, Group, at, band, edit, engine, kit, model, stream};

pub(super) fn groups(s: &App, d: &Draft) -> Vec<Group> {
    let mut groups = vec![file_names(d)];
    groups.extend(reconnects(d));
    groups.push(quality(s, d));
    groups.push(balance(d));
    if engine::os() == EngineOs::Macos {
        groups.push(calibration(s));
    }
    if engine::is_local() {
        groups.push(developer(d));
    }
    groups
}

fn file_names(d: &Draft) -> Group {
    let recording = &d.setup.recording;
    let program = kit::field(
        "settings/file-name",
        &recording.program.filename,
        "Nom del fitxer",
        |s, text| edit(s, |d| d.setup.recording.program.filename = text),
    )
    .label("Nom del fitxer");
    let iso = kit::field(
        "settings/iso-file-name",
        &recording.iso.filename,
        "Nom del fitxer ISO",
        |s, text| edit(s, |d| d.setup.recording.iso.filename = text),
    )
    .label("Nom del fitxer ISO");
    Group::new(
        "Gravació",
        [
            at("advanced/file-name", setting("Nom del fitxer", program)),
            at("advanced/iso-file-name", setting("Nom del fitxer ISO", iso)),
        ],
    )
    .hint("{date}, {time} i, per als fitxers ISO, {source} o {SOURCE} es substitueixen.")
}

/// Each canvas reconnects its own streams.
fn reconnects(d: &Draft) -> Vec<Group> {
    let canvases: Vec<_> = d
        .setup
        .canvas_ids()
        .into_iter()
        .filter(|&canvas| d.setup.stream_of(canvas).is_some())
        .collect();
    if canvases.is_empty() {
        let none = band().child(kit::muted("Primer configura una retransmissió."));
        return vec![Group::new("Retransmissió", [at("reconnect", none)])];
    }
    canvases
        .iter()
        .map(|&canvas| {
            let title = if canvases.len() == 1 {
                "Retransmissió".to_owned()
            } else {
                format!("Retransmissió · {}", model::canvas_label(&d.setup, canvas))
            };
            reconnect(d, canvas, title)
        })
        .collect()
}

fn reconnect(d: &Draft, canvas: CanvasId, title: String) -> Group {
    let settings = d
        .setup
        .stream_of(canvas)
        .map(|stream| stream.reconnect.clone())
        .unwrap_or_default();
    let key = |name: &str| format!("{name}/{canvas}");
    let automatic = toggle(
        &key("reconnect"),
        "Torna a connectar automàticament",
        settings.enabled,
        move |d, on| {
            if let Some(stream) = stream::of(&mut d.setup, canvas) {
                stream.reconnect.enabled = on;
            }
        },
    );
    let mut group = Group::new(title, [at("reconnect", automatic)]);
    if settings.enabled {
        let delay = key("retry-delay");
        let delay = optional(
            d,
            Field("reconnect/delay", &delay, "Retard entre intents"),
            settings.delay_seconds,
            1..=300,
            move |d, seconds| {
                if let Some(stream) = stream::of(&mut d.setup, canvas) {
                    stream.reconnect.delay_seconds = seconds;
                }
            },
        );
        let retries = key("retries");
        let retries = optional(
            d,
            Field("reconnect/retries", &retries, "Reintents màxims"),
            settings.max_retries,
            0..=1000,
            move |d, retries| {
                if let Some(stream) = stream::of(&mut d.setup, canvas) {
                    stream.reconnect.max_retries = retries;
                }
            },
        );
        group.push(at(
            "reconnect/delay",
            setting("Retard entre intents", units(delay, "s")),
        ));
        group.push(at("reconnect/retries", setting("Reintents màxims", retries)));
    }
    group
}

fn quality(s: &App, d: &Draft) -> Group {
    let g = &d.setup.governor;
    let mut rows = vec![toggle(
        "governor",
        "Ajusta automàticament sota càrrega",
        g.enabled,
        |d, on| d.setup.governor.enabled = on,
    )];
    let pin = |name: &str, path: String| {
        let key = format!("pin/{path}");
        toggle(&key, name, g.pinned(&path), move |d, on| {
            let pins = &mut d.setup.governor.pins;
            pins.retain(|p| p != &path);
            if on {
                pins.push(path.clone());
            }
        })
    };
    if g.enabled {
        rows.push(pin("Mantén l’actualització de la previsualització", "preview.fps".into()));
        if !d.setup.extra_canvas_ids().is_empty() {
            rows.push(pin("Mantén les freqüències dels llenços addicionals", "vertical.fps".into()));
        }
        if d.setup.stream.is_some() {
            rows.push(pin(
                "Mantén el bitrate de la retransmissió",
                "stream.video_bitrate_kbps".into(),
            ));
        }
        rows.push(toggle(
            "thin",
            "Permet l’aprimament de fotogrames ISO",
            g.allow_iso_thinning,
            |d, on| d.setup.governor.allow_iso_thinning = on,
        ));
        if g.allow_iso_thinning {
            rows.push(pin("Mantén totes les freqüències ISO", "recording.iso.fps".into()));
            if d.setup.recording.iso.enabled && !g.pinned("recording.iso.fps") {
                for id in &d.setup.recording.iso.sources {
                    if let Some(source) = d.setup.source(id) {
                        rows.push(pin(
                            &format!("Mantén la freqüència de {}", model::source_name(source)),
                            format!("recording.iso.sources.{id}.fps"),
                        ));
                    }
                }
            }
        }
    }
    let mut group = Group::new("Qualitat automàtica", [at("quality", bands(rows))]);
    if g.enabled {
        group = group.hint(
            "L’aprimament salta fotogrames als fitxers ISO. Els fotogrames saltats no es poden recuperar.",
        );
        if let Some(now) = s
            .session
            .status
            .as_ref()
            .and_then(|x| x.governor.as_ref())
            .filter(|x| !x.reason.is_empty())
        {
            group = group.hint(format!("Ara: {}", now.reason));
            if let Some(cause) = now.bottleneck.as_deref() {
                group = group.hint(format!("Consum detectat: {}", cause_ca(cause)));
            }
            let now_ms = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0, |d| d.as_millis() as u64);
            for action in now.history.iter().rev().take(4) {
                let age = now_ms.saturating_sub(action.at_unix_ms) / 1000;
                let when = if age < 60 {
                    format!("fa {age} s")
                } else if age < 3600 {
                    format!("fa {} min", age / 60)
                } else {
                    format!("fa {} h", age / 3600)
                };
                group = group.hint(format!("{when}: {}", action.reason));
            }
        }
    }
    group
}

/// Nom del consum en català, a partir del motiu del governador.
fn cause_ca(cause: &str) -> String {
    match cause {
        "CPU" => "CPU".into(),
        "CPU (software ProRes)" => "CPU (ProRes per programari)".into(),
        "GPU" => "GPU".into(),
        "encoder" => "codificador de vídeo".into(),
        "upload" => "pujada de xarxa".into(),
        "disk" => "disc".into(),
        "thermal" => "temperatura de l’ordinador".into(),
        "memory" => "memòria".into(),
        "frame budget" => "pressió de fotogrames".into(),
        "output" => "sortida de vídeo".into(),
        "software renderer" => "dibuix per programari".into(),
        other => other.into(),
    }
}

fn balance(d: &Draft) -> Group {
    let law = d.setup.audio.pan_law;
    let laws = choices(
        "pan",
        Some(law),
        [
            (PanLaw::Sine, "Sinusoïdal"),
            (PanLaw::Square, "Potència constant"),
            (PanLaw::Linear, "Lineal"),
        ],
        |d, value| d.setup.audio.pan_law = value,
    );
    Group::new(
        "Àudio",
        [at("advanced/balance", setting("Llei d’equilibri", laws))],
    )
    .hint(match law {
        PanLaw::Sine => "A mig equilibri, el costat més fluix baixa 5,3 dB.",
        PanLaw::Square => "A mig equilibri, el costat més fluix baixa 3 dB.",
        PanLaw::Linear => "A mig equilibri, el costat més fluix baixa 6 dB.",
    })
}

fn calibration(s: &App) -> Group {
    let profile = s
        .session
        .status
        .as_ref()
        .and_then(|x| x.machine_profile.as_ref());
    let running = profile.is_some_and(|x| x.running);
    let result = kit::muted(profile.map_or("Sense calibrar", |p| p.summary.as_str()))
        .wrap_anywhere()
        .shrink();
    let start = engine::is_local().then(|| -> El {
        let label = if running { "Cancel·la" } else { "Calibra" };
        button("settings/calibrate", label, move |s| {
            s.send(if running {
                Method::MachineCancel
            } else {
                Method::MachineCalibrate
            });
        })
        .shrink_by(0.0)
    });
    let row = row()
        .min_w(0.0)
        .shrink()
        .center_y()
        .gap(10.0)
        .child(result)
        .children(start);
    Group::new(
        "Perfil de la màquina",
        [at("advanced/calibration", setting("Calibratge", row))],
    )
}

fn developer(d: &Draft) -> Group {
    let dev = d.setup.developer;
    let mut rows = vec![toggle(
        "developer",
        "Mode de desenvolupament",
        dev.enabled,
        |d, on| d.setup.developer.enabled = on,
    )];
    if dev.enabled {
        let hours = [dev.auto_off_hours, d.base.developer.auto_off_hours]
            .into_iter()
            .find(|h| *h > 0)
            .unwrap_or(litscast_protocol::developer::DEFAULT_AUTO_OFF_HOURS);
        let unit = if hours == 1 { "hour" } else { "hours" };
        rows.push(toggle(
            "auto-off",
            format!("Apaga’s després de {hours} {unit}"),
            dev.auto_off_hours > 0,
            move |d, on| d.setup.developer.auto_off_hours = if on { hours } else { 0 },
        ));
    }
    Group::new("Desenvolupament", [at("developer", bands(rows))])
        .hint("Registra les crides del motor, els missatges de depuració i el temps dels fotogrames en aquest ordinador.")
}
