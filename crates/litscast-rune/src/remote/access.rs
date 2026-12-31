//! The listener, client grants and allowed folders belong to the engine.
//! Only presence can be queried from a window controlling another machine.
use std::net::SocketAddr;
use std::time::{SystemTime, UNIX_EPOCH};

use litscast_protocol::api::Method;
use litscast_protocol::remote::{
    DEFAULT_PORT, RemotePairWindow, RemotePeer, RemoteRevokeParams, RemoteStatus,
};
use litscast_protocol::roots::{FolderRoots, FolderRootsSetParams};
use rune::{El, FileDialogOptions, SecretString, Tx, col, row};
use serde::de::DeserializeOwned;

use super::{THIS_MACHINE, available, group, line, note, picker, problem, removal};
use crate::{App, daemon::Link, engine, kit};

#[derive(Default)]
pub(super) struct Access {
    connected: bool,
    status: Option<RemoteStatus>,
    clients: Option<Vec<RemotePeer>>,
    folders: Option<FolderRoots>,
    code: Option<Code>,
    notice: Option<String>,
    error: Option<String>,
    pending: usize,
    saving: bool,
    refresh_at: f64,
    copy_identity: bool,
    pick_folder: bool,
}

struct Code {
    digits: SecretString,
    expires: f64,
    seconds: u32,
}

impl Access {
    pub(super) fn identity_id(&self) -> Option<&str> {
        self.status
            .as_ref()?
            .identity
            .as_ref()
            .map(|identity| identity.id.as_str())
    }
}

fn current(s: &App, generation: u64) -> bool {
    s.dialog == "remote" && s.remote.generation == generation && s.connected()
}

fn request<T: DeserializeOwned + 'static>(
    s: &mut App,
    method: Method,
    apply: impl FnOnce(&mut App, T) + 'static,
) {
    if s.headless
        || !s.connected()
        || s.dialog != "remote"
        || (!engine::is_local() && !matches!(method, Method::RemoteClients))
    {
        return;
    }
    let write = !matches!(
        method,
        Method::RemoteStatus | Method::RemoteClients | Method::FolderRoots
    );
    if write {
        if s.remote.access.saving {
            return;
        }
        // A read issued before the change mustn't overwrite its reply, or
        // clear a newly displayed code because pairing wasn't open yet.
        s.remote.generation = s.remote.generation.wrapping_add(1);
        s.remote.access.pending = 0;
        s.remote.access.saving = true;
        s.remote.access.error = None;
    }
    let generation = s.remote.generation;
    s.remote.access.pending += 1;
    s.call(method, move |s, reply| {
        if s.dialog != "remote" || generation != s.remote.generation {
            return;
        }
        s.remote.access.pending -= 1;
        if write {
            s.remote.access.saving = false;
        }
        if !s.connected() {
            s.remote.generation = s.remote.generation.wrapping_add(1);
            s.remote.access = Access::default();
            s.remote.confirm = None;
            return;
        }
        match reply {
            Ok(value) => match serde_json::from_value(value) {
                Ok(data) => apply(s, data),
                Err(_) => s.remote.access.error = Some("Resposta inesperada del motor.".into()),
            },
            Err(error) if write => s.error(error.message),
            Err(error) => s.remote.access.error = Some(error.message),
        }
    });
}

fn clients(s: &mut App) {
    request(s, Method::RemoteClients, |s, peers| {
        s.remote.access.clients = Some(peers)
    });
}

fn status(s: &mut App, status: RemoteStatus) {
    let enabled = status.enabled;
    let access = &mut s.remote.access;
    if !enabled {
        s.remote.confirm = None;
        access.code = None;
        access.notice = None;
        access.clients = None;
        access.folders = None;
    } else if !status.pairing_open && access.code.take().is_some() {
        access.notice =
            Some("Aquest codi ja s’ha fet servir. Comprova els ordinadors aparellats o mostra’n un de nou.".into());
    }
    access.status = Some(status);
    if enabled {
        clients(s);
        request(s, Method::FolderRoots, |s, roots| {
            s.remote.access.folders = Some(roots)
        });
    }
}

pub(super) fn start(s: &mut App) {
    if !s.headless && s.connected() {
        s.remote.access.connected = true;
        refresh(s, s.now);
    }
}

fn refresh(s: &mut App, now: f64) {
    let access = &mut s.remote.access;
    access.error = None;
    access.refresh_at = now + if access.code.is_some() { 2.0 } else { 10.0 };
    if engine::is_local() {
        request(s, Method::RemoteStatus, status);
    } else {
        clients(s);
    }
}

fn publicly_bound(address: SocketAddr) -> bool {
    !address.ip().is_unspecified() && !picker::local_ip(address.ip())
}

fn begin_pairing(s: &mut App) {
    let Some(st) = &s.remote.access.status else {
        return;
    };
    if !engine::is_local() || !st.running || s.remote.access.saving {
        return;
    }
    if let Some(address) = st.address.as_deref().and_then(|a| a.parse().ok())
        && publicly_bound(address)
    {
        let generation = s.remote.generation;
        s.confirm(
            "Vols aparellar-te en una adreça pública?",
            format!("Aquest motor escolta a {address}. No es recomana aparellar-se per internet."),
            move |s| {
                if current(s, generation)
                    && s.remote.access.status.as_ref().is_some_and(|st| st.running
                        && st.address.as_deref().and_then(|a| a.parse::<SocketAddr>().ok()) == Some(address))
                {
                    show_code(s);
                }
            },
        );
    } else {
        show_code(s);
    }
}

fn show_code(s: &mut App) {
    request(s, Method::RemotePairBegin, |s, window: RemotePairWindow| {
        let seconds = window.expires_in_seconds;
        let access = &mut s.remote.access;
        access.notice = None;
        access.code = Some(Code {
            digits: SecretString::new(window.code),
            expires: s.now + f64::from(seconds),
            seconds,
        });
        access.refresh_at = s.now + 2.0;
    });
}

fn update_folders(s: &mut App, folders: Option<Vec<String>>) {
    request(
        s,
        Method::FolderRootsSet(FolderRootsSetParams { folders }),
        |s, roots| {
            s.remote.access.folders = Some(roots);
        },
    );
}

/// Recording and read-only font roots are added by the daemon, never
/// included in an editable list that could grant write access to them.
fn chosen(roots: &FolderRoots) -> Vec<String> {
    roots
        .roots
        .iter()
        .filter(|r| !r.read_only && matches!(r.why.as_str(), "chosen" | "default"))
        .map(|r| r.path.to_string_lossy().into_owned())
        .collect()
}

fn add_folder(s: &App, tx: &mut Tx) {
    let generation = s.remote.generation;
    let options = FileDialogOptions {
        title: "Afegeix una carpeta".into(),
        confirm_label: Some("Afegeix".into()),
        ..FileDialogOptions::default()
    };
    tx.open_folder(options, move |s: &mut App, result, _| {
        if !current(s, generation) || !engine::is_local() {
            return;
        }
        let path = match result {
            Ok(Some(path)) => path,
            Ok(None) => return,
            Err(e) => return s.error(format!("No s’ha pogut triar una carpeta: {e}")),
        };
        let Some(path) = path.to_str() else {
            return s.error("Tria una carpeta amb un camí UTF-8 vàlid.");
        };
        if let Some(roots) = &s.remote.access.folders {
            let mut folders = chosen(roots);
            if !folders.iter().any(|f| f == path) {
                folders.push(path.into());
                update_folders(s, Some(folders));
            }
        }
    });
}

pub(super) fn poll(s: &mut App, now: f64, tx: &mut Tx) -> bool {
    let connected = s.connected();
    let mut changed = connected != s.remote.access.connected;
    if changed {
        s.remote.generation = s.remote.generation.wrapping_add(1);
        s.remote.access = Access {
            connected,
            ..Access::default()
        };
        s.remote.confirm = None;
    }
    if !connected {
        tx.cancel_wake(super::WAKE);
        return changed;
    }
    if std::mem::take(&mut s.remote.access.pick_folder) && engine::is_local() {
        add_folder(s, tx);
    }
    let access = &mut s.remote.access;
    if std::mem::take(&mut access.copy_identity)
        && let Some(identity) = access.status.as_ref().and_then(|st| st.identity.as_ref())
    {
        tx.copy_then(identity.id.clone(), |s: &mut App, result, _| match result {
            Ok(()) => s.toast("Identitat copiada"),
            Err(_) => s.error("No s’ha pogut copiar la identitat del motor."),
        });
    }
    let mut due = f64::INFINITY;
    if let Some(code) = &mut access.code {
        let seconds = (code.expires - now).ceil().max(0.0) as u32;
        changed |= seconds != code.seconds;
        if seconds == 0 {
            access.code = None;
            access.notice = Some("El codi ha caducat. Mostra’n un de nou per aparellar-te.".into());
            changed = true;
        } else {
            code.seconds = seconds;
            due = code.expires - f64::from(seconds - 1);
        }
    }
    if access.pending == 0 {
        if now >= access.refresh_at {
            refresh(s, now);
        }
        due = due.min(s.remote.access.refresh_at);
    }
    tx.wake_at_key(super::WAKE, due);
    changed
}

pub(super) fn toggle(s: &App) -> El {
    let access = &s.remote.access;
    let on = access.status.as_ref().is_some_and(|st| st.enabled);
    let control = kit::toggle(
        "remote-allow",
        "Permet que altres ordinadors controlin aquest",
        on,
        move |s| {
            let method = if on {
                Method::RemoteDisable
            } else {
                Method::RemoteEnable(None)
            };
            request(s, method, status);
        },
    )
    .help("Desactivar-ho desconnecta tots els clients remots.");
    available(
        control,
        s.connected() && access.status.is_some() && !access.saving,
    )
}

fn last_seen(peer: &RemotePeer) -> String {
    let Some(at) = peer.last_seen else {
        return "Mai connectat".into();
    };
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    let ago = match now.saturating_sub(at) {
        0..60 => "fa un moment".into(),
        n @ 60..3600 => format!("fa {} min", n / 60),
        n @ 3600..86400 => format!("fa {} h", n / 3600),
        86400..172800 => "fa 1 dia".into(),
        n => format!("fa {} dies", n / 86400),
    };
    format!("Vist per última vegada {ago}")
}

fn peers(s: &App, local: bool) -> El {
    let access = &s.remote.access;
    let mut body = group(if local {
        "Ordinadors aparellats"
    } else {
        "Ordinadors connectats"
    });
    let Some(clients) = &access.clients else {
        return body.child(note("Comprovant les connexions…"));
    };
    let mut any = false;
    for peer in clients {
        let connected = peer.connections.unwrap_or(0) > 0;
        if !local && !connected {
            continue;
        }
        any = true;
        let mut item = line()
            .child(
                kit::label(&peer.name)
                    .grow(1.0)
                    .truncate_fade()
                    .help(&peer.id),
            )
            .child(if connected {
                kit::label("Connectat ara").color(kit::onair())
            } else {
                kit::muted(last_seen(peer))
            });
        if local {
            let id = peer.id.clone();
            let button = removal(
                s,
                format!("remote-revoke-{id}"),
                "Revoca",
                &peer.name,
                move |s| {
                    request(
                        s,
                        Method::RemoteRevoke(RemoteRevokeParams {
                            client_id: id.clone(),
                        }),
                        |s, clients| {
                            s.remote.access.clients = Some(clients);
                            s.remote.access.refresh_at = 0.0;
                            s.toast("Accés revocat");
                        },
                    );
                },
            );
            item = item.child(available(button, !access.saving));
        }
        body = body.child(item);
    }
    if !any {
        body = body.child(if local {
            kit::empty_state(
                "link",
                "Encara no hi ha ordinadors aparellats",
                "Aparella'n un amb el codi de sota i podrà controlar aquest motor.",
            )
        } else {
            kit::empty_state(
                "link",
                "Cap ordinador connectat",
                "Els ordinadors aparellats apareixeran aquí quan es connectin.",
            )
        });
    } else if local {
        body = body.child(note("Els ordinadors aparellats poden gravar, retransmetre i canviar la configuració. Revocar l’accés els desconnecta immediatament."));
    }
    body
}

fn folders(s: &App, roots: &FolderRoots) -> El {
    let mut body = group("Carpetes que altres ordinadors poden fer servir");
    for root in &roots.roots {
        let why = match root.why.as_str() {
            "chosen" => "Triades",
            "default" => "Per defecte",
            "recordings" => "Gravacions",
            "fonts" => "Tipus de lletra (només lectura)",
            other => other,
        };
        let path = root.path.to_string_lossy().into_owned();
        let mut item = line()
            .child(kit::muted(why).w(112.0))
            .child(kit::mono(&path).grow(1.0).truncate_middle().help(&path));
        if !root.read_only && matches!(root.why.as_str(), "chosen" | "default") {
            item = item.child(kit::icon(
                format!("remote-remove-{path}"),
                "x",
                format!("Elimina {path}"),
                move |s| {
                    if let Some(roots) = &s.remote.access.folders {
                        let mut folders = chosen(roots);
                        folders.retain(|p| p != &path);
                        update_folders(s, Some(folders));
                    }
                },
            ));
        }
        body = body.child(item);
    }
    let actions = line()
        .justify_end()
        .child(available(
            kit::button("remote-defaults", "Fes servir els valors per defecte", |s| {
                update_folders(s, None)
            }),
            roots.custom,
        ))
        .child(kit::button("remote-add-folder", "Afegeix una carpeta…", |s| {
            s.remote.access.pick_folder = true
        }));
    available(body.child(actions), !s.remote.access.saving)
}

fn listener(s: &App, st: &RemoteStatus) -> El {
    let access = &s.remote.access;
    let mut body = group(THIS_MACHINE);
    if let Some(identity) = &st.identity {
        let mut address = "No està escoltant".to_string();
        if let Some(socket) = st
            .address
            .as_deref()
            .and_then(|a| a.parse::<SocketAddr>().ok())
        {
            let ip = socket.ip();
            if publicly_bound(socket) {
                body = body.child(note("No es recomana per internet. Aparella només a la teva xarxa o Tailscale.").color(kit::accent()));
            }
            let host = if ip.is_unspecified() {
                format!("{}.local", identity.name)
            } else if ip.is_ipv6() {
                format!("[{ip}]")
            } else {
                ip.to_string()
            };
            address = if socket.port() == DEFAULT_PORT {
                host
            } else {
                format!("{host}:{}", socket.port())
            };
        }
        body = body
            .child(
                line()
                    .child(kit::label(&identity.name).grow(1.0).truncate_fade())
                    .child(kit::mono(&address).truncate_middle().help(address)),
            )
            .child(
                line()
                    .child(kit::muted("Identitat"))
                    .child(
                        kit::mono(&identity.id)
                            .grow(1.0)
                            .truncate_middle()
                            .help(&identity.id),
                    )
                    .child(kit::icon(
                        "remote-copy",
                        "copy",
                        "Copia la identitat del motor",
                        |s| s.remote.access.copy_identity = true,
                    )),
            );
    }
    if let Some(code) = &access.code {
        let digits = code.digits.expose_secret(|digits| {
            let mut text = digits.to_owned();
            if text.is_char_boundary(3) {
                text.insert(3, ' ');
            }
            kit::mono(text)
                .secure()
                .revealed(true)
                .label("Codi d’aparellament")
                .color(kit::accent())
        });
        let sec = code.seconds;
        body = body
            .child(
                line()
                    .child(kit::label("Codi d’aparellament").grow(1.0))
                    .child(
                        row()
                            .center_y()
                            .gap(16.0)
                            .px(12.0)
                            .h(32.0)
                            .fill(kit::inset())
                            .child(digits)
                            .child(kit::mono(format!("Queden {}:{:02}", sec / 60, sec % 60))),
                    )
                    .child(
                        kit::button("remote-hide", "Amaga", |s| s.remote.access.code = None)
                            .help("El codi encara funciona fins que caduca."),
                    ),
            )
            .child(note(
                "Escriu aquest codi d’un sol ús a l’altre ordinador, a Afegeix un motor.",
            ));
    } else {
        body = body.child(
            line()
                .child(
                    kit::muted("Un codi, un intent, vàlid durant 2 minuts.")
                        .grow(1.0)
                        .wrap(),
                )
                .child(available(
                    kit::button("remote-begin", "Aparella un ordinador…", begin_pairing),
                    st.running && !access.saving,
                )),
        );
        if let Some(message) = &access.notice {
            body = body.child(note(message));
        }
    }
    body
}

pub(super) fn view(s: &App) -> El {
    if s.headless {
        return note("El control remot és per a ordinadors de la teva xarxa local o Tailscale.");
    }
    let local = engine::is_local();
    let access = &s.remote.access;
    let mut body = col().gap(16.0);
    if !local {
        body = body.child(note(
            "Canvia l’aparellament i l’accés a carpetes a l’ordinador del motor, a Motors remots.",
        ));
    }
    if !s.connected() {
        let detail = &s.session.link_error;
        let lower = detail.to_ascii_lowercase().replace(' ', "");
        let reason = match s.session.link {
            Some(Link::IdentityChanged) => {
                "La identitat d’aquest motor ha canviat. En una finestra local, oblida el motor i torna-te a aparellar."
            }
            Some(Link::Mismatch) => detail.as_str(),
            Some(Link::Failed | Link::Disconnected)
                if !local
                    && lower.contains("fatalalert")
                    && (lower.contains("certificate") || lower.contains("accessdenied")) =>
            {
                "El motor ha rebutjat la identitat d’aquesta aplicació. Oblida el motor en una finestra local i torna-te a aparellar."
            }
            _ if !detail.is_empty() => detail.as_str(),
            _ => "Esperant el motor…",
        };
        return body.child(note(reason));
    }
    if let Some(error) = &access.error {
        body = body.child(problem(error));
    }
    if !local {
        return body.child(peers(s, false));
    }
    let Some(st) = &access.status else {
        return body.child(note("Comprovant l’accés remot…"));
    };
    if let Some(error) = &st.error {
        body = body.child(problem(error));
    }
    if st.enabled {
        body = body.child(listener(s, st)).child(peers(s, true));
        if let Some(roots) = &access.folders {
            body = body.child(folders(s, roots));
        }
    } else if !s.remote.control_others {
        body = body.child(note(
            "Activa Controla altres ordinadors per trobar o afegir un motor a la teva xarxa.",
        ));
    }
    body
}
