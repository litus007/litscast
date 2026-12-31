//! What can be set, and what people call it. The search in Settings and the
//! command palette both read this list.
use litscast_protocol::hello::EngineOs;

use super::{App, CAMERA, DIAGNOSTICS, Link, Page, REMOTE, SCREEN, ZOOM, engine, open_page};

/// Somewhere a setting is changed.
#[derive(Clone, Copy)]
pub(super) enum Place {
    Page(Page),
    Window(Link),
}

/// One setting. `words` are what someone would type for it: OBS's names,
/// units and values that its own title doesn't say.
#[derive(Clone, Copy)]
pub struct Entry {
    pub id: &'static str,
    pub title: &'static str,
    pub page: &'static str,
    pub words: &'static [&'static str],
    pub(super) place: Place,
}

impl Entry {
    /// It is in Settings, and not in a window of its own.
    pub fn in_settings(&self) -> bool {
        matches!(self.place, Place::Page(_))
    }
}

const fn on(
    page: Page,
    id: &'static str,
    title: &'static str,
    words: &'static [&'static str],
) -> Entry {
    Entry {
        id,
        title,
        page: page.name(),
        words,
        place: Place::Page(page),
    }
}

const fn window(
    link: Link,
    id: &'static str,
    title: &'static str,
    words: &'static [&'static str],
) -> Entry {
    Entry {
        id,
        title,
        page: link.name,
        words,
        place: Place::Window(link),
    }
}

const ENTRIES: &[Entry] = &[
    on(
        Page::Output,
        "recording/folder",
        "Carpeta de gravació",
        &["folder", "directory", "save", "location", "output", "where"],
    ),
    on(
        Page::Output,
        "recording/quality",
        "Qualitat de gravació",
        &["output", "crf", "cq", "preset", "mida del fitxer", "bitrate"],
    ),
    on(
        Page::Output,
        "program/quality",
        "Qualitat del programa",
        &["output", "crf", "cq", "bitrate"],
    ),
    on(
        Page::Output,
        "iso/quality",
        "Qualitat ISO",
        &["crf", "cq", "bitrate"],
    ),
    on(
        Page::Output,
        "recording/free",
        "Espai lliure mínim",
        &["disk", "space", "storage", "full", "gb"],
    ),
    on(
        Page::Output,
        "program",
        "Grava el programa",
        &["output", "video", "main", "file"],
    ),
    on(
        Page::Output,
        "program/encoder",
        "Codificador del programa",
        &["codec", "h264", "hevc", "h265", "prores", "nvenc", "x264"],
    ),
    on(
        Page::Output,
        "program/format",
        "Format de gravació del programa",
        &["container", "mov", "mp4", "mkv", "tipus de fitxer"],
    ),
    on(
        Page::Output,
        "program/depth",
        "Profunditat de color del programa",
        &["colour", "8-bit", "10-bit", "10 bits", "hdr", "banding"],
    ),
    on(
        Page::Output,
        "iso",
        "Grava fitxers ISO separats",
        &["gravació per font", "isolated", "camera", "per font", "raw"],
    ),
    on(
        Page::Output,
        "iso/encoder",
        "Codificador ISO",
        &["codec", "h264", "hevc", "h265", "prores", "nvenc", "x264"],
    ),
    on(
        Page::Output,
        "iso/format",
        "Format de gravació ISO",
        &["container", "mov", "mp4", "mkv", "tipus de fitxer"],
    ),
    on(
        Page::Output,
        "iso/depth",
        "Profunditat de color ISO",
        &["colour", "screen", "8-bit", "10-bit", "10 bits", "banding"],
    ),
    on(
        Page::Output,
        "iso/filtered",
        "Grava els fitxers ISO amb filtres",
        &["effects", "clau de croma", "clean"],
    ),
    on(
        Page::Output,
        "iso/sources",
        "Fonts amb fitxer ISO propi",
        &["gravació per font", "camera", "screen", "pistes d’àudio"],
    ),
    on(
        Page::Output,
        "replay/time",
        "Temps màxim de repetició",
        &["búfer de repetició", "repetició instantània", "clip", "seconds"],
    ),
    on(
        Page::Output,
        "replay/memory",
        "Memòria màxima de repetició",
        &["búfer de repetició", "ram", "mb"],
    ),
    on(
        Page::Video,
        "video/size",
        "Resolució base (llenç)",
        &[
            "mida del llenç",
            "resolució escalada de sortida",
            "1080p",
            "1440p",
            "4k",
            "720p",
            "dimensions",
            "width",
            "height",
        ],
    ),
    on(
        Page::Video,
        "video/fps",
        "Freqüència de fotogrames",
        &["fps", "valors habituals de fps", "60", "30", "hz"],
    ),
    on(
        Page::Video,
        "video/canvases",
        "Llenços addicionals",
        &[
            "vertical", "portrait", "square", "shorts", "reels", "tiktok", "9:16", "multi",
        ],
    ),
    on(
        Page::Audio,
        "audio/microphones",
        "Micròfons",
        &["mic/aux", "input", "device", "interface"],
    ),
    on(
        Page::Audio,
        "audio/monitoring",
        "Dispositiu de monitoratge",
        &["headphones", "speakers", "listen", "output"],
    ),
    on(
        Page::Audio,
        "alerts/talking",
        "Avisa quan parlo en un micròfon silenciat",
        &["alert", "microphone", "muted", "notification"],
    ),
    on(
        Page::Audio,
        "alerts/dead",
        "Avisa quan un micròfon no té so",
        &["alert", "micròfon mort", "microphone", "silent", "notification"],
    ),
    on(
        Page::Audio,
        "alerts/silent",
        "Avisa quan els espectadors no senten res",
        &["alert", "silence", "sense àudio", "notification"],
    ),
    on(
        Page::Stream,
        "stream/canvas",
        "Llenç a retransmetre",
        &["vertical", "shorts", "multi"],
    ),
    on(
        Page::Stream,
        "stream/destinations",
        "Destins",
        &[
            "twitch",
            "youtube",
            "kick",
            "facebook",
            "custom",
            "rtmp",
            "add",
            "multistream",
            "restream",
            "simulcast",
        ],
    ),
    on(
        Page::Stream,
        "stream/service",
        "Servei",
        &["twitch", "youtube", "kick", "facebook", "custom", "rtmp"],
    ),
    on(
        Page::Stream,
        "stream/server",
        "Servidor",
        &["ingest", "rtmp", "rtmps", "url"],
    ),
    on(
        Page::Stream,
        "stream/key",
        "Clau de retransmissió",
        &["twitch", "youtube", "account", "password", "token"],
    ),
    on(
        Page::Stream,
        "stream/own",
        "Bitrate o resolució separats",
        &["destination", "output", "override"],
    ),
    on(
        Page::Stream,
        "stream/bitrate",
        "Bitrate de vídeo",
        &["output", "kbps", "kb/s", "quality", "upload"],
    ),
    on(
        Page::Stream,
        "stream/rate-control",
        "Control de taxa",
        &["cbr", "vbr", "abr", "constant", "average"],
    ),
    on(
        Page::Stream,
        "stream/audio",
        "Bitrate d’àudio",
        &["output", "kbps", "kb/s", "aac", "qualitat del so"],
    ),
    on(
        Page::Stream,
        "stream/keyframe",
        "Interval de fotograma clau",
        &["gop", "seconds"],
    ),
    on(
        Page::Stream,
        "stream/size",
        "Resolució de sortida personalitzada",
        &["reescala la sortida", "scaled", "downscale", "720p", "1080p"],
    ),
    on(
        Page::Stream,
        "stream/wizard",
        "Auxiliar de configuració automàtica",
        &["bitrate", "optimize", "upload", "resolució", "fps", "recomanació"],
    ),
    on(
        Page::Stream,
        "stream/profiles",
        "Perfils d’emissió",
        &["perfil", "simple", "entrevista", "vertical", "tiktok", "estalvi", "1080p60"],
    ),
    on(
        Page::Stream,
        "stream/vertical",
        "Retransmet també en vertical (9:16)",
        &["vertical", "simultani", "shorts", "reels", "tiktok", "doble"],
    ),
    on(
        Page::Stream,
        "stream/health",
        "Salut del directe",
        &["cpu", "bitrate", "fotogrames perduts", "reconnexions", "prova de pujada"],
    ),
    on(
        Page::Stream,
        "stream/remove",
        "Elimina la configuració de retransmissió",
        &["desactiva", "delete", "disable", "reset"],
    ),
    on(
        Page::Cover,
        "cover/scene",
        "Què veuen els espectadors mentre està tapat",
        &["escena de tapa", "tornem de seguida", "brb", "privacy", "black"],
    ),
    on(
        Page::Cover,
        "cover/mute",
        "Silencia els micròfons mentre està tapat",
        &["cover", "mic", "privacy"],
    ),
    on(
        Page::Cover,
        "cover/hotkey",
        "Drecera de teclat de la tapa",
        &["shortcut", "key", "panic", "privacy"],
    ),
    on(
        Page::General,
        "general/name",
        "Nom de la configuració",
        &["profile", "rename"],
    ),
    on(
        Page::General,
        "general/file",
        "Fitxer de configuració",
        &["where", "path", "toml", "location"],
    ),
    on(
        Page::General,
        "general/wizard",
        "Auxiliar de configuració automàtica",
        &["setup", "optimize", "primer arrencament", "recommended"],
    ),
    on(
        Page::General,
        "general/snapping",
        "Ajusta les fonts a les vores i al centre",
        &["ajust d’alineació de fonts", "align", "guides", "magnet"],
    ),
    on(
        Page::General,
        "general/snap-distance",
        "Distància d’ajust",
        &["sensibilitat d’ajust", "ajust d’alineació de fonts"],
    ),
    on(
        Page::General,
        "general/preview-rate",
        "Freqüència de la previsualització",
        &["fps", "30", "battery", "power"],
    ),
    on(
        Page::General,
        "general/updates",
        "Comprova actualitzacions automàticament",
        &["update", "version", "upgrade"],
    ),
    on(
        Page::General,
        "general/permissions",
        "Permisos",
        &[
            "gravació de pantalla",
            "camera",
            "microphone",
            "àudio del sistema",
            "access",
            "privacy",
        ],
    ),
    on(
        Page::Hotkeys,
        "hotkeys",
        "Dreceres de teclat",
        &["shortcuts", "keyboard", "keys", "stream deck"],
    ),
    on(
        Page::Advanced,
        "advanced/file-name",
        "Nom del fitxer",
        &["format del nom de fitxer", "naming", "date", "time", "template"],
    ),
    on(
        Page::Advanced,
        "advanced/iso-file-name",
        "Nom del fitxer ISO",
        &["format del nom de fitxer", "naming", "date", "time", "template"],
    ),
    on(
        Page::Advanced,
        "reconnect",
        "Torna a connectar automàticament",
        &["reconnexió automàtica", "stream", "dropped", "connection"],
    ),
    on(
        Page::Advanced,
        "reconnect/delay",
        "Retard entre intents",
        &["reconnexió automàtica", "seconds", "wait"],
    ),
    on(
        Page::Advanced,
        "reconnect/retries",
        "Reintents màxims",
        &["reconnexió automàtica", "attempts", "rendir-se"],
    ),
    on(
        Page::Advanced,
        "quality",
        "Ajusta la qualitat automàticament sota càrrega",
        &[
            "bitrate dinàmic",
            "congestion",
            "governor",
            "performance",
            "fotogrames perduts",
            "cpu",
            "gpu",
        ],
    ),
    on(
        Page::Advanced,
        "advanced/balance",
        "Llei d’equilibri",
        &["audio", "pan", "panning"],
    ),
    on(
        Page::Advanced,
        "advanced/calibration",
        "Calibratge",
        &["perfil de la màquina", "self-test", "benchmark", "performance"],
    ),
    on(
        Page::Advanced,
        "developer",
        "Mode de desenvolupament",
        &["debug", "logs", "logging", "trace"],
    ),
    window(
        REMOTE,
        "remote/allow",
        "Permet que altres ordinadors controlin aquest",
        &["accés remot", "pair", "network", "allow", "enable"],
    ),
    window(
        REMOTE,
        "remote/control",
        "Controla altres ordinadors",
        &["connect", "pair", "network"],
    ),
    window(
        SCREEN,
        "screen/hide-apps",
        "Amaga aplicacions de la pantalla",
        &[
            "exclude",
            "deixa fora",
            "privacy",
            "private",
            "messages",
            "notifications",
            "password",
            "window",
            "captura de pantalla",
        ],
    ),
    window(
        CAMERA,
        "camera",
        "Sortida de la càmera virtual",
        &["webcam", "zoom", "teams", "meet", "discord"],
    ),
    window(ZOOM, "source/zoom", "Zoom al ratolí", crate::zoom::WORDS),
    window(
        DIAGNOSTICS,
        "diagnostics",
        "Comprovacions, recuperació i informes d’errors",
        &["logs", "fitxers de registre", "doctor", "errors", "crash"],
    ),
];

pub(super) const fn all() -> &'static [Entry] {
    ENTRIES
}

pub(super) fn page_of(id: &str) -> Page {
    ENTRIES
        .iter()
        .find(|entry| entry.id == id)
        .and_then(|entry| match entry.place {
            Place::Page(page) => Some(page),
            Place::Window(_) => None,
        })
        .unwrap_or_default()
}

fn offered(s: &App, entry: &Entry) -> bool {
    let setup = s.session.setup.as_deref();
    match entry.id {
        "general/updates" => crate::update::automatic_available(),
        "advanced/calibration" => engine::os() == EngineOs::Macos,
        "screen/hide-apps" => {
            engine::os() == EngineOs::Macos && crate::sources::screen(s).is_some()
        }
        "developer" => engine::is_local(),
        "source/zoom" => crate::zoom::offered(s),
        "stream/canvas" => setup.is_some_and(|setup| !setup.extra_canvas_ids().is_empty()),
        "stream/own" => setup
            .and_then(|setup| setup.stream.as_ref())
            .is_some_and(|stream| !stream.destinations.is_empty()),
        "stream/remove" => setup.is_some_and(|setup| setup.stream.is_some()),
        "general/file" => s
            .session
            .status
            .as_ref()
            .is_some_and(|status| status.setup_file.is_some()),
        _ => true,
    }
}

/// Every setting this window can change now.
pub fn entries(s: &App) -> Vec<Entry> {
    ENTRIES
        .iter()
        .filter(|entry| offered(s, entry))
        .filter(|entry| matches!(entry.place, Place::Window(_)) || s.session.setup.is_some())
        .copied()
        .collect()
}

/// Opens the setting's page with the setting in view, marked for a moment.
pub fn open_at(s: &mut App, id: &str) {
    let Some(entry) = ENTRIES.iter().find(|entry| entry.id == id) else {
        return super::open(s);
    };
    match entry.place {
        // All of that page is the one setting.
        Place::Page(Page::Hotkeys) => open_page(s, Page::Hotkeys, None),
        Place::Page(page) => open_page(s, page, Some(entry.id)),
        Place::Window(link) => (link.open)(s),
    }
}
