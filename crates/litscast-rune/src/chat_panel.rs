//! The chat dock: private Twitch chat from `chat_read`, styled like a chat
//! source and stored with the window layout. The person chooses channels in
//! `setup.chat`; the daemon stays the only reader of Twitch.

use std::collections::HashSet;

use litscast_protocol::ChatSource;
use litscast_protocol::api::Method;
use litscast_protocol::chat::{Item, Read, ReadParams, SiteState, SiteStatus};
use rune::{Align, Color, El, ScrollSpec, TextStyle, Tx, WakeKey, col, row};
use serde_json::{Value, json};

use crate::daemon::CallError;
use crate::{App, kit};

const WAKE: WakeKey = WakeKey::new(u64::from_be_bytes(*b"isochat1"));

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Alignment {
    Left,
    Center,
    Right,
}

impl Alignment {
    fn name(self) -> &'static str {
        match self {
            Self::Left => "Esquerra",
            Self::Center => "Centre",
            Self::Right => "Dreta",
        }
    }

    fn next(self) -> Self {
        match self {
            Self::Left => Self::Center,
            Self::Center => Self::Right,
            Self::Right => Self::Left,
        }
    }

    fn rune(self) -> Align {
        match self {
            Self::Left => Align::Start,
            Self::Center => Align::Center,
            Self::Right => Align::End,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Prefs {
    pub text_size: u32,
    pub max_messages: u32,
    pub name_colors: bool,
    pub hide_commands: bool,
    pub align: Alignment,
}

impl Default for Prefs {
    fn default() -> Self {
        Self {
            text_size: 13,
            max_messages: 15,
            name_colors: true,
            hide_commands: true,
            align: Alignment::Left,
        }
    }
}

impl Prefs {
    pub fn from_value(value: &Value) -> Self {
        let size = value["text_size"].as_u64().unwrap_or(13) as u32;
        let max = value["max_messages"].as_u64().unwrap_or(15) as u32;
        let align = match value["align"].as_str().unwrap_or("left") {
            "center" => Alignment::Center,
            "right" => Alignment::Right,
            _ => Alignment::Left,
        };
        Self {
            text_size: size.clamp(10, 24),
            max_messages: max.clamp(5, 50),
            name_colors: value["name_colors"].as_bool().unwrap_or(true),
            hide_commands: value["hide_commands"].as_bool().unwrap_or(true),
            align,
        }
    }

    pub fn to_value(self) -> Value {
        json!({
            "text_size": self.text_size,
            "max_messages": self.max_messages,
            "name_colors": self.name_colors,
            "hide_commands": self.hide_commands,
            "align": match self.align {
                Alignment::Left => "left",
                Alignment::Center => "center",
                Alignment::Right => "right",
            },
        })
    }
}

struct Msg {
    id: String,
    channel: String,
    author: String,
    color: Option<String>,
    text: String,
    paid: Option<String>,
    notice: Option<String>,
}

struct Draft {
    prefs: Prefs,
    channels: String,
    error: String,
}

#[derive(Default)]
pub struct State {
    msgs: Vec<Msg>,
    next: Option<u64>,
    sites: Vec<SiteStatus>,
    error: Option<String>,
    asking: bool,
    at: f64,
    draft: Option<Draft>,
}

fn channels_of(s: &App) -> Vec<String> {
    s.session
        .setup
        .as_ref()
        .map(|setup| setup.chat.channels.iter().map(|c| c.channel.clone()).collect())
        .unwrap_or_default()
}

pub fn open_settings(s: &mut App) {
    let channels = channels_of(s);
    s.chat_panel.draft = Some(Draft {
        prefs: s.layout.chat,
        channels: channels.join(", "),
        error: String::new(),
    });
    s.open_dialog("chat:settings", "");
}

fn apply_read(state: &mut State, read: Read) {
    if read.missed {
        state.msgs.clear();
    }
    for entry in read.entries {
        match entry.item {
            Item::Message(message) => {
                if state.msgs.iter().any(|m| m.id == message.id) {
                    continue;
                }
                state.msgs.push(Msg {
                    id: message.id,
                    channel: entry.channel,
                    author: message.author.name,
                    color: message.author.color,
                    text: message.text,
                    paid: message.paid,
                    notice: message.notice,
                });
            }
            Item::Removed(removed) => {
                if removed.all {
                    state.msgs.retain(|m| m.channel != entry.channel);
                    continue;
                }
                if !removed.ids.is_empty() {
                    state.msgs.retain(|m| {
                        m.channel != entry.channel || !removed.ids.contains(&m.id)
                    });
                }
                if let Some(author) = &removed.author {
                    state
                        .msgs
                        .retain(|m| m.channel != entry.channel || !m.author.eq_ignore_ascii_case(author));
                }
            }
        }
    }
    if state.msgs.len() > 200 {
        let drop = state.msgs.len() - 200;
        state.msgs.drain(..drop);
    }
    state.next = Some(read.next);
    state.sites = read.sites;
}

pub fn poll(s: &mut App, now: f64, tx: &mut Tx) -> bool {
    if !s.layout.visible.get(5).copied().unwrap_or(false) {
        return false;
    }
    tx.wake_at_key(WAKE, now + 0.5);
    if !s.connected() || s.session.setup.is_none() || s.chat_panel.asking || now < s.chat_panel.at
    {
        return false;
    }
    if channels_of(s).is_empty() {
        return false;
    }
    s.chat_panel.asking = true;
    s.chat_panel.at = now + 1.0;
    let params = ReadParams {
        after: s.chat_panel.next,
        limit: Some(100),
        wait_seconds: 0.0,
        sites: Vec::new(),
        parts: false,
    };
    s.call(Method::ChatRead(Some(params)), |s, result| {
        s.chat_panel.asking = false;
        if !s.connected() {
            return;
        }
        let parsed = result.and_then(|value| {
            serde_json::from_value::<Read>(value).map_err(|error| CallError {
                code: None,
                message: format!("Resposta inesperada del xat: {error}"),
            })
        });
        match parsed {
            Ok(read) => {
                s.chat_panel.error = None;
                apply_read(&mut s.chat_panel, read);
            }
            Err(error) => {
                s.chat_panel.error = Some(error.message);
                s.chat_panel.at = s.now + 2.0;
            }
        }
    });
    false
}

fn name_color(m: &Msg, prefs: &Prefs) -> Color {
    if prefs.name_colors
        && let Some(color) = m.color.as_deref().and_then(rune::hex)
    {
        return color;
    }
    kit::accent()
}

fn message(m: &Msg, prefs: &Prefs) -> El {
    let size = prefs.text_size as f32;
    let align = prefs.align.rune();
    let mut line = col()
        .w_full()
        .gap(0.0)
        .child(
            rune::text(&m.author)
                .key(format!("chat-panel/name/{}", m.id))
                .font(TextStyle::new((size - 2.0).max(10.0), 600.0).lh((size - 2.0).max(10.0) * 1.3))
                .color(name_color(m, prefs))
                .align(align)
                .w_full(),
        )
        .child(
            rune::text(&m.text)
                .key(format!("chat-panel/text/{}", m.id))
                .font(TextStyle::new(size, 400.0).lh(size * 1.32))
                .color(kit::ink())
                .wrap()
                .align(align)
                .w_full()
                .selectable(true),
        );
    if let Some(paid) = &m.paid {
        line = line.child(
            kit::muted(format!("★ {paid}"))
                .font(TextStyle::new((size - 3.0).max(10.0), 500.0))
                .color(kit::accent()),
        );
    }
    if let Some(notice) = &m.notice {
        line = line.child(
            kit::muted(notice)
                .font(TextStyle::new((size - 3.0).max(10.0), 400.0))
                .color(kit::dim())
                .wrap(),
        );
    }
    line
}

fn status_words(s: &App, channels: &[String]) -> String {
    if let Some(error) = &s.chat_panel.error {
        return error.clone();
    }
    if channels.is_empty() {
        return "Cap canal de Twitch configurat.".into();
    }
    let sites = &s.chat_panel.sites;
    if let Some(site) = sites.iter().find(|x| x.state == SiteState::Retrying) {
        return site
            .last_error
            .clone()
            .unwrap_or_else(|| "Reintentant la connexió amb Twitch…".into());
    }
    if sites.iter().any(|x| x.state == SiteState::Connecting) {
        return "Connectant amb Twitch…".into();
    }
    if sites.iter().any(|x| x.state == SiteState::Reading) {
        return "Encara no hi ha missatges.".into();
    }
    "Esperant el xat…".into()
}

pub fn dock(s: &App) -> El {
    let channels = channels_of(s);
    let subtitle = channels
        .iter()
        .map(|c| format!("twitch.tv/{c}"))
        .collect::<Vec<_>>()
        .join(" · ");
    let gear = kit::icon("chat:settings", "settings", "Personalitza el xat", |s| {
        s.layout.visible[5] = true;
        open_settings(s)
    });
    let mut header = row()
        .h(32.)
        .px(8.)
        .pl(12.)
        .items_center()
        .gap(6.)
        .fill(kit::header())
        .border_sides([0., 0., 1., 0.], kit::line())
        .child(
            kit::muted("Xat")
                .font(TextStyle::new(12., 500.).lh(16.))
                .shrink(),
        );
    if !subtitle.is_empty() {
        header = header.child(
            kit::muted(&subtitle)
                .font(TextStyle::new(10., 400.).lh(13.))
                .grow(1.)
                .min_w(0.)
                .truncate()
                .help(&subtitle),
        );
    } else {
        header = header.child(el_grow());
    }
    header = header.child(gear);

    let prefs = s.layout.chat;
    let mut body = col()
        .key("chat-panel-body")
        .w_full()
        .grow(1.)
        .min_h(0.)
        .min_w(0.)
        .clip_soft(0.);
    if channels.is_empty() {
        body = body
            .padding(10.)
            .child(kit::empty_state(
                "chat",
                "Cap canal de xat",
                "Personalitza el panell i tria un canal de Twitch.",
            ))
            .child(
                row()
                    .w_full()
                    .justify_end()
                    .pt(8.)
                    .child(kit::primary("chat:configure", "Configura el xat", |s| {
                        s.layout.visible[5] = true;
                        open_settings(s)
                    })),
            );
    } else {
        let messages: Vec<&Msg> = s
            .chat_panel
            .msgs
            .iter()
            .filter(|m| !(prefs.hide_commands && m.text.trim_start().starts_with('!')))
            .collect();
        if messages.is_empty() {
            body = body.padding(10.).child(
                kit::empty_state("chat", "Encara no hi ha missatges", status_words(s, &channels)),
            );
        } else {
            let mut list = col()
                .key("chat-panel-messages")
                .w_full()
                .gap(6.)
                .padding(10.);
            let start = messages.len().saturating_sub(prefs.max_messages as usize);
            for m in &messages[start..] {
                list.push_child(message(m, &prefs).key(format!("chat-panel/msg/{}", m.id)));
            }
            body = body.child(
                col()
                    .key("chat-panel-scroll")
                    .w_full()
                    .grow(1.)
                    .min_h(0.)
                    .scroll(ScrollSpec::stick_bottom())
                    .child(list),
            );
            if let Some(error) = &s.chat_panel.error {
                body = body.child(
                    col()
                        .w_full()
                        .px(10.)
                        .pb(6.)
                        .child(kit::muted(error).color(kit::danger_color()).wrap()),
                );
            }
        }
    }

    let mut footer = row()
        .h(30.)
        .px(8.)
        .pl(12.)
        .items_center()
        .gap(6.)
        .border_sides([1., 0., 0., 0.], kit::line());
    footer = footer.child(
        kit::muted(status_words(s, &channels))
            .font(TextStyle::new(10., 400.).lh(13.))
            .grow(1.)
            .min_w(0.)
            .truncate()
            .help(status_words(s, &channels)),
    );
    footer = footer.child(kit::quiet("chat:footer:configure", "Personalitza", |s| {
        open_settings(s)
    }));

    col()
        .key("dock:Chat")
        .role("region")
        .label("Xat")
        .w_full()
        .h_full()
        .shrink()
        .min_h(0.)
        .clip_soft(0.)
        .fill(kit::panel())
        .child(header)
        .child(body)
        .child(footer)
}

fn el_grow() -> El {
    rune::el().grow(1.)
}

fn setting_row(label: &str, control: El) -> El {
    row()
        .w_full()
        .center_y()
        .gap(8.)
        .child(kit::label(label).grow(1.).min_w(0.).wrap())
        .child(control)
}

fn step_button(key: &str, label: &str, action: impl Fn(&mut App) + 'static) -> El {
    kit::quiet(key, label, action).shrink_by(0.)
}

fn change_draft(s: &mut App, f: impl FnOnce(&mut Prefs)) {
    if let Some(d) = &mut s.chat_panel.draft {
        f(&mut d.prefs);
        d.error.clear();
    }
}

pub fn dialog(s: &App) -> Option<El> {
    if s.dialog != "chat:settings" {
        return None;
    }
    let d = s.chat_panel.draft.as_ref()?;
    let mut body = col().w_full().gap(10.);
    body = body.child(
        col().w_full().gap(5.).child(kit::muted("Canals de Twitch")).child(
            kit::field(
                "chat:channels",
                &d.channels,
                "twitch.tv/canal, twitch.tv/altre",
                |s, value| {
                    if let Some(d) = &mut s.chat_panel.draft {
                        d.channels = value;
                        d.error.clear();
                    }
                },
            )
            .select_all_on_focus(true),
        ),
    );
    body = body.child(
        kit::muted("Fins a 8 canals, separats per comes. Es guarden a la configuració del directe.")
            .wrap(),
    );
    body = body.child(setting_row(
        "Mida del text",
        row()
            .center_y()
            .gap(4.)
            .child(step_button("chat:size:less", "-", |s| {
                change_draft(s, |p| p.text_size = p.text_size.saturating_sub(1).max(10))
            }))
            .child(
                kit::label(format!("{} px", d.prefs.text_size))
                    .w(44.)
                    .align(Align::Center),
            )
            .child(step_button("chat:size:more", "+", |s| {
                change_draft(s, |p| p.text_size = (p.text_size + 1).min(24))
            })),
    ));
    body = body.child(setting_row(
        "Missatges visibles",
        row()
            .center_y()
            .gap(4.)
            .child(step_button("chat:max:less", "-", |s| {
                change_draft(s, |p| p.max_messages = p.max_messages.saturating_sub(5).max(5))
            }))
            .child(
                kit::label(format!("{}", d.prefs.max_messages))
                    .w(44.)
                    .align(Align::Center),
            )
            .child(step_button("chat:max:more", "+", |s| {
                change_draft(s, |p| p.max_messages = (p.max_messages + 5).min(50))
            })),
    ));
    body = body.child(kit::toggle(
        "chat:name-colors",
        "Noms amb el color de Twitch",
        d.prefs.name_colors,
        |s| change_draft(s, |p| p.name_colors = !p.name_colors),
    ));
    body = body.child(kit::toggle(
        "chat:hide-commands",
        "Amaga les ordres (!uptime, !comandes)",
        d.prefs.hide_commands,
        |s| change_draft(s, |p| p.hide_commands = !p.hide_commands),
    ));
    body = body.child(setting_row(
        "Alineació",
        kit::quiet("chat:align", d.prefs.align.name(), |s| {
            change_draft(s, |p| p.align = p.align.next())
        })
        .shrink_by(0.),
    ));
    if !d.error.is_empty() {
        body = body.child(
            kit::muted(&d.error)
                .color(kit::danger_color())
                .wrap()
                .w_full(),
        );
    }
    let footer = row()
        .w_full()
        .justify_end()
        .gap(8.)
        .child(kit::quiet("chat:cancel", "Cancel·la", App::close_dialog))
        .child(kit::primary("chat:save", "Desa", save));
    Some(kit::sheet("Personalitza el xat", 420., body, footer))
}

fn parse_channels(text: &str) -> Result<Vec<String>, String> {
    let mut channels = Vec::new();
    let mut seen = HashSet::new();
    for raw in text.split([',', ';', '\n']) {
        let raw = raw.trim();
        if raw.is_empty() {
            continue;
        }
        let login = ChatSource::new(raw)
            .login()
            .map_err(|_| format!("No és un canal de Twitch vàlid: {raw}. Escriu-lo com twitch.tv/nom."))?;
        if seen.insert(login.clone()) {
            channels.push(login);
        }
    }
    if channels.len() > 8 {
        return Err("Pots afegir com a màxim 8 canals de Twitch.".into());
    }
    Ok(channels)
}

fn save(s: &mut App) {
    let Some(d) = s.chat_panel.draft.as_ref() else {
        return;
    };
    let next_prefs = d.prefs;
    let channels = match parse_channels(&d.channels) {
        Ok(channels) => channels,
        Err(error) => {
            if let Some(d) = &mut s.chat_panel.draft {
                d.error = error;
            }
            return;
        }
    };
    let current: Vec<String> = s
        .session
        .setup
        .as_ref()
        .map(|setup| {
            setup
                .chat
                .channels
                .iter()
                .map(|c| c.channel.to_ascii_lowercase())
                .collect()
        })
        .unwrap_or_default();
    let changed = channels != current;
    if !changed {
        s.layout.chat = next_prefs;
        let _ = s.layout.save();
        s.chat_panel.draft = None;
        s.close_dialog();
        return;
    }
    let listed = channels
        .iter()
        .map(|channel| json!({"site": "twitch", "channel": channel}))
        .collect::<Vec<_>>();
    s.session.last_refusal = None;
    s.edit_then(json!({"chat": {"channels": listed}}), move |s, applied| {
        if applied {
            s.layout.chat = next_prefs;
            let _ = s.layout.save();
            if s.dialog == "chat:settings" {
                s.chat_panel.draft = None;
                s.close_dialog();
            }
        } else if s.dialog == "chat:settings" {
            let cause = s
                .session
                .last_refusal
                .take()
                .unwrap_or_else(|| "el motor no ha respost".into());
            if let Some(d) = &mut s.chat_panel.draft {
                d.error = format!("No s’ha pogut desar el xat. Causa: {cause}.");
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_channel_names_like_a_chat_source() {
        assert_eq!(
            parse_channels("Twitch.tv/Someone, @other, #Third").unwrap(),
            vec!["someone", "other", "third"]
        );
        assert_eq!(parse_channels("  ").unwrap(), Vec::<String>::new());
        assert!(parse_channels("not a channel").is_err());
        assert!(parse_channels("a,b,c,d,e,f,g,h,i").is_err());
    }

    #[test]
    fn preferences_round_trip_and_clamp() {
        let prefs = Prefs {
            text_size: 16,
            max_messages: 20,
            name_colors: false,
            hide_commands: false,
            align: Alignment::Right,
        };
        assert_eq!(Prefs::from_value(&prefs.to_value()), prefs);
        let clamped = Prefs::from_value(&json!({"text_size": 99, "max_messages": 1}));
        assert_eq!(clamped.text_size, 24);
        assert_eq!(clamped.max_messages, 5);
    }
}
