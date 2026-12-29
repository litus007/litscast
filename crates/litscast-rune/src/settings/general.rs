//! The setup itself, the preview, updates and what macOS allows.
use litscast_protocol::api::Method;
use litscast_protocol::devices::{Permission, PermissionKind};
use litscast_protocol::hello::EngineOs;

use super::rows::{Field, bands, button, choices, number, setting, toggle, units};
use super::{App, Draft, Group, PERMISSIONS, WIZARD, at, band, current, edit, engine, kit, leave};

pub(super) fn groups(s: &App, d: &Draft) -> Vec<Group> {
    let name = kit::field("settings/name", &d.setup.name, "Nom de la configuració", |s, text| {
        edit(s, |d| d.setup.name = text)
    })
    .label("Nom de la configuració");
    let mut setup = vec![at("general/name", setting("Nom", name))];
    let status = s.session.status.as_ref();
    if let Some(file) = status.and_then(|x| x.setup_file.as_ref()) {
        let path = kit::mono(file.path.display().to_string()).truncate_middle();
        setup.push(at("general/file", setting("Fitxer", path)));
    }
    let wizard = button("settings/wizard", format!("{}…", WIZARD.name), |s| {
        leave(s, WIZARD)
    });
    setup.push(at("general/wizard", setting("Configuració", wizard)));

    let snapping = toggle(
        "snapping",
        "Ajusta les fonts a les vores i al centre",
        d.preview.snapping,
        |d, on| d.preview.snapping = on,
    );
    let distance = number(
        d,
        Field("general/snap-distance", "snap-distance", "Distància d’ajust"),
        d.preview.distance,
        1..=40,
        |d, n| d.preview.distance = n,
    );
    let rate = choices(
        "preview-rate",
        Some(d.preview.limit_fps),
        [(false, "Igual que el llenç"), (true, "Fins a 30 fps")],
        |d, limit| d.preview.limit_fps = limit,
    );
    let mut groups = vec![
        Group::new("Configuració", setup),
        Group::new(
            "Previsualització",
            [
                at("general/snapping", snapping),
                at(
                    "general/snap-distance",
                    setting("Distància d’ajust", units(distance, "pt")),
                ),
                at("general/preview-rate", setting("Freqüència de fotogrames", rate)),
            ],
        ),
    ];
    if crate::update::available() {
        let now = button("settings/check-updates", "Comprova actualitzacions…", |_| {
            crate::update::check_now()
        });
        let mut rows = vec![setting("Litscast", now)];
        if crate::update::automatic_available() {
            rows.push(toggle(
                "auto-updates",
                "Comprova actualitzacions automàticament",
                d.updates,
                |d, on| d.updates = on,
            ));
        }
        groups.push(Group::new("Actualitzacions", [at("general/updates", bands(rows))]));
    }
    let review = button("settings/permissions", "Permisos…", |s| {
        leave(s, PERMISSIONS)
    });
    let allowed = band()
        .child(
            kit::muted(permissions(s))
                .wrap_anywhere()
                .shrink()
                .grow(1.0),
        )
        .child(review);
    groups.push(Group::new(
        "Permisos",
        [at("general/permissions", allowed)],
    ));
    groups
}

/// The Permissions window says what to do about each one.
fn permissions(s: &App) -> String {
    let Some(report) = &s.settings.permissions else {
        return if s.settings.checking {
            "Comprovant…".into()
        } else {
            "No s’ha pogut comprovar què pot fer servir Litscast.".into()
        };
    };
    let missing: Vec<_> = report
        .details
        .iter()
        .filter(|detail| !matches!(detail.state, Permission::Granted | Permission::Unknown))
        .map(|detail| detail.permission)
        .filter(|kind| {
            engine::os() != EngineOs::Windows
                || matches!(kind, PermissionKind::Camera | PermissionKind::Microphone)
        })
        .map(PermissionKind::label)
        .collect();
    if missing.is_empty() {
        "No hi ha res bloquejat.".into()
    } else {
        format!("Encara no permès: {}.", missing.join(", "))
    }
}

pub(super) fn check(s: &mut App) {
    if s.settings.checking || s.settings.permissions.is_some() {
        return;
    }
    s.settings.checking = true;
    let generation = s.settings.generation;
    s.call(Method::Permissions, move |s, result| {
        if !current(s, generation) {
            return;
        }
        s.settings.checking = false;
        s.settings.permissions = result
            .ok()
            .and_then(|value| serde_json::from_value(value).ok());
    });
}
