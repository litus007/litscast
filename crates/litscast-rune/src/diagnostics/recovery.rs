//! The daemon repairs interrupted takes while it holds the recording
//! directory lease. Read its published evidence, never open or rewrite media.

use std::collections::HashSet;
use std::path::PathBuf;

use litscast_protocol::api::Status;
use litscast_protocol::manifest::{
    AudioStop, InterruptedRecording, VideoIncident, VideoRecovery, VideoRecoveryScope,
    VideoRecoveryState,
};
use rune::{El, col};
use serde_json::Value;

use super::{App, RECOVERY, catalan, clean, kit, location, pair, problem, section, source_name};

#[derive(Default)]
pub(super) struct Notices {
    takes: HashSet<PathBuf>,
    launches: HashSet<String>,
    session: Option<String>,
    ended: HashSet<u64>,
}

fn abnormal(status: &Status) -> impl Iterator<Item = &str> {
    status
        .diagnostics
        .iter()
        .filter_map(|d| d["previous_abnormal"].as_array())
        .flatten()
        .filter_map(|run| run["launch"].as_str())
}

/// Called after applying engine status. Show each launch, take and early
/// stop once per window; an early stop's incident id is local to a session.
pub fn status_changed(s: &mut App) {
    let Some(status) = s.session.status.as_ref() else {
        return;
    };
    let notices = &mut s.diagnostics.notices;
    let new_take = status
        .interrupted
        .iter()
        .filter(|take| {
            take.newly_detected
                && !notices.takes.contains(&take.manifest)
                && notices.takes.insert(take.manifest.clone())
        })
        .count();
    let crashes = abnormal(status)
        .filter(|launch| {
            !notices.launches.contains(*launch) && notices.launches.insert((*launch).to_owned())
        })
        .count();
    // The transport epoch changes on pause, resume and split as well;
    // none of those makes an existing incident new.
    if status.live.is_none() && status.session.is_none() {
        notices.session = None;
        notices.ended.clear();
    } else if let Some(id) = &status.session
        && notices.session.as_ref() != Some(id)
        && notices.session.replace(id.clone()).is_some()
    {
        notices.ended.clear();
    }
    let stopped = status
        .live
        .as_ref()
        .and_then(|live| live.video_recovery.as_ref())
        .into_iter()
        .flat_map(|recovery| &recovery.incidents)
        .filter(|i| {
            i.state == VideoRecoveryState::EndedEarly && notices.ended.insert(i.incident_id)
        })
        .collect::<Vec<_>>();
    if s.dialog == RECOVERY {
        return;
    }
    let message = if !stopped.is_empty() {
        Some(
            stopped
                .into_iter()
                .map(|i| incident_label(s, i))
                .collect::<Vec<_>>()
                .join("; "),
        )
    } else if new_take > 0 {
        Some(format!(
            "{new_take} presa interrompuda{} trobada",
            if new_take == 1 { "" } else { "s" }
        ))
    } else if crashes > 0 && !status.interrupted.iter().any(|t| t.newly_detected) {
        Some("El motor es va aturar inesperadament l’última vegada".into())
    } else {
        None
    };
    if let Some(message) = message {
        s.toast(format!("{message}. Vegeu Diagnòstics › Recuperació."));
    }
}

fn incident_label(s: &App, incident: &VideoIncident) -> String {
    let id = &incident.owner_id;
    let name = source_name(s, id);
    let owner = match incident.scope {
        VideoRecoveryScope::Source => format!("Font «{name}»"),
        VideoRecoveryScope::Output if id == litscast_protocol::PROGRAM => "Fitxer del programa".into(),
        VideoRecoveryScope::Output => format!("Fitxer {name}"),
        VideoRecoveryScope::Unknown => name,
    };
    let state = match incident.state {
        VideoRecoveryState::Interrupted => "interrompuda",
        VideoRecoveryState::Recovering => "recuperant",
        VideoRecoveryState::Resumed => "repesa",
        VideoRecoveryState::EndedEarly => "ha acabat abans d’hora",
        VideoRecoveryState::Stopped => "s’ha aturat durant la recuperació",
        VideoRecoveryState::Unknown => "estat desconegut",
    };
    let mut label = format!("{owner}: {state}");
    if incident.fps > 0 {
        let at = incident.first_lost_slot as f64 / f64::from(incident.fps);
        label.push_str(&format!(" · forat a {at:.2} s"));
    }
    label
}

fn incidents(s: &App, mut body: El, recovery: Option<&VideoRecovery>) -> El {
    let Some(recovery) = recovery else {
        return body;
    };
    if recovery.history_limited {
        body = body.child(kit::muted(
            "Només hi ha una part de l’historial d’interrupcions.",
        ));
    }
    for incident in &recovery.incidents {
        let line = kit::label(incident_label(s, incident)).wrap_anywhere();
        let color = match incident.state {
            VideoRecoveryState::Resumed => kit::ink(),
            VideoRecoveryState::EndedEarly | VideoRecoveryState::Stopped => kit::danger_color(),
            _ => kit::accent(),
        };
        body = body.child(line.color(color)).child(
            kit::muted(clean(&incident.reason))
                .wrap_anywhere()
                .selectable(true),
        );
    }
    body
}

fn audio_stops(s: &App, stops: &[AudioStop]) -> impl Iterator<Item = El> {
    stops.iter().map(move |stop| {
        let name = source_name(s, &stop.source);
        let resumed = stop
            .resumed_seconds
            .map_or(String::new(), |at| format!(", reprès a {at:.2} s"));
        kit::muted(format!(
            "{name} s’ha aturat a {:.2} s{resumed}: {}",
            stop.time_seconds,
            clean(&stop.reason)
        ))
        .wrap_anywhere()
    })
}

fn take(s: &App, index: usize, take: &InterruptedRecording) -> El {
    let recording = &take.recording;
    let kept = recording
        .files
        .iter()
        .filter(|f| f.duration_seconds.is_some_and(|d| d > 0.0))
        .count();
    let when = recording.started_at.replace('T', " ");
    let title = if take.newly_detected {
        "Interrupció detectada de nou"
    } else {
        "Presa interrompuda"
    };
    let mut body = section(format!("{title} · {when}"))
        .child(kit::muted(format!(
            "Mitjans verificats en {kept} de {}",
            catalan::count(recording.files.len(), "fitxer", "fitxers")
        )))
        .child(location(
            format!("diagnostics/manifest/{index}"),
            &take.manifest,
        ));
    let mut files = recording.files.iter().collect::<Vec<_>>();
    files.sort_by_key(|f| f.source != litscast_protocol::PROGRAM);
    for file in files {
        let mut saved = match file.duration_seconds {
            Some(seconds) if seconds > 0.0 => format!("{seconds:.3} s conservats"),
            Some(0.0) => "Cap mitjà recuperat".into(),
            _ => "Durada desconeguda".into(),
        };
        if let Some(frames) = file.frames {
            saved.push_str(&format!(
                " · {}",
                catalan::count(frames as usize, "fotograma", "fotogrames")
            ));
        }
        let mut output = col()
            .w_full()
            .gap(4.0)
            .padding(8.0)
            .fill(kit::panel())
            .child(pair(source_name(s, &file.source), saved))
            .child(kit::muted(&file.path).wrap_anywhere().selectable(true))
            .children(audio_stops(s, &file.audio_stops));
        if let Some(error) = file
            .part
            .as_ref()
            .and_then(|part| part.finish_error.as_deref())
        {
            output = output.child(problem(clean(error)));
        }
        body = body.child(output);
    }
    if let Some(pause) = recording.pauses.last().filter(|p| p.end_seconds.is_none()) {
        // Neither the cut point nor the accepted frame count proves a flush.
        body = body.child(pair(
            "En pausa en el moment de la interrupció",
            pause.recoverable_seconds_at_pause.map_or_else(
                || "Hora de confirmació desconeguda".into(),
                |time| format!("Totes les pistes confirmades fins a {time:.3} s"),
            ),
        ));
    }
    incidents(s, body, recording.video_recovery.as_ref()).children(
        recording
            .errors
            .iter()
            .map(|error| kit::muted(clean(error)).wrap_anywhere().selectable(true)),
    )
}

pub(super) fn view(s: &App) -> (El, El) {
    let refresh = kit::button(
        "diagnostics/recovery/refresh",
        "Actualitza",
        App::refresh_status,
    );
    let Some(status) = &s.session.status else {
        let text = if s.connected() {
            "Llegint l’estat de la gravació…"
        } else {
            "Connecta amb el motor per comprovar la recuperació."
        };
        return (kit::muted(text), refresh);
    };
    let mut body = col().gap(16.0);
    if !s.connected() {
        body = body.child(problem("Motor desconnectat. Es mostra l’última lectura."));
    }
    if let Some(pending) = status
        .diagnostics
        .as_ref()
        .and_then(|d| d["metadata_pending"].as_array())
        .filter(|rows| !rows.is_empty())
    {
        body = body.child(
            section("Esperant per desar les metadades de la presa").children(
                pending
                    .iter()
                    .filter_map(Value::as_str)
                    .map(|text| problem(clean(text))),
            ),
        );
    }
    if let Some(live) = &status.live {
        let mut now = section("Presa actual · confirmada al disc");
        for file in &live.files {
            let value = file.committed_seconds.map_or_else(
                || "No informat per aquest escriptor".into(),
                |at| format!("{at:.3} s"),
            );
            now = now.child(pair(source_name(s, &file.source), value));
        }
        body = body.child(incidents(s, now, live.video_recovery.as_ref()));
    }
    if abnormal(status).next().is_some() && !status.interrupted.iter().any(|t| t.newly_detected) {
        body = body.child(
            kit::label("El motor es va aturar inesperadament. No s’ha informat de cap presa interrompuda nova.")
                .wrap_anywhere(),
        );
    } else if status.interrupted.is_empty() {
        body = body.child(kit::empty_state_tone(
            "check",
            "No hi ha preses interrompudes informades",
            "Si una gravació s'interromp, aquí podràs recuperar-la.",
            kit::onair(),
        ));
    }
    body = body.children(
        status
            .interrupted
            .iter()
            .enumerate()
            .map(|(index, entry)| take(s, index, entry)),
    );
    if let Some(last) = &status.last {
        let mut previous = section(format!(
            "Última gravació acabada · {:.2} s",
            last.duration_seconds
        ))
        .child(location("diagnostics/last/manifest".into(), &last.manifest));
        for file in &last.files {
            let name = source_name(s, &file.source);
            previous = previous
                .child(pair(
                    format!("Presa {} · {name}", file.take),
                    format!(
                        "{:.2} s · {} · {} perduts · {}",
                        file.duration_seconds,
                        catalan::count(file.frames as usize, "fotograma", "fotogrames"),
                        file.dropped_frames,
                        catalan::count(
                            file.audio_dropouts as usize,
                            "tall d’àudio",
                            "talls d’àudio"
                        )
                    ),
                ))
                .children(audio_stops(s, &file.audio_stops));
        }
        body = body.child(incidents(s, previous, last.video_recovery.as_ref()));
    }
    (body, refresh)
}
