//! A local error detail can be opened without collecting logs or making a
//! report. Log entries never render the request, response, or field map.

use litscast_protocol::api::Method;
use litscast_protocol::diagnostics::{Logs, LogsParams};
use rune::{El, col};
use serde_json::Value;

use super::{App, call, clean, detail, kit, problem, section, source_name};

#[derive(Default)]
pub(super) struct State {
    loading: bool,
    log: Option<Result<Vec<Entry>, String>>,
}

struct Entry {
    heading: String,
    message: String,
    warning: bool,
}

fn entry(record: &Value) -> Entry {
    let time = record["time"].as_str().unwrap_or_default();
    let component = record["component"].as_str().unwrap_or("Motor");
    let message = record["message"].as_str().unwrap_or_default();
    let fields = &record["fields"];
    let reason = [
        &fields["response"]["error"]["message"],
        &fields["error"],
        &fields["message"],
        &fields["status"]["error"],
        &fields["report"]["errors"][0],
        &fields["stream"]["last_error"],
        &fields["reason"],
        &fields["detail"],
    ]
    .into_iter()
    .find_map(Value::as_str)
    .filter(|text| *text != message);
    let message = match reason {
        Some(reason) => format!("{message}\n{reason}"),
        None => message.to_owned(),
    };
    Entry {
        heading: clean(&format!("{time} · {component}")),
        message: clean(&message),
        warning: record["level"] == "warn",
    }
}

fn load(s: &mut App) {
    let state = &mut s.diagnostics.errors;
    if state.loading {
        return;
    }
    state.loading = true;
    s.refresh_status();
    let params = LogsParams {
        level: Some("warn".into()),
        limit: Some(40),
        ..Default::default()
    };
    call(s, Method::Logs(params), |s, reply: Result<Logs, _>| {
        let state = &mut s.diagnostics.errors;
        state.loading = false;
        state.log = Some(reply.map(|logs| logs.records.iter().rev().map(entry).collect()));
    });
}

fn messages(s: &App) -> Vec<El> {
    let session = &s.session;
    let mut rows = Vec::new();
    let mut add = |name: &str, message: &str| {
        if !message.trim().is_empty() {
            rows.push(section(name).child(detail(clean(message))));
        }
    };
    add("Detalls de l’error", &s.arg);
    add("Connexió", &session.link_error);
    if let Some(why) = &session.last_refusal {
        add("Última edició", why);
    }
    if let Some(status) = &session.status {
        if let Some(file) = &status.setup_file {
            if let Some(error) = &file.load_error {
                add("Carregant la configuració", &error.describe(&file.path));
            }
            if let Some(error) = &file.save_error {
                add("Desant la configuració", error);
            }
        }
        if let Some(error) = &status.last_error {
            add("Gravació", error);
        }
        if let Some(warning) = &status.load_warning {
            add("Càrrega del sistema", &warning.message);
        }
        if let Some(engine) = &status.engine {
            for error in &engine.worker_errors {
                add("Motor", error);
            }
        }
        if let Some(last) = &status.last {
            for message in last.errors.iter().chain(&last.warnings) {
                add("Última gravació acabada", message);
            }
        }
        if let Some(message) = status
            .diagnostics
            .as_ref()
            .and_then(|d| d["init_error"].as_str())
        {
            add("Registre", message);
        }
    }
    for source in session.running.values() {
        for reason in source.error.iter().chain(&source.warning) {
            add(&source_name(s, &source.source), reason);
        }
    }
    for stream in session.streams.iter().chain(&session.vertical_streams) {
        if let Some(error) = &stream.last_error {
            add(&format!("Retransmissió · {}", stream.id), error);
        }
    }
    if let Some(error) = session
        .replay
        .as_ref()
        .and_then(|r| r.last_error.as_deref())
    {
        add("Búfer de repetició", error);
    }
    if let Some(error) = session.vcam.as_ref().and_then(|c| c.last_error.as_deref()) {
        add("Càmera virtual", error);
    }
    rows
}

pub(super) fn view(s: &App) -> (El, El) {
    let state = &s.diagnostics.errors;
    let items = messages(s);
    let mut body = col().gap(16.0);
    if items.is_empty() {
        body = body.child(if s.connected() {
            kit::empty_state_tone(
                "check",
                "Cap error actual",
                "Tot el que el motor vigila està en ordre.",
                kit::onair(),
            )
        } else {
            kit::empty_state_tone(
                "plug",
                "Motor desconnectat",
                "Quan el motor torni, els errors es mostraran aquí.",
                kit::danger_color(),
            )
        });
    } else {
        body = body.children(items);
    }
    if let Some(log) = &state.log {
        let mut history = section("Avisos i errors recents");
        match log {
            Err(why) => history = history.child(problem(format!("No s’ha pogut llegir el registre: {why}"))),
            Ok(records) if records.is_empty() => {
                history = history.child(kit::empty_state(
                    "history",
                    "Cap entrada del registre coincideix",
                    "Prova amb un altre filtre o actualitza el registre.",
                ))
            }
            Ok(records) => {
                for entry in records {
                    let (label, color) = if entry.warning {
                        ("Avís", kit::accent())
                    } else {
                        ("Error", kit::danger_color())
                    };
                    history = history.child(
                        col()
                            .w_full()
                            .gap(4.0)
                            .padding(8.0)
                            .fill(kit::panel())
                            .child(
                                kit::muted(format!("{label} · {}", entry.heading))
                                    .color(color)
                                    .wrap_anywhere(),
                            )
                            .child(detail(&entry.message)),
                    );
                }
            }
        }
        body = body.child(history);
    }
    let button = if state.loading {
        kit::muted("Llegint el registre…")
    } else {
        let label = if state.log.is_some() {
            "Actualitza el registre"
        } else {
            "Carrega el registre"
        };
        kit::button("diagnostics/log", label, load)
    };
    (body, button)
}
