//! One action table for native Mac and Windows menus, the Linux menubar and
//! Search.
use rune::{El, Key, KeyEvent, MenuItem, Tx, col, row};

use crate::palette::Item;
use crate::{
    App, canvas, chat_panel, cues, diagnostics, history, hotkeys, kit, library, mixer, palette,
    projectors, properties, remote, remote_camera, scenes, settings, shows, sources, wizard,
};

pub(super) struct Entry {
    name: &'static str,
    run: fn(&mut App),
    /// "k" is ⌘K, and Ctrl+K off the Mac.
    keys: &'static str,
    more_keys: &'static str,
    /// Other words for it, for Search.
    also: &'static [&'static str],
    needs: Option<fn(&App) -> bool>,
    switch: Option<Switch>,
}

/// An entry with a check mark. The menu shows whether it is on; Search says
/// what choosing it does.
struct Switch {
    on: fn(&App) -> bool,
    turn: [&'static str; 2],
    is: [&'static str; 2],
}

const fn entry(name: &'static str, run: fn(&mut App)) -> Entry {
    Entry {
        name,
        run,
        keys: "",
        more_keys: "",
        also: &[],
        needs: None,
        switch: None,
    }
}

const fn switch(
    name: &'static str,
    run: fn(&mut App),
    on: fn(&App) -> bool,
    turn: [&'static str; 2],
    is: [&'static str; 2],
) -> Entry {
    Entry {
        switch: Some(Switch { on, turn, is }),
        ..entry(name, run)
    }
}

impl Entry {
    const fn keys(self, keys: &'static str) -> Self {
        Self { keys, ..self }
    }

    const fn also(self, also: &'static [&'static str]) -> Self {
        Self { also, ..self }
    }

    const fn needs(self, needs: fn(&App) -> bool) -> Self {
        Self {
            needs: Some(needs),
            ..self
        }
    }

    fn pressed(&self, e: &KeyEvent) -> bool {
        plain_command(e.mods)
            && [self.keys, self.more_keys].into_iter().any(|keys| {
                let bare = keys.strip_prefix("shift+");
                let key = bare.unwrap_or(keys).chars().next();
                key.is_some_and(|key| {
                    e.is_command(key) && (!key.is_alphabetic() || e.mods.shift == bare.is_some())
                })
            })
    }
}

/// No modifier beyond the platform's command key (and optionally Shift) is
/// held. On macOS `logo` is Command; elsewhere `ctrl` is.
pub(crate) fn plain_command(mods: rune::Mods) -> bool {
    let extra = if cfg!(target_os = "macos") {
        mods.ctrl
    } else {
        mods.logo
    };
    !mods.alt && !extra
}

pub(super) fn expand_home(folder: &str) -> std::path::PathBuf {
    #[cfg(windows)]
    let home =
        Some(litscast_protocol::api::home_folder()).filter(|home| !home.as_os_str().is_empty());
    #[cfg(not(windows))]
    let home = std::env::var_os("HOME")
        .filter(|home| !home.is_empty())
        .map(std::path::PathBuf::from);
    match (folder.strip_prefix('~'), home) {
        (Some(rest), Some(home))
            if rest.is_empty()
                || rest.starts_with('/')
                || (cfg!(windows) && rest.starts_with('\\')) =>
        {
            let rest = rest.trim_start_matches(|c| c == '/' || (cfg!(windows) && c == '\\'));
            if cfg!(windows) {
                litscast_protocol::api::home_join(rest)
            } else {
                home.join(rest)
            }
        }
        _ => std::path::PathBuf::from(folder),
    }
}

type Menu = (&'static str, &'static [Entry]);
fn recordings(s: &mut App) {
    let Some(setup) = &s.session.setup else {
        s.toast("Primer configura una carpeta d’enregistrament a Configuració.");
        return;
    };
    let folder = &setup.recording.folder;
    if !crate::engine::is_local() {
        s.toast(format!("Enregistraments al motor: {folder}"));
        return;
    }
    let path = expand_home(folder);
    if !path.is_dir() {
        s.toast("La carpeta d’enregistrament es crearà quan comenci la gravació.");
    } else if let Err(e) = rune::open_path(path.as_path()) {
        s.error(format!("No s’ha pogut obrir la carpeta d’enregistrament: {e}"));
    }
}

fn selected(s: &mut App) {
    let id = s
        .session
        .selected(|_, chain| chain.last()?.source.clone())
        .flatten();
    if let Some(id) = id {
        properties::open(s, &id);
    } else {
        s.toast("Selecciona una font per editar-ne les propietats.");
    }
}

fn has_selection(s: &App) -> bool {
    s.session.selection.is_some()
}

const SHOWN: [&str; 2] = ["Visible", "Ocult"];

const MENUS: &[Menu] = &[
    (
        "Fitxer",
        &[
            entry("Mostra els enregistraments", recordings).also(&[
                "open recording folder",
                "files",
                "output folder",
                "videos",
            ]),
            entry("Espectacles anteriors…", shows::open).also(&[
                "show log",
                "chapters",
                "timestamps",
                "previous streams",
                "vod",
            ]),
            entry("Afegeix una escena…", scenes::add)
                .keys("shift+n")
                .also(&["new scene", "create scene"]),
            entry("Afegeix una font…", sources::add).keys("shift+a").also(&[
                "new source",
                "create source",
                "webcam",
                "camera",
                "video capture device",
                "display capture",
                "screen capture",
                "window capture",
                "game capture",
                "microphone",
                "desktop audio",
                "browser source",
                "image",
                "media",
                "text",
                "alerts",
                "overlay",
            ]),
            entry("Perfils i col·leccions d’escenes…", library::open).also(&[
                "projects",
                "import from obs",
                "export",
                "duplicate profile",
            ]),
            entry("Motors remots…", remote::open).also(&[
                "remote",
                "connect to another computer",
                "server",
                "pair",
            ]),
            entry("Configuració…", settings::open).keys(",").also(&[
                "preferences",
                "options",
                "configuration",
            ]),
        ],
    ),
    (
        "Edició",
        &[
            entry("Desfés", App::undo).keys("z"),
            Entry {
                more_keys: "y",
                ..entry("Refés", App::redo).keys("shift+z")
            },
            entry("Historial…", history::open).also(&["versions", "restore", "changes", "backup"]),
            entry("Propietats de la font…", selected).needs(has_selection),
            entry("Propietats avançades d’àudio…", mixer::open).also(&[
                "audio monitoring",
                "sync offset",
                "balance",
                "audio tracks",
            ]),
            entry("Elimina la font seleccionada", sources::delete_selected)
                .also(&["delete source"])
                .needs(has_selection),
        ],
    ),
    (
        "Visualització",
        &[
            entry("Cerca…", palette::open).keys("k"),
            switch(
                "Mode estudi",
                |s| s.set_studio(!s.session.studio),
                |s| s.session.studio,
                ["Activa el mode estudi", "Desactiva el mode estudi"],
                ["Activat", "Desactivat"],
            )
            .also(&["preview and program"]),
            entry("Projectors i multivisió…", projectors::open).also(&[
                "fullscreen projector",
                "windowed projector",
                "second monitor",
            ]),
            switch(
                "Barra de fonts",
                |s| s.layout.transport ^= true,
                |s| s.layout.transport,
                ["Mostra la barra de fonts", "Oculta la barra de fonts"],
                SHOWN,
            ),
            switch(
                "Barra d’estat",
                |s| s.layout.status ^= true,
                |s| s.layout.status,
                ["Mostra la barra d’estat", "Oculta la barra d’estat"],
                SHOWN,
            ),
        ],
    ),
    (
        "Panells",
        &[
            switch(
                "Bloqueja els panells",
                |s| s.layout.locked ^= true,
                |s| s.layout.locked,
                ["Bloqueja els panells", "Desbloqueja els panells"],
                ["Bloquejats", "Desbloquejats"],
            ),
            entry("Reinicia els panells", |s| s.layout.reset_docks()).also(&["reset ui", "default layout"]),
            switch(
                "Escenes",
                |s| s.layout.visible[0] ^= true,
                |s| s.layout.visible[0],
                ["Mostra el panell d’escenes", "Oculta el panell d’escenes"],
                SHOWN,
            ),
            switch(
                "Fonts",
                |s| s.layout.visible[1] ^= true,
                |s| s.layout.visible[1],
                ["Mostra el panell de fonts", "Oculta el panell de fonts"],
                SHOWN,
            ),
            switch(
                "Mesclador d’àudio",
                |s| s.layout.visible[2] ^= true,
                |s| s.layout.visible[2],
                ["Mostra el panell del mesclador d’àudio", "Oculta el panell del mesclador d’àudio"],
                SHOWN,
            ),
            switch(
                "Transicions d’escenes",
                |s| s.layout.visible[3] ^= true,
                |s| s.layout.visible[3],
                ["Mostra el panell de transicions d’escenes", "Oculta el panell de transicions d’escenes"],
                SHOWN,
            ),
            switch(
                "Controls",
                |s| s.layout.visible[4] ^= true,
                |s| s.layout.visible[4],
                ["Mostra el panell de controls", "Oculta el panell de controls"],
                SHOWN,
            ),
            switch(
                "Xat",
                |s| s.layout.visible[5] ^= true,
                |s| s.layout.visible[5],
                ["Mostra el panell de xat", "Oculta el panell de xat"],
                SHOWN,
            ),
            entry("Personalitza el xat…", |s| {
                s.layout.visible[5] = true;
                chat_panel::open_settings(s);
            })
            .also(&["chat", "twitch", "panell", "dock"]),
            switch(
                "Estadístiques",
                |s| s.layout.visible[6] ^= true,
                |s| s.layout.visible[6],
                [
                    "Mostra el panell d’estadístiques",
                    "Oculta el panell d’estadístiques",
                ],
                SHOWN,
            )
            .also(&["stats", "rendiment", "fps", "lag", "cpu", "disc"]),
        ],
    ),
    (
        "Eines",
        &[
            entry("Auxiliar de configuració automàtica…", wizard::open).also(&[
                "setup",
                "optimize",
                "first run",
                "get started",
            ]),
            entry("Afegeix una pauta…", cues::open).also(&["timer", "schedule", "automatic scene switcher"]),
            entry("Control de càmeres externes…", remote_camera::open).also(&[
                "remote camera",
                "phone",
                "mobile",
                "invite",
                "camera link",
                "vdo.ninja",
                "control room",
            ]),
            entry("Permisos…", |s| {
                s.open_dialog("wizard:permissions", "")
            })
            .also(&[
                "camera access",
                "microphone access",
                "screen recording access",
            ]),
            entry("Dreceres de teclat…", hotkeys::open).also(&["keyboard shortcuts", "stream deck"]),
            entry("Diagnòstics…", diagnostics::open).also(&[
                "recovery",
                "logs",
                "report a problem",
                "help",
                "crash",
            ]),
        ],
    ),
];

/// Every menu entry but Search itself, for Search.
pub(crate) fn menu_actions(s: &App, out: &mut Vec<Item>) {
    for &(menu, entries) in MENUS {
        for entry in entries {
            let &Entry { name, run, .. } = entry;
            if name == "Cerca…" {
                continue;
            }
            let item = |title: &str, end: &str| {
                let id = format!("menu/{name}/choose/{end}");
                let item = Item::new(id, title, menu, run).also(entry.also);
                let item = item.when(entry.needs.is_none_or(|needs| needs(s)));
                if entry.keys.is_empty() {
                    item
                } else {
                    item.keys(entry.keys)
                }
            };
            if let Some(Switch { on, turn, is }) = &entry.switch {
                let on = on(s);
                out.push(item(turn[0], "on").unless(on, is[0]));
                out.push(item(turn[1], "off").unless(!on, is[1]));
            } else {
                out.push(item(name, "open"));
            }
        }
    }
}

fn run(s: &mut App, action: fn(&mut App)) {
    s.menu = None;
    if s.dialog.is_empty()
        && s.confirmation.is_none()
        && s.quit == super::Quit::Idle
        && !palette::is_open(s)
    {
        action(s);
    }
}

pub fn menus(mut app: rune::App<App>) -> rune::App<App> {
    if !cfg!(target_os = "linux") {
        for &(menu, entries) in MENUS {
            for &Entry {
                name,
                run: action,
                keys,
                ..
            } in entries
            {
                // Rune installs standard Undo/Redo in macOS Edit and routes
                // clicks back as ⌘Z/⇧⌘Z; adding ours would duplicate them.
                if cfg!(target_os = "macos") && menu == "Edició" && matches!(name, "Desfés" | "Refés") {
                    continue;
                }
                let mut item = MenuItem::with_action(name, move |s, _| run(s, action)).menu(menu);
                // The standard Edit menu has its own Undo and Redo keys.
                if menu != "Edició"
                    && let Ok(keys) = hotkeys::primary(keys).parse()
                {
                    item = item.key_equivalent(keys).keys_first();
                }
                app = app.menu_item(item);
            }
        }
    }
    app
}

const ITEM_WIDTH: f32 = 54.;
pub(super) const BAR_HEIGHT: f32 = 26.;

pub fn bar(s: &App) -> El {
    let mut bar = row()
        .key("menu")
        .role("menubar")
        .w_full()
        .h(BAR_HEIGHT)
        .fill(kit::chrome());
    for (index, &(title, _)) in MENUS.iter().enumerate() {
        let mut button = kit::quiet(format!("menu-{index}"), title, move |s| {
            s.menu = Some(index);
        })
        .w(ITEM_WIDTH)
        .px(5.)
        .h(BAR_HEIGHT);
        if s.menu == Some(index) {
            button = button.fill(kit::hover());
        }
        bar = bar.child(button);
    }
    bar
}

pub fn dropdown(index: usize, s: &App) -> El {
    let (title, entries) = MENUS[index];
    let mut menu = col()
        .key("dropdown")
        .label(title)
        .role("menu")
        .absolute(ITEM_WIDTH * index as f32, BAR_HEIGHT)
        .w(254.)
        .fill(kit::header())
        .padding(4.)
        .radius(4.)
        .border(1., kit::line())
        .instant_entrances()
        .modal(true, |s: &mut App| s.menu = None);
    for (n, entry) in entries.iter().enumerate() {
        let &Entry {
            name: label,
            run: action,
            keys,
            ..
        } = entry;
        let checked = entry.switch.as_ref().is_some_and(|x| (x.on)(s));
        let allowed = entry.needs.is_none_or(|ok| ok(s));
        let line = row()
            .key(format!("menu-{index}-{n}"))
            .w_full()
            .h(27.)
            .px(8.)
            .label(label)
            .role("menuitem")
            .center_y()
            .hover_fill(kit::hover())
            .on_press(move |s: &mut App| run(s, action))
            .child(kit::label(label))
            .child(rune::el().grow(1.));
        let line = if checked {
            line.child(kit::label("✓"))
        } else if keys.is_empty() {
            line
        } else {
            line.child(kit::muted(hotkeys::app_keys(keys)))
        };
        menu = menu.child(if allowed {
            line
        } else {
            line.disabled(true).inert().opacity(0.4)
        });
    }
    menu
}

pub fn key(s: &mut App, e: &KeyEvent, tx: &mut Tx) -> bool {
    if projectors::active(s) {
        if e.key == Key::Escape && e.mods.is_empty() {
            tx.close_window();
            return true;
        }
        return false;
    }
    if s.quit != super::Quit::Idle {
        return false;
    }
    if settings::key(s, e, tx) {
        return true;
    }
    if s.confirmation.is_some() || tx.text_focused() {
        return false;
    }
    if !s.dialog.is_empty() || s.menu.is_some() {
        return false;
    }
    let mut entries = MENUS.iter().flat_map(|(_, entries)| *entries);
    if let Some(entry) = entries.find(|entry| entry.pressed(e)) {
        (entry.run)(s);
    } else if e.mods.is_empty() && matches!(e.key, Key::Delete | Key::Backspace) {
        sources::delete_selected(s);
    } else if e.key == Key::Escape && s.session.selection.is_some() {
        if !canvas::leave_mask(s) {
            s.select("");
        }
    } else {
        return canvas::key(s, e);
    }
    true
}
