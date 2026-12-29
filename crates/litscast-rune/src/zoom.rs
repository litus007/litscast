//! Zoom to the mouse: beside Properties for the selected screen, in its
//! menu and in Search. What is zoomed is the engine's to say; the settings
//! are the source's own, in its Properties.
use std::time::Instant;

use litscast_protocol::Source;
use litscast_protocol::api::Method;
use litscast_protocol::hello::EngineOs;
use litscast_protocol::zoom::{MouseZoom, MouseZoomParams, MouseZoomed, ZOOM_AMOUNT, zoomable};
use rune::El;
use serde_json::{Value, json};

use crate::palette::Item;
use crate::{App, clock, engine, kit, model};

pub const WORDS: &[&str] = &[
    "magnify",
    "aproxima",
    "aproxima i segueix",
    "segueix el ratolí",
    "pointer",
    "cursor",
    "mostra els clics",
];

#[derive(Default)]
pub struct State {
    zoomed: Vec<String>,
    /// When the engine last said so by itself: an older status doesn't count.
    heard: Option<Instant>,
}

/// This engine can zoom `source`: a whole screen, on a Mac.
pub fn able(source: &Source) -> bool {
    engine::os() == EngineOs::Macos && zoomable(&source.kind)
}

pub fn on(s: &App, id: &str) -> bool {
    s.zoom.zoomed.iter().any(|zoomed| zoomed == id)
}

/// `status.zoomed`, as asked for at `asked`.
pub fn read(s: &mut App, zoomed: Vec<String>, asked: Instant) {
    if s.zoom.heard.is_none_or(|at| at < asked) {
        s.zoom.zoomed = zoomed;
    }
}

pub fn changed(s: &mut App, id: &str, on: bool) {
    s.zoom.heard = Some(clock::now());
    s.zoom.zoomed.retain(|zoomed| zoomed != id);
    if on {
        s.zoom.zoomed.push(id.to_owned());
    }
}

pub fn press(s: &mut App, id: &str) {
    let params = MouseZoomParams {
        source: id.to_owned(),
        on: Some(!on(s, id)),
    };
    s.call_now(Method::MouseZoom(params), |s, reply| {
        let zoomed = reply.map_err(|e| e.message).and_then(|value| {
            serde_json::from_value::<MouseZoomed>(value).map_err(|e| e.to_string())
        });
        match zoomed {
            Ok(zoomed) => changed(s, &zoomed.source, zoomed.on),
            Err(why) => s.error(format!("No s’ha pogut fer zoom: {why}")),
        }
    });
}

/// The selected source's button.
pub fn button(s: &App, source: &Source) -> Option<El> {
    if !able(source) {
        return None;
    }
    let (id, on) = (source.id.clone(), on(s, &source.id));
    let label = if on { "Allunya" } else { "Zoom al ratolí" };
    let button = kit::icon("transport-zoom", "zoom-in", label, move |s: &mut App| {
        if !s.pressed_twice("zoom") {
            press(s, &id);
        }
    })
    .size(30., 30.)
    .role("switch")
    .checked(on);
    Some(if on {
        button.fill(kit::selected()).border(1., kit::accent())
    } else {
        button
    })
}

/// What its menu says for it.
pub fn command(s: &App, source: &Source) -> Option<&'static str> {
    let label = if on(s, &source.id) {
        "Allunya"
    } else {
        "Zoom al ratolí"
    };
    able(source).then_some(label)
}

/// Two things, for Search: neither ever does the other.
pub fn actions(s: &App, out: &mut Vec<Item>) {
    let Some(setup) = s.session.setup.as_deref() else {
        return;
    };
    for source in setup.sources.iter().filter(|source| able(source)) {
        let zoomed = on(s, &source.id);
        let name = model::source_name(source);
        let subject = format!("source/{}/zoom", source.id);
        for (to, label, words, so) in [
            (true, format!("Zoom al ratolí a {name}"), 4, "Ampliat"),
            (false, format!("Allunya de {name}"), 3, "Sense zoom"),
        ] {
            let id = source.id.clone();
            out.push(
                Item::new(
                    format!("{subject}/{}", if to { "on" } else { "off" }),
                    label,
                    "Sources",
                    move |s| press(s, &id),
                )
                .live()
                .by_verb()
                .about(words)
                .also(WORDS)
                .bound_to(
                    &["source.zoom_to_mouse"],
                    vec![("source", source.id.clone())],
                )
                .unless(zoomed == to, so),
            );
        }
    }
}

/// The screen whose settings Settings leads to: the selected one if it is
/// one, else the first.
fn screen(s: &App) -> Option<&Source> {
    let setup = s.session.setup.as_deref()?;
    let selected = s
        .session
        .selected(|_, chain| chain.last()?.source.clone())
        .flatten();
    let selected = selected.and_then(|id| setup.source(&id));
    selected
        .filter(|source| able(source))
        .or_else(|| setup.sources.iter().find(|source| able(source)))
}

pub fn offered(s: &App) -> bool {
    screen(s).is_some()
}

pub fn open_settings(s: &mut App) {
    if let Some(id) = screen(s).map(|source| source.id.clone()) {
        crate::sources::open_properties(s, &id);
    }
}

/// How far, for the choice in Properties: the usual amounts, and whatever it
/// is set to.
pub fn amounts(now: f64) -> Vec<(Value, String)> {
    let mut amounts = vec![1.5, 2.0, 2.5, 3.0, 4.0];
    if ZOOM_AMOUNT.contains(&now) && !amounts.contains(&now) {
        amounts.push(now);
        amounts.sort_by(f64::total_cmp);
    }
    amounts
        .into_iter()
        .map(|amount| (json!(amount), format!("{amount}×")))
        .collect()
}

/// How a source being edited zooms, whatever is left out.
pub fn settings(source: &Value) -> MouseZoom {
    serde_json::from_value(source["mouse_zoom"].clone()).unwrap_or_default()
}
