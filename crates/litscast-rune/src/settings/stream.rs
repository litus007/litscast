//! Each canvas has its own destinations. Credentials go straight to the
//! engine's credential store, addressed by the same account as the encoder.
use std::collections::BTreeMap;

use litscast_protocol::api::{Method, StreamKeyParams, StreamKeyTarget, StreamStartParams};
use litscast_protocol::optimize::{SpeedTest, SpeedTestParams};
use litscast_protocol::stream::{
    AUDIO_BITRATES, Destination, MAIN_DESTINATION, MAX_DESTINATIONS, RateControl,
    StreamDestination, StreamService, StreamSettings, StreamState, StreamStatus,
    canvas_key_account, key_account,
};
use litscast_protocol::{CanvasId, Setup, VerticalCanvas};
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
    speed: Option<SpeedTest>,
    speed_for: String,
    speed_busy: bool,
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
        self.reset_speed();
    }

    fn clear_input(&mut self) {
        self.key = String::new();
        self.removing = false;
    }

    fn reset_speed(&mut self) {
        self.speed = None;
        self.speed_for.clear();
        self.speed_busy = false;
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

/// Posa un llenç vertical 9:16 que segueix les escenes principals i copia
/// la configuració del destí principal perquè només calgui posar-ne la clau.
fn enable_vertical(d: &mut Draft) {
    let Some(main) = d.setup.stream.clone() else {
        return;
    };
    if d.setup.vertical.is_none() {
        d.setup.vertical = Some(VerticalCanvas::default());
    }
    if let Some(vertical) = d.setup.vertical.as_mut()
        && vertical.stream.is_none()
    {
        let mut stream = main;
        stream.destinations.clear();
        vertical.stream = Some(stream);
    }
    d.broadcast.select_canvas(CanvasId::Vertical);
}

/// Perfils ràpids: ajusten el llenç i la retransmissió sense tocar les escenes.
fn profile(d: &mut Draft, kind: &str) {
    match kind {
        "simple" => {
            d.setup.canvas.width = 1280;
            d.setup.canvas.height = 720;
            d.setup.canvas.fps = 30;
            d.preview.limit_fps = false;
            if let Some(stream) = d.setup.stream.as_mut() {
                stream.video_bitrate_kbps = 4500;
                stream.audio_bitrate_kbps = 128;
            }
        }
        "hd" => {
            d.setup.canvas.width = 1920;
            d.setup.canvas.height = 1080;
            d.setup.canvas.fps = 60;
            d.preview.limit_fps = false;
            if let Some(stream) = d.setup.stream.as_mut() {
                stream.video_bitrate_kbps = 8000;
                stream.audio_bitrate_kbps = 160;
            }
        }
        "interview" => {
            d.setup.canvas.width = 1920;
            d.setup.canvas.height = 1080;
            d.setup.canvas.fps = 30;
            d.preview.limit_fps = false;
            if let Some(stream) = d.setup.stream.as_mut() {
                stream.video_bitrate_kbps = 6000;
                stream.audio_bitrate_kbps = 160;
            }
        }
        "vertical" => {
            let main = d.setup.stream.clone();
            let vertical = d
                .setup
                .vertical
                .get_or_insert_with(VerticalCanvas::default);
            vertical.width = 1080;
            vertical.height = 1920;
            vertical.fps = Some(30);
            if vertical.stream.is_none()
                && let Some(mut stream) = main
            {
                stream.destinations.clear();
                vertical.stream = Some(stream);
            }
            d.preview.limit_fps = false;
            d.broadcast.select_canvas(CanvasId::Vertical);
        }
        "low" => {
            d.setup.canvas.fps = d.setup.canvas.fps.min(24);
            if let Some(vertical) = d.setup.vertical.as_mut()
                && let Some(fps) = vertical.fps
            {
                vertical.fps = Some(fps.min(24));
            }
            d.preview.limit_fps = true;
            for canvas in d.setup.canvas_ids() {
                if let Some(stream) = slot(&mut d.setup, canvas).and_then(|s| s.as_mut()) {
                    stream.video_bitrate_kbps = stream.video_bitrate_kbps.min(3500);
                }
            }
        }
        _ => {}
    }
}

fn reconnect(s: &mut App, canvas: CanvasId) {
    if s.session.busy_stream || s.session.busy_canvas_stream {
        return;
    }
    let params = (!canvas.is_main()).then_some(StreamStartParams {
        canvas,
        ..Default::default()
    });
    s.settings.error.clear();
    s.call(Method::StreamStop(params), move |s, result| {
        if let Err(error) = result {
            s.settings.error = format!("No s’ha pogut aturar la retransmissió: {}", error.message);
            return;
        }
        let params = (!canvas.is_main()).then_some(StreamStartParams {
            canvas,
            ..Default::default()
        });
        s.call(Method::StreamStart(params), move |s, result| {
            match result {
                Ok(_) => {
                    s.toast("Retransmissió reiniciada");
                    s.refresh_status();
                }
                Err(error) => {
                    s.settings.error =
                        format!("No s’ha pogut reiniciar la retransmissió: {}", error.message);
                }
            }
        });
    });
}

fn test_upload(
    s: &mut App,
    canvas: CanvasId,
    destination: String,
    settings: StreamSettings,
) {
    if settings.service == StreamService::Custom {
        let dest = destination.clone();
        let copy = settings.clone();
        s.confirm(
            "Vols provar aquest servidor personalitzat?",
            "Litscast enviarà uns segons de vídeo de farciment. Si el servidor reenvia a un servei en directe, els espectadors el podran veure.",
            move |s| test_upload_confirmed(s, canvas, dest, copy, true),
        );
        return;
    }
    test_upload_confirmed(s, canvas, destination, settings, false);
}

fn test_upload_confirmed(
    s: &mut App,
    canvas: CanvasId,
    destination: String,
    settings: StreamSettings,
    allow_live: bool,
) {
    if s.settings.applying {
        return;
    }
    let Some(d) = s.settings.draft.as_mut() else {
        return;
    };
    if d.broadcast.speed_busy {
        return;
    }
    d.broadcast.speed_busy = true;
    d.broadcast.speed = None;
    d.broadcast.speed_for.clone_from(&destination);
    s.settings.error.clear();
    let params = SpeedTestParams {
        destination: (destination != MAIN_DESTINATION).then_some(destination.clone()),
        canvas,
        service: Some(settings.service),
        server: settings.server.clone(),
        seconds: None,
        allow_live,
    };
    s.call(Method::SpeedTest(Box::new(params)), move |s, result| {
        let Some(d) = s.settings.draft.as_mut() else {
            return;
        };
        d.broadcast.speed_busy = false;
        match result.and_then(|value| {
            serde_json::from_value::<SpeedTest>(value).map_err(|error| {
                crate::daemon::CallError {
                    message: format!("Resposta inesperada del motor: {error}"),
                    code: None,
                }
            })
        }) {
            Ok(speed) => d.broadcast.speed = Some(speed),
            Err(error) => s.settings.error = format!("No s’ha pogut provar la pujada: {}", error.message),
        }
    });
}

fn profiles_group() -> Group {
    let row = row()
        .gap(6.0)
        .child(kit::quiet("settings/profile/simple", "Directe senzill", |s| {
            change(s, |d| profile(d, "simple"))
        }))
        .child(kit::quiet("settings/profile/hd", "1080p60", |s| {
            change(s, |d| profile(d, "hd"))
        }))
        .child(kit::quiet("settings/profile/interview", "Entrevista 2 càmeres", |s| {
            change(s, |d| profile(d, "interview"))
        }))
        .child(kit::quiet("settings/profile/vertical", "Vertical TikTok", |s| {
            change(s, |d| profile(d, "vertical"))
        }))
        .child(kit::quiet("settings/profile/low", "Mode estalvi", |s| {
            change(s, |d| profile(d, "low"))
        }));
    Group::new("Perfils", [at("stream/profiles", band().child(row))])
        .hint("Ajusten el llenç i la retransmissió sense tocar les escenes. Es desen en aplicar la configuració.")
        .hint("Entrevista 2 càmeres prepara 1080p i 6000 kb/s; després pots crear les escenes amb Control de càmeres externes. El mode estalvi baixa a 24 fps, 30 fps de previsualització i 3500 kb/s.")
}

fn health_group(s: &App, d: &Draft) -> Option<Group> {
    let canvas = d.broadcast.canvas;
    let statuses = statuses(s, canvas);
    let live = statuses.iter().any(StreamStatus::is_active);
    let mut rows = Vec::new();
    if let Some(cpu) = s.session.status.as_ref().and_then(|x| x.cpu_percent) {
        rows.push(at(
            "stream/health",
            setting("CPU del motor", kit::label(format!("CPU {cpu:.0}%"))),
        ));
    }
    for status in statuses.iter().filter(|x| x.is_active()) {
        let mut parts = vec![format!("{:.0}/{:.0} kb/s", status.video_kbps, status.target_video_kbps)];
        if status.dropped_frames > 0 {
            parts.push(format!("{} fotogrames perduts", status.dropped_frames));
        }
        if status.reconnects > 0 {
            parts.push(format!("{} reconnexions", status.reconnects));
        }
        if status.congestion > 0.05 {
            parts.push(format!("{:.0}% congestió", 100.0 * status.congestion));
        }
        let mut line = kit::label(parts.join(" · "));
        if let Some(warning) = &status.bitrate_warning {
            line = kit::label(warning).color(kit::danger_color());
        } else if let Some(error) = &status.last_error {
            line = kit::label(error).color(kit::danger_color());
        }
        rows.push(at("stream/health", band().child(line.grow(1.0).shrink().wrap_anywhere())));
    }
    let selected = d
        .setup
        .stream_of(canvas)
        .and_then(|stream| {
            let id = if d.broadcast.destination.is_empty() {
                MAIN_DESTINATION
            } else {
                d.broadcast.destination.as_str()
            };
            stream
                .resolve_canvas(canvas)
                .into_iter()
                .find(|x| x.id == id)
                .map(|x| (x.id, x.settings.clone()))
        });
    if let Some((id, settings)) = selected {
        let mut actions = row().gap(6.0);
        actions = actions.child(kit::quiet(
            "settings/stream/speedtest",
            if d.broadcast.speed_busy {
                "Provant la pujada…"
            } else {
                "Prova la pujada i la clau"
            },
            move |s| test_upload(s, canvas, id.clone(), settings.clone()),
        ));
        if live {
            actions = actions.child(kit::quiet(
                "settings/stream/reconnect",
                "Reconnecta el directe",
                move |s| reconnect(s, canvas),
            ));
        }
        rows.push(at("stream/health", band().justify_end().child(actions)));
    }
    if let Some(speed) = &d.broadcast.speed {
        let text = if speed.measured {
            let up = speed.upload_kbps.unwrap_or(speed.recommended_kbps);
            format!(
                "Pujada {:.1} Mb/s · recomana {} kb/s{}",
                f64::from(up) / 1000.0,
                speed.recommended_kbps,
                if speed.capped { " (mesura limitada)" } else { "" }
            )
        } else {
            format!(
                "No s’ha pogut mesurar la pujada: {}",
                speed.reason.as_deref().unwrap_or("sense resposta del servidor")
            )
        };
        rows.push(at(
            "stream/health",
            band().child(
                kit::muted(text)
                    .grow(1.0)
                    .shrink()
                    .min_w(0.0)
                    .wrap_anywhere(),
            ),
        ));
    }
    if rows.is_empty() {
        return None;
    }
    Some(Group::new("Salut del directe", rows).hint(
        "Mesura el bitrate enviat, els fotogrames perduts, les reconnexions i la CPU del motor. La prova de pujada comprova la clau i l’upload abans d’emetre.",
    ))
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
    let mut groups = vec![profiles_group()];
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
        groups.push(Group::new("Destins", rows));
        groups.extend(health_group(s, d));
        return groups;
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
    if canvas.is_main()
        && !live
        && d
            .setup
            .vertical
            .as_ref()
            .is_none_or(|vertical| vertical.stream.is_none())
    {
        let button = kit::button(
            "settings/stream/vertical",
            "Retransmet també en vertical (9:16)",
            |s| change(s, enable_vertical),
        );
        rows.push(at("stream/vertical", setting("Vertical simultani", button)));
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
    groups.push(places);
    groups.push(output(d, stream));
    groups.extend(health_group(s, d));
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
        if let Some(group) = groups.iter_mut().find(|g| g.title == "Sortida") {
            group.push(at("stream/remove", remove));
        }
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
