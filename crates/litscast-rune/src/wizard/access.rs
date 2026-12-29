use litscast_protocol::SourceKind;
use litscast_protocol::api::{CheckStatus, Doctor, DoctorParams, Opened, RequestPermissionsParams};
use litscast_protocol::devices::{
    Permission, PermissionAction, PermissionDetail, PermissionKind as Kind, PermissionsReport,
};
use litscast_protocol::hello::EngineOs;

use super::{
    App, El, Method, Page, Tx, available, call, col, current, el, engine, go, guide, heading,
    in_use, kit, note, row, separate_call,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum From {
    Welcome,
    Guide,
    Devices,
    Goal,
    Standalone,
}

#[derive(Default)]
pub(super) struct State {
    report: Option<PermissionsReport>,
    checking: bool,
    next_check: f64,
    check_error: String,
    pub(super) x11: bool,
    pub(super) hints: Vec<String>,
    #[cfg(target_os = "linux")]
    pub(super) offer_codec: bool,
    pub(super) step: bool,
}

pub(super) fn open(s: &mut App, from: From) {
    go(s, Page::Permissions(from));
    refresh(s);
    if engine::os() == EngineOs::Linux {
        linux_checks(s);
    }
}

// Check first, without mounting a step that would disappear under the
// pointer on Windows. Once shown, the step stays put after a grant.
pub(super) fn start_guide(s: &mut App) {
    if engine::os() == EngineOs::Macos {
        s.wizard.access.step = true;
        open(s, From::Guide);
        return;
    }
    call(
        s,
        "Comprovant l’accés…",
        Method::Permissions,
        |s, report: PermissionsReport| {
            let blocked = report.details.iter().any(|d| {
                matches!(d.permission, Kind::Camera | Kind::Microphone)
                    && !matches!(d.state, Permission::Granted | Permission::Unknown)
            });
            let a = &mut s.wizard.access;
            a.step = blocked;
            a.report = Some(report);
            a.next_check = s.now + 1.;
            a.check_error.clear();
            if blocked {
                go(s, Page::Permissions(From::Guide));
            } else {
                guide::show_devices(s);
            }
            if engine::os() == EngineOs::Linux {
                linux_checks(s);
            }
        },
    );
}

fn refresh(s: &mut App) {
    if s.wizard.busy.is_some() || s.wizard.access.checking || !s.connected() {
        return;
    }
    let run = s.wizard.run;
    s.wizard.access.checking = true;
    s.call(Method::Permissions, move |s, reply| {
        if !current(s, run) {
            return;
        }
        let a = &mut s.wizard.access;
        a.checking = false;
        a.next_check = s.now + 1.;
        if !matches!(s.wizard.page, Page::Permissions(_)) || s.wizard.busy.is_some() {
            return;
        }
        let report = match reply.map_err(|e| e.message).and_then(|value| {
            serde_json::from_value::<PermissionsReport>(value).map_err(|e| e.to_string())
        }) {
            Ok(report) => report,
            Err(e) => {
                a.check_error = e;
                return;
            }
        };
        a.check_error.clear();
        a.report = Some(report);
    });
}

pub(super) fn poll(s: &mut App, now: f64, tx: &mut Tx) {
    const KEY: rune::WakeKey = rune::WakeKey::new(u64::from_be_bytes(*b"isoaccss"));
    if !s.connected() || s.wizard.busy.is_some() || s.wizard.access.checking {
        return;
    }
    if now >= s.wizard.access.next_check {
        refresh(s);
    } else {
        tx.wake_at_key(KEY, s.wizard.access.next_check);
    }
}

// Only run the local Debian package's verified downloader. A remote
// engine's suggested fix is text, never an executable or arguments.
#[cfg(target_os = "linux")]
const CODEC_INSTALLER: &str = "/usr/bin/litscast-openh264-install";

#[cfg(target_os = "linux")]
pub(super) fn can_download_codec() -> bool {
    engine::is_local()
        && std::env::var_os("LITSCAST_OPENH264").is_none()
        && std::path::Path::new(CODEC_INSTALLER).is_file()
}

#[cfg(target_os = "linux")]
pub(super) fn codec_offer() -> El {
    row().w_full().gap(12.).center_y()
        .child(note("OpenH264 Video Codec provided by Cisco Systems, Inc.\nPer a H.264 per programari i previsualitzacions en directe. Elimina’l amb litscast-openh264-install --remove.").grow(1.).min_w(0.))
        .child(kit::button("wizard/openh264", "Baixa OpenH264", |s| {
            if !s.wizard.access.offer_codec || !can_download_codec() {
                return;
            }
            super::background(s, "Baixant i verificant OpenH264…", || {
                let output = std::process::Command::new(CODEC_INSTALLER).output()?;
                if !output.status.success() {
                    let stderr = String::from_utf8_lossy(&output.stderr);
                    let reason = stderr.lines().rev().find(|line| !line.trim().is_empty())
                        .unwrap_or("Executa litscast-openh264-install per reintentar-ho.");
                    anyhow::bail!("No s’ha pogut instal·lar OpenH264: {reason}");
                }
                Ok(())
            }, |s, ()| {
                s.wizard.access.offer_codec = false;
                linux_checks(s);
            });
        }))
}

pub(super) fn linux_checks(s: &mut App) {
    let run = s.wizard.run;
    let params = DoctorParams {
        setup: None,
        folder: None,
    };
    s.call(Method::Doctor(Box::new(params)), move |s, reply| {
        if !current(s, run) { return; }
        let a = &mut s.wizard.access;
        a.hints.clear();
        #[cfg(target_os = "linux")]
        { a.offer_codec = false; }
        let Ok(report) = reply.map_err(|e| e.message)
            .and_then(|v| serde_json::from_value::<Doctor>(v).map_err(|e| e.to_string())) else {
            a.hints.push("No s’ha pogut comprovar la compartició de pantalla i el suport d’H.264. Revisa Diagnòstics abans de gravar.".into());
            return;
        };
        for check in report.checks {
            #[cfg(target_os = "linux")]
            if check.name == "còdec: OpenH264" && check.status != CheckStatus::Ok
                && check.fix.as_deref() == Some(CODEC_INSTALLER) && can_download_codec() {
                a.offer_codec = true;
                continue;
            }
            if check.name == "Portal ScreenCast" {
                a.x11 = check.status == CheckStatus::Ok && check.detail.starts_with("X11 ");
            }
            if check.status != CheckStatus::Ok && matches!(check.name.as_str(),
                "Portal ScreenCast" | "còdec: OpenH264" | "Captura i reproducció amb PipeWire") {
                a.hints.push(check.fix.unwrap_or(check.detail));
            }
        }
    });
}

fn request(s: &mut App, kind: Kind) {
    if !engine::is_local() || engine::os() != EngineOs::Macos {
        return;
    }
    let params = RequestPermissionsParams {
        permission: Some(kind),
    };
    separate_call(
        s,
        "Esperant macOS…",
        Method::RequestPermissions(Some(params)),
        |s, report: PermissionsReport| {
            s.wizard.access.report = Some(report);
            s.wizard.access.check_error.clear();
            s.wizard.access.next_check = s.now + 1.;
        },
    );
}

fn settings(s: &mut App, kind: Kind) {
    if !engine::is_local() {
        return;
    }
    call(
        s,
        "Obrint la configuració…",
        Method::OpenPermissionSettings { permission: kind },
        |s, _: Opened| s.wizard.access.next_check = s.now + 1.,
    );
}

fn restart(s: &mut App) {
    if !engine::is_local() || in_use(s) {
        return;
    }
    call(
        s,
        "Reiniciant el motor…",
        Method::ShutdownIfIdle,
        |s, _: serde_json::Value| {
            // The client's watcher reconnects and reloads the live setup.
            s.wizard.access.next_check = s.now + 1.5;
            s.wizard.access.report = None;
        },
    );
}

fn needed(s: &App, kind: Kind, report: &PermissionsReport) -> bool {
    let Some(setup) = &s.session.setup else {
        return kind != Kind::SystemAudio;
    };
    setup.sources.iter().any(|src| match src.kind {
        SourceKind::Display(_) | SourceKind::Window(_) | SourceKind::Application(_) => {
            kind == Kind::ScreenRecording
        }
        SourceKind::Camera(_) => kind == Kind::Camera,
        SourceKind::Microphone(_) => kind == Kind::Microphone,
        SourceKind::SystemAudio(_) | SourceKind::ApplicationAudio(_) => {
            if report.permissions.system_audio == Permission::Granted {
                kind == Kind::SystemAudio
            } else {
                kind == Kind::ScreenRecording
            }
        }
        _ => false,
    })
}

fn permission_row(s: &App, report: &PermissionsReport, d: &PermissionDetail) -> El {
    let kind = d.permission;
    let name = match kind {
        Kind::Camera => "Càmera",
        Kind::Microphone => "Micròfon",
        Kind::ScreenRecording => "Gravació de pantalla",
        Kind::SystemAudio => "Àudio del sistema",
    };
    let state = match d.state {
        Permission::Granted => "Permès",
        _ if d.action == PermissionAction::Restart => "Cal reiniciar",
        Permission::NotDetermined => "Encara no s’ha demanat",
        Permission::Denied => "Desactivat",
        Permission::NotGranted => "No permès",
        Permission::Restricted => "Bloquejat",
        Permission::Unknown => "Es comprova en capturar",
    };
    let mut line = row()
        .center_y()
        .gap(10.)
        .child(kit::title(name))
        .child(kit::muted(state).color(if d.state == Permission::Granted {
            kit::onair()
        } else {
            kit::dim()
        }))
        .child(el().grow(1.));
    let mut detail = if needed(s, kind, report) {
        d.needed_for.clone()
    } else if s.session.setup.is_some() {
        "Aquesta configuració no ho fa servir.".into()
    } else {
        "Opcional. Grava l’àudio d’aplicacions sense accés a la gravació de pantalla.".into()
    };
    if !matches!(d.state, Permission::Granted | Permission::Unknown) {
        let key = format!("wizard/access/{kind:?}");
        let app = if d.app.is_empty() {
            &report.app
        } else {
            &d.app
        };
        match d.action {
            PermissionAction::Request if engine::is_local() => {
                line = line.child(kit::button(key, "Permet…", move |s| request(s, kind)));
            }
            PermissionAction::OpenSettings => {
                detail = if engine::os() == EngineOs::Macos {
                    if d.denied_without_prompt {
                        format!(
                            "macOS no ha mostrat cap avís. Activa «{app}» a Privadesa i seguretat o actualitza Litscast."
                        )
                    } else {
                        format!("Activa «{app}» a Configuració del Sistema › Privadesa i seguretat.")
                    }
                } else {
                    d.next_step.clone().unwrap_or_else(|| {
                        format!(
                            "Permet que les aplicacions d’escriptori facin servir {} a Configuració de Windows.",
                            kind.label()
                        )
                    })
                };
                if engine::is_local() {
                    if engine::os() == EngineOs::Macos && kind == Kind::ScreenRecording {
                        line = line.child(kit::quiet(
                            "wizard/register-screen",
                            "No hi surt?",
                            move |s| request(s, kind),
                        ));
                    }
                    line = line.child(kit::button(key, "Obre la configuració", move |s| {
                        settings(s, kind)
                    }));
                }
            }
            PermissionAction::Restart => {
                detail = "L’accés està actiu. Reinicia el motor per fer-lo servir.".into();
                if engine::is_local() {
                    line = line.child(available(
                        kit::button(key, "Reinicia el motor", restart),
                        !in_use(s),
                    ));
                }
            }
            PermissionAction::AskAdministrator => {
                detail = d
                    .next_step
                    .clone()
                    .unwrap_or_else(|| "Només un administrador pot permetre l’accés.".into());
            }
            _ => {}
        }
    }
    col()
        .gap(4.)
        .py(8.)
        .px(10.)
        .fill(kit::inset())
        .child(line)
        .child(note(detail))
}

fn linux(s: &App, report: &PermissionsReport) -> El {
    let mut body = col()
        .gap(8.)
        .child(kit::title("Pantalles i finestres"))
        .child(note(if s.wizard.access.x11 {
            "Tria una pantalla o finestra al selector X11 de Litscast."
        } else {
            "Tria què vols compartir al diàleg de compartició de pantalla de l’escriptori."
        }))
        .child(kit::title("Micròfon i àudio d’escriptori"))
        .child(note(
            "Litscast fa servir PipeWire. No cal cap avís de permís.",
        ))
        .child(kit::title("Càmera"));
    match report.permissions.camera {
        Permission::Granted => body = body.child(note("L’accés a la càmera està permès.")),
        Permission::Denied | Permission::Restricted => {
            let command = "sudo usermod -aG video $USER";
            body = body.child(note("Inicia sessió a l’ordinador de gravació, o afegeix el teu usuari al grup video i torna a iniciar sessió."))
                .child(kit::mono(command).selectable(true));
            if engine::is_local() {
                body = body.child(
                    kit::button("wizard/copy-access", "Copia l’ordre", |_| {})
                        .on_press(move |_: &mut App, tx: &mut Tx| tx.copy(command)),
                );
            }
        }
        _ => body = body.child(note("No s’ha trobat cap càmera.")),
    }
    body.children(
        s.wizard
            .access
            .hints
            .iter()
            .map(|hint| note(hint).selectable(true)),
    )
}

pub(super) fn view(s: &App, from: From) -> (El, El) {
    let a = &s.wizard.access;
    let mut body = col()
        .gap(8.)
        .key("wizard/permission-list")
        .on_window_focus(|s: &mut App, focused, _| {
            if focused {
                refresh(s);
            }
        })
        .child(heading("Permisos de captura"));
    if !engine::is_local() {
        body = body.child(note("Canvia els permisos a l’ordinador de gravació. Aquesta finestra s’actualitzarà quan canviï l’accés."));
    }
    if !a.check_error.is_empty() {
        body = body.child(note(&a.check_error));
    }
    if let Some(report) = &a.report {
        if engine::os() == EngineOs::Linux {
            body = body.child(linux(s, report));
        } else {
            body = body.children(
                report
                    .details
                    .iter()
                    .filter(|d| {
                        engine::os() != EngineOs::Windows
                            || matches!(d.permission, Kind::Camera | Kind::Microphone)
                    })
                    .map(|d| permission_row(s, report, d)),
            );
        }
    } else if a.check_error.is_empty() {
        body = body.child(note("Comprovant l’accés…"));
    }
    let mut footer = row().w_full().center_y().gap(8.);
    if matches!(from, From::Guide) {
        footer = footer.child(kit::button("wizard/access-back", "Enrere", |s| {
            go(s, Page::Welcome)
        }));
    }
    footer = footer
        .child(kit::quiet("wizard/recheck", "Comprova-ho de nou", |s| {
            refresh(s);
            if engine::os() == EngineOs::Linux {
                linux_checks(s);
            }
        }))
        .child(el().grow(1.));
    footer = match from {
        From::Goal => footer.child(kit::primary("wizard/access-done", "Fet", |s| {
            go(s, Page::Goal)
        })),
        From::Welcome => footer.child(kit::primary("wizard/access-done", "Fet", |s| {
            go(s, Page::Welcome)
        })),
        From::Standalone => footer.child(kit::primary("wizard/access-done", "Fet", |s| {
            if s.connected() {
                s.load_devices();
            }
            s.close_dialog();
        })),
        From::Devices | From::Guide => footer.child(kit::primary(
            "wizard/access-next",
            "Continua",
            guide::show_devices,
        )),
    };
    (body, footer)
}
