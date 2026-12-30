//! Each canvas has its own destinations. Credentials go straight to the
//! engine's credential store, addressed by the same account as the encoder.
use std::collections::BTreeMap;

use litscast_protocol::api::{Method, StreamKeyParams, StreamKeyTarget};
use litscast_protocol::stream::{
    AUDIO_BITRATES, Destination, MAIN_DESTINATION, MAX_DESTINATIONS, RateControl,
    StreamDestination, StreamService, StreamSettings, StreamState, StreamStatus,
    canvas_key_account, key_account,
};
use litscast_protocol::{CanvasId, Setup};
use serde_json::json;

use super::rows::{Field, bands, choice, choices, number, setting, size, toggle, units};
use super::{App, Draft, El, Group, Row, at, band, change, current, edit, engine, kit, model, row};

const SERVICES: [(StreamService, &str); 5] = [
    (StreamService::Twitch, "Twitch"),
    (StreamService::Youtube, "YouTube"),
    (StreamService::Kick, "Kick"),
    (StreamService::Facebook, "Facebook"),
    (StreamService::Custom, "Personalitzat"),
];

#[derive(Default)]
pub(super) struct Editor {
    pub(super) canvas: CanvasId,
    destination: String,
    // Only transient, newly typed input. Never populate this from the setup,
    // the result of a call, or a value returned by status.
    key: String,
    pub(super) busy: bool,
    removing: bool,
    // Not-yet-applied accounts have no stream status. Remember just the flag.
    saved: BTreeMap<String, bool>,
}

impl Editor {
    pub(super) fn has_input(&self) -> bool {
        !self.key.is_empty()
    }

    pub(super) fn select_canvas(&mut self, canvas: CanvasId) {
        self.canvas = canvas;
        self.select(MAIN_DESTINATION);
    }

    pub(super) fn reconcile(&mut self, setup: &Setup) {
        if !setup.has_canvas(self.canvas) {
            self.select_canvas(CanvasId::Main);
        } else if !self.destination.is_empty()
            && self.destination != MAIN_DESTINATION
            && !setup
                .stream_of(self.canvas)
                .is_some_and(|s| s.destinations.iter().any(|x| x.id == self.destination))
        {
            self.select(MAIN_DESTINATION);
        }
    }

    fn select(&mut self, id: &str) {
        self.destination = id.to_string();
        self.clear_input();
    }

    fn clear_input(&mut self) {
        self.key = String::new();
        self.removing = false;
    }

    fn saved(&self, dest: &Destination, status: Option<&StreamStatus>) -> bool {
        self.saved
            .get(&dest.key_account)
            .copied()
            .unwrap_or_else(|| {
                status.is_some_and(|x| {
                    x.key_set
                        && canvas_key_account(self.canvas, &x.id, x.service, Some(&x.server))
                            == dest.key_account
                })
            })
    }
}

pub(super) fn statuses(s: &App, canvas: CanvasId) -> &[StreamStatus] {
    match canvas {
        CanvasId::Main if s.session.streams.is_empty() => s.session.stream.as_slice(),
        CanvasId::Main => &s.session.streams,
        CanvasId::Vertical => &s.session.vertical_streams,
        _ => s
            .session
            .canvases
            .iter()
            .find(|c| c.id == canvas)
            .map_or(&[], |c| &c.streams),
    }
}

fn slot(setup: &mut Setup, canvas: CanvasId) -> Option<&mut Option<StreamSettings>> {
    if canvas.is_main() {
        Some(&mut setup.stream)
    } else {
        setup.extra_canvas_mut(canvas).map(|c| &mut c.stream)
    }
}

pub(super) fn of(setup: &mut Setup, canvas: CanvasId) -> Option<&mut StreamSettings> {
    slot(setup, canvas)?.as_mut()
}

/// Which row to show for `id` while its own isn't there.
pub(super) fn visible_row(d: &Draft, id: &'static str) -> &'static str {
    let editor = &d.broadcast;
    let Some(stream) = d.setup.stream_of(editor.canvas) else {
        return "stream/destinations";
    };
    let main = editor.destination.is_empty() || editor.destination == MAIN_DESTINATION;
    let server = stream
        .resolve_canvas(editor.canvas)
        .iter()
        .find(|x| x.id == editor.destination || (main && x.id == MAIN_DESTINATION))
        .is_some_and(|x| server_ok(&x.settings));
    match id {
        "stream/own" if main => "stream/destinations",
        "stream/key" if !server => "stream/server",
        "stream/canvas" if d.setup.extra_canvas_ids().is_empty() => "stream/destinations",
        _ => id,
    }
}

fn stream_mut(d: &mut Draft) -> Option<&mut StreamSettings> {
    slot(&mut d.setup, d.broadcast.canvas)?.as_mut()
}

fn extra_mut(d: &mut Draft) -> Option<&mut StreamDestination> {
    let stream = slot(&mut d.setup, d.broadcast.canvas)?.as_mut()?;
    stream
        .destinations
        .iter_mut()
        .find(|x| x.id == d.broadcast.destination)
}

fn add(d: &mut Draft, service: StreamService) {
    let Some(slot) = slot(&mut d.setup, d.broadcast.canvas) else {
        return;
    };
    // Deserialize the minimal setup form so all encode and reconnect defaults
    // come from the protocol, just as they do for a newly added stream.
    if let Some(stream) = slot {
        if stream.destinations.len() + 1 >= MAX_DESTINATIONS {
            return;
        }
        let id = model::new_id(
            service.id(),
            stream.destinations.iter().map(|x| x.id.as_str()),
        );
        if let Ok(dest) = serde_json::from_value(json!({"id":id,"service":service})) {
            stream.destinations.push(dest);
            d.broadcast.select(&id);
        }
    } else if let Ok(stream) = serde_json::from_value(json!({"service":service})) {
        *slot = Some(stream);
        d.broadcast.select(MAIN_DESTINATION);
    }
}

fn selected_fields(d: &mut Draft) -> Option<(&mut StreamService, &mut Option<String>)> {
    let id = &d.broadcast.destination;
    let stream = slot(&mut d.setup, d.broadcast.canvas)?.as_mut()?;
    if id.is_empty() || id == MAIN_DESTINATION {
        Some((&mut stream.service, &mut stream.server))
    } else {
        let dest = stream.destinations.iter_mut().find(|x| &x.id == id)?;
        Some((&mut dest.service, &mut dest.server))
    }
}

fn set_service(d: &mut Draft, service: StreamService) {
    if let Some((old, server)) = selected_fields(d)
        && *old != service
    {
        *old = service;
        *server = None;
        d.broadcast.clear_input();
    }
}

fn server_ok(settings: &StreamSettings) -> bool {
    settings.server().is_ok_and(|server| {
        !server.app.is_empty() && (!settings.service.requires_tls() || server.secure)
    }) && settings.pasted_key().is_none()
}

fn key_action(s: &mut App, remove: bool) {
    if !super::can_write(s) {
        return;
    }
    let generation = s.settings.generation;
    let Some(d) = s.settings.draft.as_mut() else {
        return;
    };
    let editor = &mut d.broadcast;
    if editor.busy || s.settings.applying {
        return;
    }
    let Some(stream) = d.setup.stream_of(editor.canvas) else {
        return;
    };
    let id = if editor.destination.is_empty() {
        MAIN_DESTINATION
    } else {
        &editor.destination
    };
    let Some(dest) = stream
        .resolve_canvas(editor.canvas)
        .into_iter()
        .find(|x| x.id == id)
    else {
        return;
    };
    let settings = dest.settings;
    if !server_ok(&settings) {
        s.settings.error = "Primer escriu un servidor vàlid sense la clau de retransmissió.".into();
        return;
    }
    // Keep `None` for standard and official preset ingests (including Kick's
    // bare account); forward `server` only for `custom` or an explicit
    // override that scopes to a distinct credential account.
    let server = settings
        .server
        .as_deref()
        .map(str::trim)
        .filter(|&url| {
            !url.is_empty()
                && (settings.service == StreamService::Custom
                    || key_account(settings.service, Some(url))
                        != key_account(settings.service, None))
        })
        .map(str::to_owned);
    let target = StreamKeyTarget {
        canvas: editor.canvas,
        destination: (dest.id != MAIN_DESTINATION).then_some(dest.id),
        service: Some(settings.service),
        server,
        revision: Some(s.session.revision),
    };
    let method = if remove {
        Method::StreamKeyClear(Box::new(target))
    } else {
        let key = editor.key.trim();
        if key.is_empty() || key.chars().any(|c| c.is_whitespace() || c.is_control()) {
            s.settings.error = "Escriu només la clau, sense espais ni salts de línia.".into();
            return;
        }
        Method::StreamKeySet(Box::new(StreamKeyParams {
            target,
            key: key.to_owned(),
        }))
    };
    editor.clear_input();
    editor.busy = true;
    s.settings.error.clear();
    s.call(method, move |s, result| {
        let error = result.as_ref().err().map(|err| {
            if err.is_stale() {
                format!(
                    "La configuració ha canviat. Torna a obrir Configuració i comprova el destí. Causa: {}",
                    err.message
                )
            } else {
                format!(
                    "No s’ha pogut desar la clau de retransmissió a {} del motor. Causa: {}",
                    engine::words().credential_store,
                    err.message
                )
            }
        });
        if error.is_none() {
            s.refresh_status();
        }
        if !current(s, generation) {
            if let Some(message) = error {
                s.error(message);
            }
            return;
        }
        let Some(d) = &mut s.settings.draft else {
            if let Some(message) = error {
                s.error(message);
            }
            return;
        };
        d.broadcast.busy = false;
        match error {
            None => {
                d.broadcast.saved.insert(dest.key_account, !remove);
                s.toast(if remove {
                    "Clau de retransmissió eliminada"
                } else {
                    "Clau de retransmissió desada"
                });
            }
            Some(message) => s.settings.error = message,
        }
    });
}

/// On es copia la clau de retransmissió de cada servei (panell web).
fn dashboard(service: StreamService) -> Option<(&'static str, &'static str)> {
    match service {
        StreamService::Twitch => Some((
            "https://dashboard.twitch.tv/settings/stream",
            "Twitch",
        )),
        StreamService::Youtube => Some(("https://studio.youtube.com/", "YouTube")),
        StreamService::Kick => Some(("https://dashboard.kick.com/", "Kick")),
        StreamService::Facebook => Some((
            "https://www.facebook.com/live/producer",
            "Facebook",
        )),
        StreamService::Custom => None,
    }
}

fn key_row(d: &Draft, dest: &Destination, saved: bool) -> El {
    let editor = &d.broadcast;
    if editor.removing {
        return setting(
            "Eliminar la clau desada?",
            row()
                .center_y()
                .gap(6.0)
                .child(kit::button("settings/key/keep", "Conserva", |s| {
                    edit(s, |d| d.broadcast.removing = false)
                }))
                .child(kit::danger("settings/key/confirm", "Elimina la clau", |s| {
                    key_action(s, true)
                })),
        );
    }
    let placeholder = if saved {
        "Desada · enganxa’n una per substituir-la"
    } else {
        "Enganxa la clau"
    };
    let mut controls = row().w_full().min_w(0.0).center_y().gap(6.0).child(
        kit::password(
            format!("settings/key/{}/{}", editor.canvas, dest.id),
            &editor.key,
            placeholder,
            |s, text| edit(s, |d| d.broadcast.key = text),
        )
        .label("Clau de retransmissió"),
    );
    if editor.has_input() {
        controls = controls.child(
            kit::button("settings/key/save", "Desa la clau", |s| key_action(s, false))
                .fill(kit::chrome()),
        );
    } else if saved {
        controls = controls.child(kit::quiet("settings/key/remove", "Elimina", |s| {
            edit(s, |d| d.broadcast.removing = true)
        }));
    }
    setting("Clau de retransmissió", controls)
}

pub(super) fn groups(s: &App, d: &Draft) -> Vec<Group> {
    let canvas = d.broadcast.canvas;
    let mut rows = vec![];
    if !d.setup.extra_canvas_ids().is_empty() {
        let canvases = d
            .setup
            .canvas_ids()
            .into_iter()
            .map(|id| (id, model::canvas_label(&d.setup, id)));
        let canvases = choices("stream/canvas", Some(canvas), canvases, |d, v| {
            if d.broadcast.canvas != v {
                d.broadcast.select_canvas(v);
            }
        });
        rows.push(at("stream/canvas", setting("Llenç", canvases)));
    }
    let services = || choices("stream/new", None, SERVICES, add);
    let Some(stream) = d.setup.stream_of(canvas) else {
        let first = setting("Retransmet a", services());
        rows.push(at("stream/destinations", first));
        return vec![Group::new("Destins", rows)];
    };
    let statuses = statuses(s, canvas);
    let live = statuses.iter().any(StreamStatus::is_active);
    let destinations = stream.resolve_canvas(canvas);
    for dest in &destinations {
        rows.extend(destination(d, stream, dest, statuses));
    }
    if destinations.len() < MAX_DESTINATIONS {
        let more = setting("Afegeix un destí", services());
        rows.push(at("stream/destinations", more).lead());
    }
    let mut places = Group::new("Destins", rows)
        .hint(format!(
            "Les claus de retransmissió es desen a {} alhora.",
            engine::words().credential_store
        ))
        .hint(
            "Per a TikTok, tria Personalitzat i posa-hi l’adreça i la clau de TikTok LIVE Studio (cal un llenç vertical 9:16 per al directe).",
        );
    if live {
        places = places.hint("Els altres canvis s’apliquen la propera vegada que iniciïs una retransmissió.");
    }
    let mut groups = vec![places, output(d, stream)];
    if !live {
        let remove = kit::quiet("settings/stream/off", "Elimina la configuració de retransmissió", |s| {
            change(s, |d| {
                if let Some(slot) = slot(&mut d.setup, d.broadcast.canvas) {
                    *slot = None;
                }
                d.broadcast.select(MAIN_DESTINATION);
            })
        });
        let remove = band().justify_end().child(remove);
        groups[1].push(at("stream/remove", remove));
    }
    groups
}

fn destination(
    d: &Draft,
    stream: &StreamSettings,
    dest: &Destination,
    statuses: &[StreamStatus],
) -> Vec<Row> {
    let editor = &d.broadcast;
    let id = dest.id.clone();
    let selected =
        editor.destination == id || (editor.destination.is_empty() && id == MAIN_DESTINATION);
    let status = statuses.iter().find(|x| x.id == id);
    let saved = editor.saved(dest, status);
    let state = match status.map(|x| x.state) {
        Some(StreamState::Live) => "En directe",
        Some(StreamState::Connecting) => "Connectant",
        Some(StreamState::Reconnecting) => "Reconnectant",
        Some(StreamState::Failed) => "Ha fallat",
        _ if saved => "Clau desada",
        _ => "Cap clau",
    };
    let service = dest.settings.service;
    let label = SERVICES
        .iter()
        .find(|(v, _)| *v == service)
        .map_or(service.id(), |(_, label)| *label);
    let name = if id == MAIN_DESTINATION {
        format!("{label} · Principal")
    } else if id == service.id() {
        label.to_owned()
    } else {
        format!("{label} · {id}")
    };
    let select = choice(
        format!("settings/stream/destination/{id}"),
        &name,
        selected,
        move |s| {
            if !selected {
                change(s, |d| d.broadcast.select(&id));
            }
        },
    )
    .grow(1.0)
    .shrink();
    let state = kit::muted(state).color(if status.is_some_and(StreamStatus::is_active) {
        kit::onair()
    } else {
        kit::dim()
    });
    let id = dest.id.clone();
    let on = dest.enabled;
    let enable = kit::toggle(
        format!("settings/stream/enable/{id}"),
        "Activat",
        on,
        move |s| {
            change(s, |d| {
                if let Some(stream) = stream_mut(d) {
                    if id == MAIN_DESTINATION {
                        stream.enabled = !on;
                    } else if let Some(extra) = stream.destinations.iter_mut().find(|x| x.id == id)
                    {
                        extra.enabled = !on;
                    }
                }
            })
        },
    )
    .label(format!("Retransmet a {name}"));
    let line = band().child(select).child(state).child(enable);
    let mut rows = vec![at("stream/destinations", line).named(name).lead()];
    if !selected {
        return rows;
    }
    let services = choices("stream/service", Some(service), SERVICES, set_service);
    rows.push(at("stream/service", setting("Servei", services)));
    let server = dest.settings.server.as_deref().unwrap_or_default();
    let placeholder = service.default_server().unwrap_or("rtmps://host/app");
    let on_server = |s: &mut App, text: String| {
        edit(s, |d| {
            let next = text.trim();
            if let Some((_, server)) = selected_fields(d) {
                *server = (!next.is_empty()).then(|| next.to_owned());
                d.broadcast.clear_input();
            }
        })
    };
    let field = if dest.settings.pasted_key().is_some() {
        kit::password("settings/stream/server", server, placeholder, on_server)
    } else {
        kit::field("settings/stream/server", server, placeholder, on_server)
    };
    let server = setting("Servidor", field.label("Servidor d’ingesta sense clau"));
    if server_ok(&dest.settings) {
        rows.push(at("stream/server", server));
        let mut key = vec![key_row(d, dest, saved)];
        if let Some(problem) = status
            .filter(|x| {
                canvas_key_account(editor.canvas, &x.id, x.service, Some(&x.server))
                    == dest.key_account
            })
            .and_then(|x| x.key_problem.as_deref())
            && !editor.saved.contains_key(&dest.key_account)
        {
            key.push(
                band().child(
                    kit::label(problem)
                        .color(kit::danger_color())
                        .wrap()
                        .shrink()
                        .grow(1.0),
                ),
            );
        }
        if let Some((url, label)) = dashboard(service) {
            let id = dest.id.clone();
            key.push(
                band().justify_end().child(kit::quiet(
                    format!("settings/key/open/{id}"),
                    format!("Obre el panell de {label} per copiar la clau"),
                    move |_s| crate::remote_camera::open_external(url),
                )),
            );
        }
        rows.push(at("stream/key", bands(key)));
    } else {
        let why = if service.requires_tls() {
            "Escriu un servidor RTMPS sense la clau de retransmissió."
        } else {
            "Escriu un servidor RTMP o RTMPS sense la clau de retransmissió."
        };
        let why = band().child(
            kit::label(why)
                .color(kit::accent())
                .wrap()
                .shrink()
                .grow(1.0),
        );
        rows.push(at("stream/server", bands([server, why])));
    }
    if let Some(extra) = stream.destinations.iter().find(|x| x.id == dest.id) {
        let mut own = overrides(d, extra);
        if !status.is_some_and(StreamStatus::is_active) {
            let id = dest.id.clone();
            own.push(band().justify_end().child(kit::quiet(
                "settings/stream/remove",
                "Elimina el destí",
                move |s| {
                    change(s, |d| {
                        if let Some(stream) = stream_mut(d) {
                            stream.destinations.retain(|x| x.id != id);
                            d.broadcast.select(MAIN_DESTINATION);
                        }
                    })
                },
            )));
        }
        rows.push(at("stream/own", bands(own)));
    }
    rows
}
fn overrides(d: &Draft, extra: &StreamDestination) -> Vec<El> {
    let mut rows = vec![toggle(
        "stream/own-bitrate",
        "Fes servir un bitrate de vídeo separat",
        extra.video_bitrate_kbps.is_some(),
        |d, on| {
            let bitrate = d
                .setup
                .stream_of(d.broadcast.canvas)
                .map(|s| s.video_bitrate_kbps);
            if let Some(extra) = extra_mut(d) {
                extra.video_bitrate_kbps = bitrate.filter(|_| on);
            }
        },
    )];
    if let Some(kbps) = extra.video_bitrate_kbps {
        rows.push(setting(
            "Bitrate de vídeo",
            units(
                number(
                    d,
                    Field("stream/own", "stream/own-rate", "Bitrate del destí"),
                    kbps,
                    200..=50_000,
                    |d, v| {
                        if let Some(extra) = extra_mut(d) {
                            extra.video_bitrate_kbps = Some(v);
                        }
                    },
                ),
                "kb/s",
            ),
        ));
    }
    rows.extend(resolution(d, true, extra.width, extra.height));
    rows
}

fn output(d: &Draft, stream: &StreamSettings) -> Group {
    let bitrate = number(
        d,
        Field("stream/bitrate", "stream/kbps", "Bitrate de vídeo"),
        stream.video_bitrate_kbps,
        200..=50_000,
        |d, v| {
            if let Some(stream) = stream_mut(d) {
                stream.video_bitrate_kbps = v;
            }
        },
    );
    let control = choices(
        "stream/control",
        Some(stream.rate_control()),
        [
            (RateControl::Constant, "Constant (CBR)"),
            (RateControl::Average, "Mitjà"),
        ],
        |d, v| {
            if let Some(stream) = stream_mut(d) {
                stream.rate_control = Some(v);
            }
        },
    );
    let audio = choices(
        "stream/audio",
        Some(stream.audio_bitrate_kbps),
        AUDIO_BITRATES.map(|v| (v, v.to_string())),
        |d, v| {
            if let Some(stream) = stream_mut(d) {
                stream.audio_bitrate_kbps = v;
            }
        },
    );
    let keyframe = number(
        d,
        Field("stream/keyframe", "stream/keyframe", "Interval de fotograma clau"),
        stream.keyframe_interval_seconds,
        1..=10,
        |d, v| {
            if let Some(stream) = stream_mut(d) {
                stream.keyframe_interval_seconds = v;
            }
        },
    );
    let size = resolution(d, false, stream.width, stream.height);
    let wizard = band()
        .child(
            kit::muted(
                "L’auxiliar analitza l’ordinador i la connexió i recomana bitrate, resolució i fps.",
            )
            .wrap()
            .shrink()
            .grow(1.0),
        )
        .child(kit::button(
            "settings/stream/wizard",
            "Auxiliar de configuració automàtica…",
            crate::wizard::open,
        ));
    let group = Group::new(
        "Sortida",
        [
            at(
                "stream/bitrate",
                setting("Bitrate de vídeo", units(bitrate, "kb/s")),
            ),
            at("stream/rate-control", setting("Control de taxa", control)),
            at("stream/audio", setting("Taxa de bits d’àudio (kb/s)", audio)),
            at(
                "stream/keyframe",
                setting("Interval de fotograma clau", units(keyframe, "s")),
            ),
            at("stream/size", bands(size)),
            at("stream/wizard", wizard),
        ],
    );
    let Some(canvas) = d.setup.canvas_of(d.broadcast.canvas) else {
        return group;
    };
    let (w, h) = stream.output_size((canvas.width, canvas.height));
    group.hint(format!("Envia {w}×{h}, vídeo H.264 i àudio AAC."))
}
fn dimensions(d: &mut Draft, extra: bool) -> Option<(&mut Option<u32>, &mut Option<u32>)> {
    if extra {
        let dest = extra_mut(d)?;
        Some((&mut dest.width, &mut dest.height))
    } else {
        let stream = stream_mut(d)?;
        Some((&mut stream.width, &mut stream.height))
    }
}

fn resolution(d: &Draft, extra: bool, width: Option<u32>, height: Option<u32>) -> Vec<El> {
    let (id, key) = if extra {
        ("stream/own", "stream/override")
    } else {
        ("stream/size", "stream/output")
    };
    let name = if extra {
        "Fes servir una resolució separada"
    } else {
        "Resolució de sortida personalitzada"
    };
    let mut rows = vec![toggle(key, name, width.is_some(), move |d, on| {
        let portrait = d
            .setup
            .canvas_of(d.broadcast.canvas)
            .is_some_and(|c| c.height > c.width);
        let (w, h) = if portrait { (720, 1280) } else { (1280, 720) };
        if let Some((width, height)) = dimensions(d, extra) {
            *width = on.then_some(w);
            *height = on.then_some(h);
        }
    })];
    if let (Some(width), Some(height)) = (width, height) {
        rows.push(setting(
            "Mida de sortida",
            size(
                number(
                    d,
                    Field(id, &format!("{key}/width"), "Amplada de la retransmissió"),
                    width,
                    16..=4096,
                    move |d, v| {
                        if let Some((w, _)) = dimensions(d, extra) {
                            *w = Some(v);
                        }
                    },
                ),
                number(
                    d,
                    Field(id, &format!("{key}/height"), "Alçada de la retransmissió"),
                    height,
                    16..=4096,
                    move |d, v| {
                        if let Some((_, h)) = dimensions(d, extra) {
                            *h = Some(v);
                        }
                    },
                ),
            ),
        ));
    }
    rows
}
