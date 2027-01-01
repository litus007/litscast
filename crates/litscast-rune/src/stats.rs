//! The statistics dock: live engine, program, recording, stream and replay
//! counters that litscastd already measures, in one place while it runs.

use litscast_protocol::api::{EngineState, Status};
use litscast_protocol::replay::ReplayState;
use litscast_protocol::stream::{StreamState, StreamStatus};
use rune::{Color, El, ScrollSpec, col, row};

use crate::{App, kit};

fn warning() -> Color {
    crate::controls::warning()
}

fn clock(seconds: f64) -> String {
    let s = seconds.max(0.) as u64;
    format!("{:02}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60)
}

fn count(value: u64) -> String {
    let raw = value.to_string();
    let mut out = String::new();
    for (i, digit) in raw.chars().enumerate() {
        if i > 0 && (raw.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(digit);
    }
    out
}

fn rate(kbps: f64) -> String {
    if kbps >= 1000. {
        format!("{:.1} Mb/s", kbps / 1000.)
    } else {
        format!("{kbps:.0} kb/s")
    }
}

fn size(bytes: u64) -> String {
    let gb = bytes as f64 / 1e9;
    if gb >= 10. {
        format!("{gb:.0} GB")
    } else if gb >= 1. {
        format!("{gb:.1} GB")
    } else {
        format!("{:.0} MB", bytes as f64 / 1e6)
    }
}

fn micros(us: f64) -> String {
    format!("{:.2} ms", us / 1000.)
}

fn line(label: &str, value: impl Into<String>, tone: Color) -> El {
    let value = value.into();
    let help = format!("{label}: {value}");
    // A narrow dock has no room for a label and a long value side by side:
    // each row puts the label above its value so numbers never break mid-word.
    col()
        .w_full()
        .gap(1.)
        .help(help)
        .child(kit::muted(label).w_full())
        .child(kit::label(value).w_full().wrap_anywhere().color(tone))
}

fn note(text: impl Into<String>, tone: Color) -> El {
    kit::muted(text).color(tone).w_full().wrap_anywhere()
}

fn section(title: &str, rows: Vec<El>) -> El {
    let mut card = col()
        .w_full()
        .gap(6.)
        .padding(8.)
        .fill(kit::inset())
        .border(1., kit::line())
        .radius(8.)
        .child(kit::title(title));
    for row in rows {
        card.push_child(row);
    }
    card
}

fn drop_percent(x: &StreamStatus) -> f64 {
    100. * x.dropped_frames as f64 / (x.frames_sent + x.dropped_frames).max(1) as f64
}

fn stream_health(x: &StreamStatus) -> (&'static str, Color) {
    match x.state {
        StreamState::Offline => ("Fora de línia", kit::dim()),
        StreamState::Failed => ("Ha fallat", kit::danger_color()),
        StreamState::Connecting => ("Connectant…", warning()),
        StreamState::Reconnecting => ("Reconnectant…", warning()),
        StreamState::Live if drop_percent(x) > 5. || x.congestion > 0.8 => {
            ("Connexió dolenta", kit::danger_color())
        }
        StreamState::Live if drop_percent(x) > 1. || x.congestion > 0.5 => {
            ("Connexió inestable", warning())
        }
        StreamState::Live => ("En directe", kit::onair()),
    }
}

fn reconnects(n: u32) -> String {
    if n == 1 {
        "1 reconnexió".into()
    } else {
        format!("{n} reconnexions")
    }
}

fn files(n: usize) -> String {
    if n == 1 {
        "1 fitxer".into()
    } else {
        format!("{n} fitxers")
    }
}

fn streams(s: &App) -> Vec<&StreamStatus> {
    let main = if s.session.streams.is_empty() {
        s.session.stream.as_slice()
    } else {
        s.session.streams.as_slice()
    };
    let mut out: Vec<&StreamStatus> = main.iter().collect();
    out.extend(s.session.vertical_streams.iter());
    for canvas in &s.session.canvases {
        if !canvas.id.is_vertical() {
            out.extend(canvas.streams.iter());
        }
    }
    out
}

fn stream_name(s: &App, x: &StreamStatus) -> String {
    let canvas = s.session.canvas_label(x.canvas);
    if x.canvas.is_main() {
        if x.id == "main" {
            "Principal".into()
        } else {
            format!("Principal · {}", x.id)
        }
    } else if x.id == "main" {
        canvas
    } else {
        format!("{canvas} · {}", x.id)
    }
}

fn engine_card(st: &Status) -> El {
    let e = st.engine.as_ref();
    let mut rows = Vec::new();
    match e {
        Some(e) => {
            rows.push(line("Estat", "En marxa", kit::ink()));
            rows.push(line("Temps engegat", clock(e.uptime_seconds), kit::ink()));
        }
        None => rows.push(line("Estat", "Aturat", kit::dim())),
    }
    if let Some(cpu) = st.cpu_percent {
        rows.push(line(
            "CPU del motor",
            format!("{cpu:.1}%"),
            if cpu >= 85. { warning() } else { kit::ink() },
        ));
    }
    if let Some(warn) = &st.load_warning {
        let cause = if warn.system_cpu_percent.is_some_and(|cpu| cpu >= 85.) {
            "CPU del sistema saturada"
        } else if warn.thermal_state >= 2 {
            "L’ordinador s’escalfa"
        } else {
            "El codificador va just"
        };
        let mut detail = format!("{cause} · latència d’encodatge {:.1} ms", warn.encode_latency_ms);
        if warn.pending_frames > 0 {
            detail.push_str(&format!(" · {} fotogrames pendents", count(warn.pending_frames)));
        }
        rows.push(note(detail, warning()));
    }
    section("Motor", rows)
}

fn program_card(st: &Status) -> El {
    let e = st.engine.as_ref();
    let Some(e) = e else {
        return section("Programa", vec![line("Sortida", "Aturada", kit::dim())]);
    };
    let target = e.canvas.fps;
    let lagging = e.fps > 0. && target > 0 && e.fps < f64::from(target) * 0.95;
    let missed = e.program_frames.saturating_add(e.missed_frames).max(1);
    let missed_pct = 100. * e.missed_frames as f64 / missed as f64;
    let c = &e.compositor;
    let budget_us = if target > 0 { 1e6 / f64::from(target) } else { 0. };
    let draw_slow = c.draw_wall_us.p99 > budget_us && c.draw_wall_us.p99 > 0.;
    let wake_late = c.wake_lateness_us.p99 > budget_us && c.wake_lateness_us.p99 > 0.;
    let mut rows = vec![
        line(
            "FPS",
            format!("{:.2} de {} fps", e.fps, target),
            if lagging { warning() } else { kit::ink() },
        ),
        line("Dibuixats", count(e.program_frames), kit::ink()),
        line(
            "Perduts",
            format!("{} ({missed_pct:.2}%)", count(e.missed_frames)),
            if e.missed_frames > 0 { warning() } else { kit::ink() },
        ),
        line(
            "Dibuix p50 / p99",
            format!("{} / {}", micros(c.draw_wall_us.p50), micros(c.draw_wall_us.p99)),
            if draw_slow { warning() } else { kit::ink() },
        ),
        line(
            "Espera GPU p50 / p99",
            format!("{} / {}", micros(c.gpu_wait_us.p50), micros(c.gpu_wait_us.p99)),
            kit::ink(),
        ),
        line(
            "CPU per tick p50 / p99",
            format!("{:.0} / {:.0} µs", c.cpu_us.p50, c.cpu_us.p99),
            kit::ink(),
        ),
        line(
            "Despertar p50 / p99",
            format!(
                "{} / {}",
                micros(c.wake_lateness_us.p50),
                micros(c.wake_lateness_us.p99)
            ),
            if wake_late { warning() } else { kit::ink() },
        ),
        line("Reutilitzats", count(c.reused), kit::ink()),
    ];
    if let Some(vertical) = &e.vertical
        && vertical.fps > 0.
    {
        rows.push(line(
            "Llenç vertical",
            format!("{:.2} de {} fps", vertical.fps, vertical.canvas.fps),
            if vertical.fps < f64::from(vertical.canvas.fps) * 0.95 {
                warning()
            } else {
                kit::ink()
            },
        ));
    }
    if e.missed_frames > 0 {
        rows.push(note(
            "El programa ha perdut fotogrames: mira la CPU, el disc i les fonts.",
            warning(),
        ));
    }
    section("Programa", rows)
}

fn recording_card(st: &Status) -> El {
    let live = st.live.as_ref();
    let recording = live.is_some()
        || st.finalizing
        || matches!(st.state, EngineState::Recording | EngineState::Starting);
    if !recording {
        return section("Gravació", vec![line("Estat", "Cap gravació activa", kit::dim())]);
    }
    let mut rows = Vec::new();
    let state = if st.finalizing {
        ("Acabant…", warning())
    } else if st.state == EngineState::Starting {
        ("Iniciant…", kit::accent())
    } else if live.is_some_and(|l| l.paused) {
        ("En pausa", warning())
    } else {
        ("Gravant", kit::ink())
    };
    rows.push(line("Estat", state.0, state.1));
    if let Some(l) = live {
        rows.push(line("Transcorregut", clock(l.elapsed_seconds), kit::ink()));
        if l.paused || l.paused_seconds > 0. {
            rows.push(line("Temps exclòs", clock(l.paused_seconds), kit::dim()));
        }
        let dropped: u64 = l.files.iter().map(|f| f.dropped_frames).sum();
        let gaps: u64 = l.files.iter().map(|f| f.audio_dropouts).sum();
        let frames: u64 = l.files.iter().map(|f| f.frames).sum();
        if !l.files.is_empty() {
            rows.push(line("Fitxers", files(l.files.len()), kit::ink()));
            rows.push(line("Fotogrames escrits", count(frames), kit::ink()));
            rows.push(line(
                "Fotogrames perduts",
                count(dropped),
                if dropped > 0 { warning() } else { kit::ink() },
            ));
            if gaps > 0 {
                rows.push(line("Forats d’àudio", count(gaps), warning()));
            }
        }
        if let Some(disk) = &l.disk {
            rows.push(line(
                "Escriptura",
                format!("{:.1} MB/s", disk.write_bytes_per_second / 1e6),
                if disk.behind() { warning() } else { kit::ink() },
            ));
            if disk.behind() {
                let latency = disk.latency_ms.unwrap_or(0.);
                let start = disk.latency_at_start_ms.unwrap_or(0.);
                rows.push(note(
                    format!(
                        "El disc no segueix el ritme: {latency:.1} ms per escriptura (n’eren {start:.1} ms al començament)."
                    ),
                    warning(),
                ));
            }
        }
    }
    if let Some(free) = st.recording_free_bytes {
        rows.push(line(
            "Disc lliure",
            size(free),
            if free < 2_000_000_000 {
                warning()
            } else {
                kit::ink()
            },
        ));
        if let Some(bytes_per_second) = st.program_bytes_per_second.filter(|x| *x > 0.) {
            let hours = free as f64 / bytes_per_second / 3600.;
            rows.push(line(
                "Durada estimada",
                format!("{hours:.1} h"),
                if hours < 1. { warning() } else { kit::ink() },
            ));
        }
    }
    section("Gravació", rows)
}

fn stream_card(s: &App, x: &StreamStatus) -> El {
    let (state, tone) = stream_health(x);
    let mut rows = vec![line("Estat", state, tone)];
    if x.is_active() {
        if x.width > 0 && x.height > 0 {
            rows.push(line(
                "Imatge",
                format!("{}×{} a {} fps", x.width, x.height, x.fps),
                kit::ink(),
            ));
        }
        let target = f64::from(x.target_video_kbps) + f64::from(x.target_audio_kbps);
        let rate_text = if target > 0. {
            format!("{} de {}", rate(x.total_kbps), rate(target))
        } else {
            rate(x.total_kbps)
        };
        rows.push(line(
            "Taxa",
            rate_text,
            if x.bitrate_warning.is_some() {
                warning()
            } else {
                kit::ink()
            },
        ));
        if x.target_video_kbps > 0 {
            rows.push(line(
                "Vídeo",
                format!(
                    "{} de {}",
                    rate(x.video_kbps),
                    rate(f64::from(x.target_video_kbps))
                ),
                kit::ink(),
            ));
        }
        let pct = drop_percent(x);
        rows.push(line("Enviats", count(x.frames_sent), kit::ink()));
        rows.push(line(
            "Perduts",
            format!("{} ({pct:.1}%)", count(x.dropped_frames)),
            if x.dropped_frames > 0 {
                warning()
            } else {
                kit::ink()
            },
        ));
        rows.push(line(
            "Congestió",
            format!("{:.0}%", 100. * x.congestion),
            if x.congestion > 0.5 {
                warning()
            } else {
                kit::ink()
            },
        ));
        rows.push(line("Reconnexions", reconnects(x.reconnects), kit::ink()));
        if x.outage_frames > 0 || x.outage_seconds > 0. {
            rows.push(line(
                "Talls de xarxa",
                format!("{} fotogrames", count(x.outage_frames)),
                warning(),
            ));
            rows.push(line(
                "Reconnectant",
                format!("{:.1} s", x.outage_seconds),
                warning(),
            ));
        }
        if x.audio_dropouts > 0 {
            rows.push(line(
                "Forats d’àudio",
                count(x.audio_dropouts),
                warning(),
            ));
        }
        let cpu = x.cpu_percent.unwrap_or(0.);
        let gpu = x.gpu_percent.unwrap_or(0.);
        if cpu >= 10. || gpu >= 10. {
            let mut parts = Vec::new();
            if cpu >= 10. {
                parts.push(format!("CPU {cpu:.0}%"));
            }
            if gpu >= 10. {
                parts.push(format!("GPU {gpu:.0}%"));
            }
            rows.push(line("Codificador", parts.join(" · "), kit::ink()));
        }
    }
    if let Some(bitrate) = &x.bitrate_warning {
        rows.push(note(bitrate, warning()));
    }
    if let Some(error) = &x.last_error {
        rows.push(note(error, kit::danger_color()));
    }
    if let Some(problem) = &x.key_problem {
        rows.push(note(problem, warning()));
    }
    section(&format!("Retransmissió · {}", stream_name(s, x)), rows)
}

fn replay_card(s: &App) -> Option<El> {
    let replay = s.session.replay.as_ref()?;
    if replay.state == ReplayState::Off && replay.last_error.is_none() && replay.memory_bytes == 0 {
        return None;
    }
    let mut rows = Vec::new();
    match replay.state {
        ReplayState::Running => {
            rows.push(line(
                "Búfer",
                format!(
                    "{:.1} de {} s",
                    replay.buffered_seconds.min(f64::from(replay.seconds)),
                    replay.seconds
                ),
                kit::ink(),
            ));
            rows.push(line(
                "Memòria",
                format!("{:.0} MB", replay.memory_bytes as f64 / 1e6),
                kit::ink(),
            ));
            if replay.dropped_frames > 0 {
                rows.push(line(
                    "Fotogrames perduts",
                    count(replay.dropped_frames),
                    warning(),
                ));
            }
            if replay.audio_dropouts > 0 {
                rows.push(line(
                    "Forats d’àudio",
                    count(replay.audio_dropouts),
                    warning(),
                ));
            }
            if replay.memory_limited {
                rows.push(note(
                    "El límit de memòria ha escurçat el búfer: baixa la taxa de bits o apuja’n el límit.",
                    warning(),
                ));
            }
        }
        ReplayState::Failed => rows.push(line("Estat", "Ha fallat", kit::danger_color())),
        ReplayState::Off => rows.push(line("Estat", "Aturat", kit::dim())),
    }
    if let Some(error) = &replay.last_error {
        rows.push(note(error, warning()));
    }
    Some(section("Repetició", rows))
}

pub fn dock(s: &App) -> El {
    let footer = row().w_full().justify_end().child(kit::quiet(
        "stats:diagnostics",
        "Diagnòstics…",
        crate::diagnostics::open,
    ));
    let Some(st) = s.session.status.as_ref() else {
        let body = col()
            .key("stats-body")
            .w_full()
            .grow(1.)
            .min_h(0.)
            .padding(10.)
            .child(kit::empty_state(
                "gauge",
                "Motor aturat",
                "Les estadístiques apareixeran quan el motor estigui connectat.",
            ));
        return kit::dock("Estadístiques", body, footer);
    };
    let mut body = col()
        .key("stats-body")
        .w_full()
        .grow(1.)
        .min_h(0.)
        .min_w(0.)
        .scroll(ScrollSpec::default())
        .padding(10.)
        .gap(10.)
        .child(engine_card(st))
        .child(program_card(st))
        .child(recording_card(st));
    let active: Vec<&StreamStatus> = streams(s)
        .into_iter()
        .filter(|x| x.state != StreamState::Offline)
        .collect();
    if active.is_empty() {
        body = body.child(section(
            "Retransmissió",
            vec![line("Estat", "Fora de línia", kit::dim())],
        ));
    } else {
        for x in active {
            body = body.child(stream_card(s, x));
        }
    }
    if let Some(replay) = replay_card(s) {
        body = body.child(replay);
    }
    kit::dock("Estadístiques", body, footer)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_sizes_rates_and_times_for_a_narrow_dock() {
        assert_eq!(size(512_000_000), "512 MB");
        assert_eq!(size(1_500_000_000), "1.5 GB");
        assert_eq!(size(42_000_000_000), "42 GB");
        assert_eq!(rate(850.), "850 kb/s");
        assert_eq!(rate(6000.), "6.0 Mb/s");
        assert_eq!(micros(1250.), "1.25 ms");
        assert_eq!(clock(3661.), "01:01:01");
        assert_eq!(count(1234567), "1,234,567");
        assert_eq!(reconnects(1), "1 reconnexió");
        assert_eq!(reconnects(3), "3 reconnexions");
        assert_eq!(files(1), "1 fitxer");
        assert_eq!(files(2), "2 fitxers");
    }

    #[test]
    fn live_stream_health_matches_drops_and_congestion() {
        let mut x: StreamStatus = serde_json::from_value(serde_json::json!({
            "state": "offline",
            "service": "custom",
            "server": "rtmp://example.invalid/live",
            "key_set": true
        }))
        .unwrap();
        assert_eq!(stream_health(&x).0, "Fora de línia");
        x.state = StreamState::Live;
        assert_eq!(stream_health(&x).0, "En directe");
        x.frames_sent = 90;
        x.dropped_frames = 10;
        assert_eq!(stream_health(&x).0, "Connexió dolenta");
    }
}

