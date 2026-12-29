//! Recording, per-source ISO routing and replay buffer.
use litscast_protocol::hello::EngineOs;
use litscast_protocol::{Codec, Container, EncoderQuality, QualityPreset, Recording, replay};
use rune::{FileDialogOptions, Tx, row};

use super::rows::{Field, button, choice, choices, number, setting, toggle, units};
use super::{App, Draft, El, Group, Row, at, band, change, current, edit, engine, kit, model};

pub(super) fn summary(s: &App, d: &Draft) -> El {
    let canvas = &d.setup.canvas;
    let rec = &d.setup.recording;
    let mut parts = vec![format!(
        "{}×{} · {} fps",
        canvas.width, canvas.height, canvas.fps
    )];
    if rec.program.enabled {
        let e = &rec.program.encoder;
        if let Some(option) = Codec::options().into_iter().find(|c| c.codec == e.codec) {
            let container = match e.container {
                Container::Mov => "MOV",
                Container::Mp4 => "MP4",
            };
            parts.push(format!("{} · {container}", option.label));
        }
        if !rec.program.audio.is_empty() {
            parts.push("Estèreo 48 kHz".into());
        }
        parts.push(format!(
            "~{:.1} GB/h",
            rec.program.bytes_per_second(canvas) * 3600.0 / 1e9
        ));
    } else if rec.iso.enabled {
        parts.push(litscast_protocol::counted(rec.iso.sources.len(), "Fitxer ISO"));
    }
    if rec.folder == d.base.recording.folder
        && let Some(free) = s
            .session
            .status
            .as_ref()
            .and_then(|x| x.recording_free_bytes)
    {
        parts.push(model::gigabytes_free(free));
    }
    kit::muted(parts.join("   ·   ")).truncate()
}

fn browse(s: &mut App, tx: &mut Tx) {
    let generation = s.settings.generation;
    let options = FileDialogOptions {
        title: "Tria una carpeta de gravació".into(),
        ..Default::default()
    };
    tx.open_folder(options, move |s: &mut App, result, _| {
        if !current(s, generation) {
            return;
        }
        match result {
            Ok(Some(path)) => match path.into_os_string().into_string() {
                Ok(folder) => edit(s, |d| d.setup.recording.folder = folder),
                Err(_) => s.settings.error = "Tria una carpeta amb un camí UTF-8.".into(),
            },
            Ok(None) => {}
            Err(err) => s.settings.error = err.to_string(),
        }
    });
}

/// Puts a group back as it was when Settings opened, once it has changed.
fn revert(
    d: &Draft,
    key: &'static str,
    reset: impl Fn(&mut Recording, &Recording) + 'static,
) -> Option<El> {
    let prefix = format!("{key}/");
    let mut before = d.setup.recording.clone();
    reset(&mut before, &d.base.recording);
    let unfinished = d.invalid.keys().any(|k| k.starts_with(&prefix));
    if before == d.setup.recording && !unfinished {
        return None;
    }
    let button = kit::quiet(format!("settings/revert/{key}"), "Reverteix", move |s| {
        edit(s, |d| {
            d.invalid.retain(|k, _| !k.starts_with(&prefix));
            reset(&mut d.setup.recording, &d.base.recording);
        })
    });
    Some(button.label(format!("Reverteix els ajustos de {key}")))
}

pub(super) fn groups(s: &App, d: &Draft) -> Vec<Group> {
    vec![recording(d), program(d), iso(d), replay_buffer(s, d)]
}

fn recording(d: &Draft) -> Group {
    let rec = &d.setup.recording;
    let mut path = row().w_full().min_w(0.0).center_y().gap(6.0).child(
        kit::field(
            "settings/folder",
            &rec.folder,
            "Carpeta de gravació",
            |s, value| edit(s, |d| d.setup.recording.folder = value),
        )
        .label("Carpeta de gravació"),
    );
    if engine::is_local() {
        let choose = button("settings/browse", "Examina…", |_| {})
            .label("Tria una carpeta de gravació")
            .shrink_by(0.0)
            .on_press(browse);
        path = path.child(choose);
    }
    let mut rows = vec![at("recording/folder", setting("Carpeta de gravació", path))];
    let quality = match (program_quality(rec), iso_quality(rec)) {
        (true, true) if rec.program.encoder.quality.value() != rec.iso.encoder.quality.value() => {
            Some(None)
        }
        (true, _) => Some(Some(rec.program.encoder.quality.value())),
        (_, true) => Some(Some(rec.iso.encoder.quality.value())),
        _ => None,
    };
    if let Some(quality) = quality {
        let presets = [
            (QualityPreset::Low, "Baixa"),
            (QualityPreset::Medium, "Mitjana"),
            (QualityPreset::High, "Alta"),
            (QualityPreset::VeryHigh, "Molt alta"),
            (QualityPreset::Incredible, "Increïble"),
        ];
        let selected = presets
            .iter()
            .find(|(q, _)| Some(EncoderQuality::Preset(*q).value()) == quality)
            .map(|(q, _)| *q);
        let presets = choices("quality", selected, presets, |d, preset| {
            let q = EncoderQuality::Preset(preset);
            if program_quality(&d.setup.recording) {
                d.setup.recording.program.encoder.quality = q;
            }
            if iso_quality(&d.setup.recording) {
                let iso = &mut d.setup.recording.iso.encoder;
                iso.quality = q;
                // Incredible HEVC promotes an omitted depth to 10. Only the
                // Mac engine captures screens at that depth.
                if engine::os() != EngineOs::Macos && iso.bit_depth.is_none() && iso.depth() == 10 {
                    iso.bit_depth = Some(8);
                }
            }
        });
        rows.push(at(
            "recording/quality",
            setting("Qualitat de gravació", presets),
        ));
    }
    let free = number(
        d,
        Field("recording/free", "recording/free", "Espai lliure en GB"),
        rec.keep_free_gb,
        0.0..=1_000_000.0,
        |d, n| d.setup.recording.keep_free_gb = n,
    );
    rows.push(at(
        "recording/free",
        setting("Espai lliure mínim", units(free, "GB")),
    ));
    let reset = revert(d, "recording", |r, b| {
        r.folder.clone_from(&b.folder);
        r.keep_free_gb = b.keep_free_gb;
        r.program.encoder.quality = b.program.encoder.quality;
        r.iso.encoder.quality = b.iso.encoder.quality;
        if engine::os() != EngineOs::Macos && b.iso.encoder.bit_depth.is_none() {
            r.iso.encoder.bit_depth = None;
        }
    });
    Group::new("Gravació", rows)
        .action(reset)
        .hint("Una gravació s’atura i es desa quan queda menys que això.")
}

fn program(d: &Draft) -> Group {
    let program = &d.setup.recording.program;
    let record = toggle("program", "Grava el programa", program.enabled, |d, on| {
        d.setup.recording.program.enabled = on
    });
    let mut rows = vec![at("program", record)];
    if program.enabled {
        rows.extend(encoder(d, false));
    }
    let reset = revert(d, "program", |r, b| {
        let filename = std::mem::take(&mut r.program.filename);
        r.program.clone_from(&b.program);
        r.program.filename = filename;
    });
    Group::new("Programa", rows).action(reset)
}

fn iso(d: &Draft) -> Group {
    let iso = &d.setup.recording.iso;
    let separate = toggle("iso", "Grava fitxers ISO separats", iso.enabled, |d, on| {
        d.setup.recording.iso.enabled = on
    });
    let mut rows = vec![at("iso", separate)];
    if iso.enabled {
        rows.extend(encoder(d, true));
        let filtered = toggle("filtered", "Grava amb filtres", iso.filtered, |d, on| {
            d.setup.recording.iso.filtered = on
        });
        rows.push(at("iso/filtered", filtered));
        rows.extend(iso_sources(d));
    }
    let reset = revert(d, "iso", |r, b| {
        let filename = std::mem::take(&mut r.iso.filename);
        r.iso.clone_from(&b.iso);
        r.iso.filename = filename;
    });
    Group::new("Gravació ISO", rows).action(reset)
}

fn replay_buffer(s: &App, d: &Draft) -> Group {
    let replay = &d.setup.recording.replay;
    let time = number(
        d,
        Field("replay/time", "replay/time", "Temps de repetició en segons"),
        replay.seconds,
        replay::MIN_SECONDS..=replay::MAX_SECONDS,
        |d, n| d.setup.recording.replay.seconds = n,
    );
    let memory = number(
        d,
        Field("replay/memory", "replay/memory", "Memòria de repetició en MB"),
        replay.max_memory_mb,
        16..=8192,
        |d, n| d.setup.recording.replay.max_memory_mb = n,
    );
    let reset = revert(d, "replay", |r, b| r.replay.clone_from(&b.replay));
    let group = Group::new(
        "Búfer de repetició",
        [
            at(
                "replay/time",
                setting("Temps màxim de repetició", units(time, "s")),
            ),
            at(
                "replay/memory",
                setting("Memòria màxima", units(memory, "MB")),
            ),
        ],
    )
    .action(reset);
    let running = s
        .session
        .replay
        .as_ref()
        .is_some_and(|x| x.state == replay::ReplayState::Running);
    if running {
        group.hint("Els canvis s’apliquen la propera vegada que s’iniciï el búfer de repetició.")
    } else {
        group
    }
}

pub(super) fn program_quality(rec: &Recording) -> bool {
    rec.program.enabled && variable(rec.program.encoder.codec)
}

pub(super) fn iso_quality(rec: &Recording) -> bool {
    rec.iso.enabled && variable(rec.iso.encoder.codec)
}
pub(super) fn variable(codec: Codec) -> bool {
    matches!(codec, Codec::Hevc | Codec::H264)
}

fn encoder(d: &Draft, iso: bool) -> Vec<Row> {
    let rec = &d.setup.recording;
    let [key, encoder_id, format_id, depth_id] = if iso {
        ["iso", "iso/encoder", "iso/format", "iso/depth"]
    } else {
        [
            "program",
            "program/encoder",
            "program/format",
            "program/depth",
        ]
    };
    let (codec, container, depth) = if iso {
        let e = &rec.iso.encoder;
        (e.codec, e.container, e.depth())
    } else {
        let e = &rec.program.encoder;
        (e.codec, e.container, e.effective_bit_depth())
    };
    let os = engine::os();
    let options = Codec::options()
        .into_iter()
        .filter(|c| match os {
            EngineOs::Linux => c.codec == Codec::H264,
            EngineOs::Windows => variable(c.codec),
            _ => true,
        })
        .map(|c| (c.codec, c.label));
    let encoder = setting(
        "Codificador",
        choices(
            &format!("{key}/codec"),
            Some(codec),
            options,
            move |d, v| {
                let rec = &mut d.setup.recording;
                if iso {
                    let e = &mut rec.iso.encoder;
                    e.codec = v;
                    if !v.containers().contains(&e.container) {
                        e.container = Container::Mov;
                    }
                    if (v == Codec::H264 && e.bit_depth.is_some())
                        || (os != EngineOs::Macos && e.depth() == 10)
                    {
                        e.bit_depth = Some(8);
                    }
                } else {
                    let e = &mut rec.program.encoder;
                    e.codec = v;
                    if !v.containers().contains(&e.container) {
                        e.container = Container::Mov;
                    }
                    if v == Codec::H264 {
                        e.bit_depth = 8;
                    }
                }
            },
        ),
    );
    let mut rows = vec![at(encoder_id, encoder)];
    if !variable(codec) {
        let fixed = setting(
            "Format de gravació",
            kit::label("MOV · 10 bits · Qualitat fixa"),
        );
        rows.push(at(format_id, fixed));
        return rows;
    }
    let format = setting(
        "Format de gravació",
        choices(
            &format!("{key}/container"),
            Some(container),
            [(Container::Mov, "MOV"), (Container::Mp4, "MP4")],
            move |d, v| {
                if iso {
                    d.setup.recording.iso.encoder.container = v;
                } else {
                    d.setup.recording.program.encoder.container = v;
                }
            },
        ),
    );
    rows.push(at(format_id, format));
    let control = if codec == Codec::H264 {
        kit::muted("Només 8 bits")
    } else if iso && os != EngineOs::Macos && depth == 8 {
        kit::muted("Captura de pantalla de 8 bits")
    } else {
        let options = [(8, "8-bit"), (10, "10-bit")]
            .into_iter()
            .filter(move |(v, _)| *v == 8 || !iso || os == EngineOs::Macos);
        choices(
            &format!("{key}/depth"),
            Some(depth),
            options,
            move |d, v| {
                if iso {
                    d.setup.recording.iso.encoder.bit_depth = Some(v);
                } else {
                    let encoder = &mut d.setup.recording.program.encoder;
                    encoder.bit_depth = v;
                    // `Preset(Incredible)` promotes 8-bit HEVC to 10-bit on
                    // load; numeric 100 preserves an explicit 8-bit choice.
                    if v == 8
                        && encoder.codec == Codec::Hevc
                        && encoder.quality == EncoderQuality::Preset(QualityPreset::Incredible)
                    {
                        encoder.quality = EncoderQuality::Value(100);
                    }
                }
            },
        )
    };
    rows.push(at(depth_id, setting("Profunditat de color", control)));
    let quality = if iso {
        rec.iso.encoder.quality
    } else {
        rec.program.encoder.quality
    };
    let (id, name) = if iso {
        ("iso/quality", "Qualitat ISO")
    } else {
        ("program/quality", "Qualitat del programa")
    };
    let value = number(
        d,
        Field(id, id, name),
        quality.value(),
        1..=100,
        move |d, n| {
            let quality = EncoderQuality::Value(n);
            if iso {
                d.setup.recording.iso.encoder.quality = quality;
            } else {
                d.setup.recording.program.encoder.quality = quality;
            }
        },
    );
    rows.push(at(id, setting("Qualitat", units(value, "de 100"))));
    rows
}

fn iso_sources(d: &Draft) -> Vec<Row> {
    let mut rows = vec![];
    let iso = &d.setup.recording.iso;
    for src in d.setup.sources.iter().filter(|src| src.kind.has_video()) {
        let on = iso.sources.contains(&src.id);
        let id = src.id.clone();
        let name = model::source_name(src);
        let record = toggle(&format!("iso/source/{id}"), name, on, move |d, on| {
            let ids = &mut d.setup.recording.iso.sources;
            ids.retain(|v| v != &id);
            if on {
                ids.push(id.clone());
            }
        });
        rows.push(at("iso/sources", record).named(name).lead());
        if !on {
            continue;
        }
        let id = src.id.clone();
        let selected = iso.audio_for(src, src.kind.has_audio());
        let mut tracks = row()
            .flex_wrap()
            .shrink()
            .gap(4.0)
            .justify_end()
            .child(choice(
                format!("settings/iso/{id}/shared"),
                "Igual que els altres",
                !iso.source_audio.contains_key(&id),
                move |s| {
                    change(s, |d| {
                        d.setup.recording.iso.source_audio.remove(&id);
                    })
                },
            ));
        for audio in d.setup.sources.iter().filter(|a| a.kind.has_audio()) {
            let id = src.id.clone();
            let track = audio.id.clone();
            // An explicit own-sound override wins over the per-file list.
            if id == track && src.audio.iso.is_some() {
                tracks = tracks.child(kit::muted(if selected.contains(&track) {
                    "Àudio propi activat"
                } else {
                    "Àudio propi desactivat"
                }));
                continue;
            }
            tracks = tracks.child(
                choice(
                    format!("settings/iso/{id}/track/{track}"),
                    model::source_name(audio),
                    selected.contains(&track),
                    move |s| {
                        change(s, |d| {
                            let Some(src) = d.setup.source(&id) else {
                                return;
                            };
                            let mut list =
                                d.setup.recording.iso.audio_for(src, src.kind.has_audio());
                            if let Some(i) = list.iter().position(|x| x == &track) {
                                list.remove(i);
                            } else {
                                list.push(track.clone());
                            }
                            d.setup.recording.iso.source_audio.insert(id.clone(), list);
                        })
                    },
                )
                .max_w(210.0),
            );
        }
        // Under the source's name.
        let audio = setting("Àudio", tracks).pl(34.0);
        rows.push(at("iso/sources", audio).named(format!("{name} pistes d’àudio")));
    }
    if rows.is_empty() {
        let none = band().child(kit::muted("Encara no hi ha fonts de vídeo."));
        rows.push(at("iso/sources", none));
    }
    rows
}
