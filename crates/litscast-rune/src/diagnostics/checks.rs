//! Full doctor runs on entry or Refresh, never on frame or status updates:
//! it can test-write in the recording folder and open a hardware encoder.

use std::collections::{BTreeMap, HashSet};
use std::fmt::Write;

use litscast_diagnostics::redact::Redactor;
use litscast_protocol::api::{Check, CheckStatus, Doctor, DoctorParams, Method};
use rune::{El, Tx, col, row};

use super::{App, call, catalan, clean, detail, kit, model, pair, problem, section, source_name};

#[derive(Default)]
pub(super) struct State {
    doctor: Option<Doctor>,
    busy: bool,
    error: Option<String>,
    expanded: HashSet<usize>,
    copy_note: Option<&'static str>,
}

impl State {
    pub(super) fn needs_check(&self) -> bool {
        self.doctor.is_none() && !self.busy
    }
}

pub(super) fn refresh(s: &mut App) {
    super::ensure_devices(s);
    if s.diagnostics.checks.busy {
        return;
    }
    s.diagnostics.checks = State {
        busy: true,
        ..Default::default()
    };
    s.refresh_status();
    let params = DoctorParams {
        setup: None,
        folder: None,
    };
    call(
        s,
        Method::Doctor(Box::new(params)),
        |s, reply: Result<Doctor, _>| {
            let state = &mut s.diagnostics.checks;
            state.busy = false;
            match reply {
                Ok(mut doctor) => {
                    for check in &mut doctor.checks {
                        check.detail = clean(&check.detail);
                        check.fix = check.fix.as_deref().map(clean);
                    }
                    state.doctor = Some(doctor);
                }
                Err(error) => state.error = Some(error),
            }
        },
    );
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Group {
    Capture,
    Encoding,
    Audio,
    Disk,
    Engine,
}

impl Group {
    fn title(self) -> &'static str {
        match self {
            Self::Capture => "Captura",
            Self::Encoding => "Codificació",
            Self::Audio => "Àudio",
            Self::Disk => "Disc",
            Self::Engine => "Motor",
        }
    }

    fn of(s: &App, name: &str) -> Self {
        if let Some(id) = name.strip_prefix("source: ") {
            let audio = s
                .session
                .setup
                .as_deref()
                .and_then(|setup| model::find_source(setup, id))
                .is_some_and(|source| !source.kind.has_video());
            return if audio { Self::Audio } else { Self::Capture };
        }
        let name = name.to_ascii_lowercase();
        if name.starts_with("disk: ") || name.starts_with("recordings: ") {
            Self::Disk
        } else if name.contains("encoder")
            || name.starts_with("codec: ")
            || name == "capacitat gràfica per programari"
        {
            Self::Encoding
        } else if name.contains("audio") || name.contains("microphone") || name.contains("pipewire")
        {
            Self::Audio
        } else if name.starts_with("permission: ")
            || matches!(
                name.as_str(),
                "devices"
                    | "portal de compartició de pantalla"
                    | "càmera virtual"
                    | "fonts de navegador"
                    | "accés a carpetes"
                    | "descodificadors multimèdia (gstreamer)"
            )
        {
            Self::Capture
        } else {
            Self::Engine
        }
    }
}

fn severity(status: CheckStatus) -> (&'static str, rune::Color) {
    match status {
        CheckStatus::Ok => ("OK", kit::onair()),
        CheckStatus::Warning => ("Avís", kit::accent()),
        CheckStatus::Problem => ("Problema", kit::danger_color()),
    }
}

fn title(s: &App, name: &str) -> String {
    if let Some(id) = name.strip_prefix("source: ") {
        return format!("Font «{}»", clean(&source_name(s, id)));
    }
    if let Some(id) = name.strip_prefix("live media source: ") {
        return format!("Font multimèdia en directe «{}»", clean(&source_name(s, id)));
    }
    let cleaned = catalan::name(&clean(name));
    let mut chars = cleaned.chars();
    chars
        .next()
        .into_iter()
        .flat_map(char::to_uppercase)
        .chain(chars)
        .collect()
}

fn summary(check: &Check) -> String {
    let ok = check.status == CheckStatus::Ok;
    match check.name.as_str() {
        "setup" if ok => "La configuració és vàlida.".into(),
        "recording metadata publication" if !ok => {
            "El motor està reintentant l’escriptura de metadades d’una presa.".into()
        }
        "recording video recovery" if !ok => {
            "Una presa ha perdut vídeo. Vegeu Recuperació per als fitxers afectats.".into()
        }
        "recording encoder self-test" if check.status == CheckStatus::Warning => {
            "Codificador en ús. Actualitza quan s’aturi la gravació.".into()
        }
        "recording encoder self-test" if check.status == CheckStatus::Problem => {
            "El codificador de gravació no s’ha pogut iniciar.".into()
        }
        name if name.starts_with("permission: ") && ok => "Permès.".into(),
        name if name.starts_with("source: ") && check.detail == "synthetic" => {
            "Integrat.".into()
        }
        name if name.starts_with("recordings: ") => {
            "Aquesta carpeta conté gravacions interrompudes.".into()
        }
        _ => {
            let detail = catalan::text(&check.detail);
            detail
                .split_once(['\n', ';'])
                .map_or(detail.clone(), |(first, _)| first.trim().to_string())
        }
    }
}

fn check_row(s: &App, index: usize, check: &Check) -> El {
    let name = title(s, &check.name);
    let (status, color) = severity(check.status);
    let summary = summary(check);
    let full_detail = catalan::text(&check.detail);
    let mut text = col()
        .grow(1.0)
        .shrink()
        .gap(3.0)
        .child(kit::label(&name).wrap_anywhere())
        .child(kit::muted(summary.as_str()).wrap_anywhere());
    if let Some(fix) = &check.fix {
        text = text.child(
            kit::label(format!("Solució: {}", catalan::text(fix)))
                .wrap_anywhere()
                .selectable(true),
        );
    }
    let mut line = row()
        .w_full()
        .gap(8.0)
        .child(kit::mono(status).w(76.0).color(color))
        .child(text);
    if !check.detail.is_empty() && summary != full_detail {
        let open = s.diagnostics.checks.expanded.contains(&index);
        let label = if open { "Amaga els detalls" } else { "Detalls" };
        line = line.child(
            kit::quiet(format!("diagnostics/check/{index}"), label, move |s| {
                let expanded = &mut s.diagnostics.checks.expanded;
                if !expanded.remove(&index) {
                    expanded.insert(index);
                }
            })
            .label(format!("{label}: {name}"))
            .expanded(open),
        );
        if open {
            return col()
                .gap(8.0)
                .child(line)
                .child(detail(&full_detail).color(kit::dim()));
        }
    }
    line
}

fn readouts(s: &App) -> El {
    let Some(status) = &s.session.status else {
        return kit::muted(if s.connected() {
            "Llegint l’estat del motor…"
        } else {
            "Motor desconnectat."
        });
    };
    let mut values = Vec::new();
    if let Some(build) = &status.daemon {
        values.push(format!("Motor {}", build.version));
    }
    if let Some(cpu) = status.cpu_percent {
        values.push(format!("CPU {cpu:.1}%"));
    }
    if let Some(engine) = &status.engine {
        values.push(format!(
            "{:.1} fps · {} perduts",
            engine.fps, engine.missed_frames
        ));
    }
    if let Some(free) = status.recording_free_bytes {
        values.push(model::gigabytes_free(free));
    }
    let mut body = col().w_full().gap(6.0);
    if !s.connected() {
        body = body.child(problem("Motor desconnectat. Es mostra l’última lectura."));
    }
    if !values.is_empty() {
        body = body.child(detail(values.join("  ·  ")));
    }
    if let Some(live) = &status.live {
        if let Some(disk) = &live.disk {
            body = body.child(pair(
                "Velocitat d’escriptura al disc",
                format!("{:.1} MB/s", disk.write_bytes_per_second / 1e6),
            ));
        }
        for file in &live.files {
            let mut stats = format!(
                "{} · {} perduts · {}",
                catalan::count(file.frames as usize, "fotograma", "fotogrames"),
                file.dropped_frames,
                catalan::count(file.audio_dropouts as usize, "tall d’àudio", "talls d’àudio")
            );
            if let Some(encoder) = &file.encoder {
                stats.push_str(&format!(" · {}", encoder.backend));
            }
            body = body.child(pair(source_name(s, &file.source), stats));
            if let Some(reason) = file.encoder.as_ref().and_then(|e| e.reason.as_deref()) {
                body = body.child(kit::muted(clean(reason)).wrap_anywhere());
            }
        }
    }
    body
}

fn machine(doctor: &Doctor) -> String {
    let m = &doctor.machine;
    format!(
        "{} · {:.0} GB · {} nuclis · {}",
        m.chip, m.memory_gb, m.cores, m.os
    )
}

fn counts(doctor: &Doctor) -> String {
    let count = |status| doctor.checks.iter().filter(|c| c.status == status).count();
    let problems = count(CheckStatus::Problem);
    let warnings = count(CheckStatus::Warning);
    let total = doctor.checks.len();
    match (total, problems, warnings) {
        (0, _, _) => "No s’ha retornat cap comprovació".into(),
        (_, 0, 0) => format!(
            "{}",
            catalan::count(total, "comprovació correcta", "comprovacions correctes")
        ),
        _ => format!(
            "{} · {} · {}",
            catalan::count(problems, "problema", "problemes"),
            catalan::count(warnings, "avís", "avisos"),
            catalan::count(total, "comprovació", "comprovacions")
        ),
    }
}

fn copy_checks(s: &mut App, tx: &mut Tx) {
    let Some(doctor) = &s.diagnostics.checks.doctor else {
        return;
    };
    let devices = serde_json::to_value(&s.session.devices).unwrap_or_default();
    let mut redactor = Redactor::report(true, &devices, Vec::new());
    let mut text = machine(doctor);
    for check in &doctor.checks {
        let name = if check.name.starts_with("source: ") {
            "Font".to_string()
        } else if check.name.starts_with("live media source: ") {
            "Font multimèdia en directe".to_string()
        } else {
            catalan::name(&check.name)
        };
        let _ = write!(
            text,
            "\n{}  {name}: {}",
            severity(check.status).0,
            catalan::text(&check.detail)
        );
        if let Some(fix) = &check.fix {
            let _ = write!(text, "\n    Solució: {}", catalan::text(fix));
        }
    }
    let _ = write!(text, "\n{}", counts(doctor));
    let text = redactor.text(&text);
    if litscast_diagnostics::scan::find(&text).is_some() {
        s.diagnostics.checks.copy_note = Some("Els detalls sensibles han bloquejat la còpia.");
        return;
    }
    tx.copy_then(text, |s: &mut App, result, _| {
        s.diagnostics.checks.copy_note = Some(if result.is_ok() {
            "Copiat"
        } else {
            "Porta-retalls no disponible"
        });
    });
}

pub(super) fn view(s: &App) -> (El, El) {
    let state = &s.diagnostics.checks;
    let mut body = col().gap(16.0).child(readouts(s));
    if state.busy {
        return (body, kit::muted("Comprovant…"));
    }
    let mut actions =
        row()
            .center_y()
            .gap(8.0)
            .child(kit::button("diagnostics/refresh", "Actualitza", refresh));
    if let Some(error) = &state.error {
        body = body.child(problem(format!("No s’han pogut executar les comprovacions: {error}")));
    }
    let Some(doctor) = &state.doctor else {
        return (body, actions);
    };
    body = body.child(section(counts(doctor)).child(kit::muted(machine(doctor)).wrap_anywhere()));
    let mut groups: BTreeMap<Group, Vec<El>> = BTreeMap::new();
    for (index, check) in doctor.checks.iter().enumerate() {
        groups.entry(Group::of(s, &check.name)).or_default().push(
            check_row(s, index, check)
                .w_full()
                .padding(10.0)
                .fill(kit::panel()),
        );
    }
    for (group, rows) in groups {
        body = body.child(
            section(group.title()).child(col().w_full().gap(1.0).fill(kit::line()).children(rows)),
        );
    }
    // Clipboard completion needs the Rune transaction.
    actions = actions.child(
        row()
            .key("diagnostics/copy")
            .role("button")
            .label("Copia les comprovacions")
            .focusable(true)
            .tab_always(true)
            .press_on_return()
            .cursor(rune::Cursor::Pointer)
            .focus_ring(2.0, 1.0, kit::accent())
            .center()
            .h(28.0)
            .px(14.0)
            .radius(6.0)
            .fill(kit::control())
            .hover_fill(kit::hover())
            .press_fill(kit::selected())
            .on_press(copy_checks)
            .child(kit::label("Copia les comprovacions")),
    );
    if let Some(note) = state.copy_note {
        actions = actions.child(kit::muted(note));
    }
    (body, actions)
}
