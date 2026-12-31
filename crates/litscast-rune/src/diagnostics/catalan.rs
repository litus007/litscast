//! Catalan words for the engine's diagnostic checks. The engine keeps its
//! stable English names and messages (CLI, MCP and obs-websocket clients read
//! them); the app translates them here for the Diagnostics window.

/// `n` with the right Catalan noun form.
pub(super) fn count(n: usize, one: &str, many: &str) -> String {
    format!("{n} {}", if n == 1 { one } else { many })
}

/// A check's name as the app shows it.
pub(super) fn name(name: &str) -> String {
    if let Some(rest) = name.strip_prefix("permission: ") {
        return format!("Permís: {}", permission(rest));
    }
    if let Some(rest) = name.strip_prefix("disk: ") {
        if let Some(path) = rest.strip_suffix(" write speed") {
            return format!("Disc: {path} · velocitat d’escriptura");
        }
        if let Some(path) = rest.strip_suffix(" speed") {
            return format!("Disc: {path} · velocitat");
        }
        if let Some(path) = rest.strip_suffix(" network") {
            return format!("Disc: {path} · xarxa");
        }
        return format!("Disc: {rest}");
    }
    if let Some(rest) = name.strip_prefix("recordings: ") {
        return format!("Gravacions: {rest}");
    }
    if let Some(rest) = name.strip_prefix("setup: ") {
        return format!("Configuració: {rest}");
    }
    if let Some(rest) = name.strip_prefix("placeholder: ") {
        return format!("Marcador: {rest}");
    }
    if let Some(rest) = name.strip_prefix("stream key: ") {
        return format!("Clau de retransmissió: {rest}");
    }
    let translated = match name {
        "hardware encoders" => "Codificadors de maquinari",
        "hardware encoder unavailable" => "Codificador de maquinari no disponible",
        "recording encoder self-test" => "Autoprova del codificador de gravació",
        "recording video recovery" => "Recuperació de vídeo de la gravació",
        "recording metadata publication" => "Publicació de metadades de la gravació",
        "DX12 shader compiler" => "Compilador de shaders DX12",
        "setup" => "Configuració",
        "setup history" => "Historial de configuració",
        "folder access" => "Accés a carpetes",
        "browser sources" => "Fonts de navegador",
        "devices" => "Dispositius",
        "frame budget" => "Pressupost de fotogrames",
        "encoder" => "Codificador",
        "encoder capacity" => "Capacitat del codificador",
        "software graphics capacity" => "Capacitat gràfica per programari",
        "media decoders (GStreamer)" => "Descodificadors multimèdia (GStreamer)",
        "plugins: sandbox" => "Connectors: aïllament",
        "codec: OpenH264" => "Còdec: OpenH264",
        _ => return name.to_string(),
    };
    translated.to_string()
}

fn permission(kind: &str) -> &str {
    match kind {
        "screen recording" => "gravació de pantalla",
        "camera" => "càmera",
        "microphone" => "micròfon",
        "system audio recording" => "gravació d’àudio del sistema",
        other => other,
    }
}

/// A check's detail or fix as the app shows it.
pub(super) fn text(input: &str) -> String {
    match input {
        "valid" => return "vàlida".into(),
        "granted" => return "concedit".into(),
        "synthetic" => return "integrat".into(),
        "denied" => return "denegat".into(),
        "unknown" => return "desconegut".into(),
        "restricted" => return "restringit".into(),
        "not granted" => return "no concedit".into(),
        "not asked yet" => return "encara no s’ha demanat".into(),
        _ => {}
    }
    let mut out = input.to_string();
    // The self-test line: "1920x1080 at 60 fps: 3 validated Hevc pictures
    // from Bgra8, ..." reads naturally only in this order in Catalan.
    if let Some(marker) = out.find(" fps: 3 validated ") {
        let after_marker = out[marker + " fps: 3 validated ".len()..].to_string();
        if let Some((codec, after)) = after_marker.split_once(" pictures from ")
            && let Some((pixel, rest)) = after.split_once(", ")
        {
            let before = &out[..marker];
            out = format!(
                "{before} fps: 3 imatges {codec} validades des de {pixel}, {rest}"
            );
        }
    }
    // Longer phrases first so a short one never eats part of a longer one.
    for (en, ca) in PHRASES {
        if out.contains(en) {
            out = out.replace(en, ca);
        }
    }
    out
}

const PHRASES: &[(&str, &str)] = &[
    // Permission details.
    (
        "not asked yet and the setup needs it; allow it before recording",
        "encara no s’ha demanat i la configuració el necessita; permet-ho abans de gravar",
    ),
    (
        "not checked yet and the setup needs it; review Windows privacy access for desktop apps",
        "encara no s’ha comprovat i la configuració el necessita; revisa l’accés de privadesa de Windows per a aplicacions d’escriptori",
    ),
    (
        "not checked yet and the setup needs it",
        "encara no s’ha comprovat i la configuració el necessita",
    ),
    (
        "not asked yet; macOS asks the first time it is needed",
        "encara no s’ha demanat; macOS ho pregunta el primer cop que cal",
    ),
    (
        "not checked yet; review Windows privacy access for desktop apps",
        "encara no s’ha comprovat; revisa l’accés de privadesa de Windows per a aplicacions d’escriptori",
    ),
    ("not checked yet", "encara no s’ha comprovat"),
    (
        "unknown; it can't be checked without using it, so recording tries it",
        "desconegut; no es pot comprovar sense fer-lo servir, així que la gravació ho prova",
    ),
    ("; this setup doesn't need it", "; esta configuració no el necessita"),
    (" and the setup needs it", " i la configuració el necessita"),
    // Windows privacy steps.
    (
        "Camera access is off for this PC. Turn on Camera access (an administrator may need to)",
        "L’accés a la càmera està desactivat en este PC. Activa l’accés a la càmera (pot caldre un administrador)",
    ),
    (
        "Microphone access is off for this PC. Turn on Microphone access (an administrator may need to)",
        "L’accés al micròfon està desactivat en este PC. Activa l’accés al micròfon (pot caldre un administrador)",
    ),
    (
        "Camera access is off. Turn on Camera access",
        "L’accés a la càmera està desactivat. Activa l’accés a la càmera",
    ),
    (
        "Microphone access is off. Turn on Microphone access",
        "L’accés al micròfon està desactivat. Activa l’accés al micròfon",
    ),
    (
        "Desktop apps can't use the camera. Turn on Let desktop apps access your camera",
        "Les aplicacions d’escriptori no poden fer servir la càmera. Activa «Deixa que les aplicacions d’escriptori accedisquen a la càmera»",
    ),
    (
        "Desktop apps can't use the microphone. Turn on Let desktop apps access your microphone",
        "Les aplicacions d’escriptori no poden fer servir el micròfon. Activa «Deixa que les aplicacions d’escriptori accedisquen al micròfon»",
    ),
    (
        " in Settings › Privacy & security › Camera, then come back: this updates by itself.",
        " a Configuració › Privadesa i seguretat › Càmera, i torna: això s’actualitza sol.",
    ),
    (
        " in Settings › Privacy & security › Microphone, then come back: this updates by itself.",
        " a Configuració › Privadesa i seguretat › Micròfon, i torna: això s’actualitza sol.",
    ),
    // Encoder self-test.
    (
        "pixel check skipped: no synchronous Media Foundation HEVC decoder installed; install the Media Feature Pack or HEVC Video Extensions",
        "comprovació de píxels omesa: no hi ha cap descodificador HEVC síncron de Media Foundation instal·lat; instal·la el Media Feature Pack o les extensions de vídeo HEVC",
    ),
    (
        "pixel check skipped: no synchronous Media Foundation H.264 decoder installed; install the Media Feature Pack or HEVC Video Extensions",
        "comprovació de píxels omesa: no hi ha cap descodificador H.264 síncron de Media Foundation instal·lat; instal·la el Media Feature Pack o les extensions de vídeo HEVC",
    ),
    ("pixel check skipped: ", "comprovació de píxels omesa: "),
    ("no synchronous Media Foundation ", "cap descodificador síncron de Media Foundation "),
    (" decoder installed; install the Media Feature Pack or HEVC Video Extensions", " instal·lat; instal·la el Media Feature Pack o les extensions de vídeo HEVC"),
    ("first IDR's bar luma checked", "lluminositat de la barra del primer IDR comprovada"),
    ("first IDR present", "primer IDR present"),
    ("pictures from", "imatges des de"),
    ("validated ", "validades "),
    (" using ", " amb "),
    ("Not tested: encoder admission is busy", "No provat: l’accés al codificador està ocupat"),
    (
        "Not tested: hardware encoder sessions are in use",
        "No provat: hi ha sessions de codificador de maquinari en ús",
    ),
    // Other doctor checks.
    (
        "none found; encoding falls back to the CPU: ",
        "no se n’ha trobat cap; la codificació passa a la CPU: ",
    ),
    (
        "none found; encoding falls back to the CPU",
        "no se n’ha trobat cap; la codificació passa a la CPU",
    ),
    (
        "could not check permissions: ",
        "no s’han pogut comprovar els permisos: ",
    ),
    (
        "no setup given, so only this machine was checked",
        "no s’ha donat cap configuració, així que només s’ha comprovat esta màquina",
    ),
    (
        "pass a setup file, or apply one to the live setup",
        "passa un fitxer de configuració o aplica’n un a la configuració en directe",
    ),
    (
        "fix the setup; `litscast setup check` lists every problem",
        "arregla la configuració; `litscast setup check` llista tots els problemes",
    ),
    (
        " has no hardware encoder here, so it uses the CPU",
        " no té cap codificador de maquinari ací, així que fa servir la CPU",
    ),
    (
        "pick a codec listed under hardware encoders",
        "tria un còdec de la llista de codificadors de maquinari",
    ),
    (
        "connect the device, or change the source's device in the setup",
        "connecta el dispositiu o canvia el dispositiu de la font a la configuració",
    ),
    ("wake the display or unlock the Mac", "desperta la pantalla o desbloqueja l’ordinador"),
    (
        "; the recording needs it, so it won't start until then",
        "; la gravació el necessita, així que no començarà fins llavors",
    ),
    (
        "; the recording needs it, so it won't start",
        "; la gravació el necessita, així que no començarà",
    ),
    (
        "; the program shows nothing in its place",
        "; el programa no mostra res en el seu lloc",
    ),
    ("; waiting for ", "; esperant el permís de "),
    (" permission (", " ("),
    // Frame budget.
    (
        "distinct-buffer invariant FAILED",
        "l’invariant de búfers diferents HA FALLAT",
    ),
    (
        "distinct-buffer invariant holds",
        "l’invariant de búfers diferents es compleix",
    ),
    ("; base reserves: production ", "; reserves base: producció "),
    (", recording ", ", gravació "),
    (", auxiliary ", ", auxiliars "),
    (", composition ", ", composició "),
    (", streaming ", ", retransmissió "),
    ("; refusals ", "; rebutjos "),
    (" (since daemon start)", " (des de l’inici del motor)"),
    (
        "reduce auxiliary viewers/outputs; status.diagnostics.frame_budget identifies the exhausted domain",
        "redueix els visualitzadors o les sortides auxiliars; status.diagnostics.frame_budget identifica el domini esgotat",
    ),
    // Disk checks.
    (" free (", " lliures ("),
    (") holds about ", ") caben unes "),
    (" h at up to ", " h a fins a "),
    ("/minute", "/minut"),
    ("wrote ", "s’han escrit "),
    (
        " in a test; the files may need up to ",
        " en una prova; els fitxers poden necessitar fins a ",
    ),
    (
        "could not write a test file: ",
        "no s’ha pogut escriure un fitxer de prova: ",
    ),
    ("a network share (", "un recurs compartit de xarxa ("),
    ("not tested: the test would write in ", "no provat: la prova escriuria a "),
    (
        ", which isn't a folder this client may use",
        ", que no és una carpeta que este client puga fer servir",
    ),
    (
        "not tested while a recording is running, to avoid competing with its disk writes",
        "no provat mentre hi ha una gravació en marxa, per no competir amb les seues escriptures al disc",
    ),
    ("not tested: ", "no provat: "),
    (" free, less than the ", " lliures, menys que els "),
    (" speed test plus ", " de la prova de velocitat més "),
    (" kept free", " que es mantenen lliures"),
    (
        "free space or record to a bigger disk",
        "allibera espai o grava en un disc més gran",
    ),
    (
        "record to a local disk; a dropped connection can lose the files",
        "grava en un disc local; una connexió tallada pot perdre els fitxers",
    ),
    (
        "run doctor on the engine's computer, or choose the folder there",
        "executa doctor a l’ordinador del motor o tria la carpeta allà",
    ),
    (
        "run doctor again once the recording stops to measure write speed",
        "torna a executar doctor quan s’ature la gravació per mesurar la velocitat d’escriptura",
    ),
    (
        "free space or lower recording.keep_free_gb to test write speed",
        "allibera espai o baixa recording.keep_free_gb per provar la velocitat d’escriptura",
    ),
    ("record to a faster disk", "grava en un disc més ràpid"),
    (
        "check the folder exists and is writable",
        "comprova que la carpeta existisca i es puga escriure",
    ),
    ("check the folder", "comprova la carpeta"),
    (
        "check those files; nothing else needs doing",
        "revisa estos fitxers; no cal fer res més",
    ),
    // Recovery, placeholders and stream keys.
    ("current take: ", "presa actual: "),
    ("last take: ", "última presa: "),
    (" no observed video interruptions", " cap interrupció de vídeo observada"),
    (
        " video interruption history limited; further gaps may not be listed",
        " historial d’interrupcions de vídeo limitat; potser no es llisten més forats",
    ),
    (
        " is a placeholder: viewers will see grey (replace with a real ",
        " és un marcador: els espectadors veuran gris (substitueix-lo per un ",
    ),
    (
        "stream destination ",
        "destinació de retransmissió ",
    ),
    ("has no stream key set", "no té cap clau de retransmissió configurada"),
    (
        "store a stream key with `litscast stream key set` (or stream_key_set) for destination ",
        "guarda una clau de retransmissió amb `litscast stream key set` (o stream_key_set) per a la destinació ",
    ),
    (
        "check Keychain access and re-save the stream key",
        "revisa l’accés al gestor de credencials i torna a desar la clau",
    ),
    (
        "Check the file and media decoder, then reopen the source.",
        "Comprova el fitxer i el descodificador multimèdia i torna a obrir la font.",
    ),
    (
        "Check free space and write access to the history folder.",
        "Comprova l’espai lliure i l’accés d’escriptura a la carpeta de l’historial.",
    ),
    (
        "Close readers or restore folder write permission; keep Litscast running while it retries.",
        "Tanca els lectors o restaura el permís d’escriptura de la carpeta; mantén Litscast obert mentre ho reintenta.",
    ),
    // Media decoders and plugins.
    (
        "media file sources can't play",
        "les fonts de fitxers multimèdia no es poden reproduir",
    ),
    (
        "install GStreamer and its plugins from your distribution",
        "instal·la GStreamer i els seus connectors de la teua distribució",
    ),
    ("for the missing decoders", "per als descodificadors que falten"),
    ("plugin process(es) run sandboxed", "processos de connectors s’executen aïllats"),
    (
        "no plugin process sandbox is available on this system, so ",
        "no hi ha cap aïllament de processos de connectors en este sistema, així que ",
    ),
    (
        " plugin process(es) are refused and will not start",
        " processos de connectors es rebutgen i no s’iniciaran",
    ),
    (
        "remove unused process plugins (`litscast plugin remove ID`), or use plugins without a process",
        "elimina els connectors de procés que no facis servir (`litscast plugin remove ID`) o fes servir connectors sense procés",
    ),
    // Shader compiler.
    ("FXC (default)", "FXC (per defecte)"),
    (
        "DXC renderer warm-up retry failed: ",
        "ha fallat el reintent d’escalfament del renderitzador DXC: ",
    ),
    ("; not retrying", "; no es reintenta"),
    // Permission names inside details.
    ("system audio recording", "gravació d’àudio del sistema"),
    ("screen recording", "gravació de pantalla"),
    ("microphone", "micròfon"),
    ("camera", "càmera"),
    (" at ", " a "),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn translates_doctor_names() {
        assert_eq!(name("permission: microphone"), "Permís: micròfon");
        assert_eq!(name("hardware encoders"), "Codificadors de maquinari");
        assert_eq!(
            name("recording encoder self-test"),
            "Autoprova del codificador de gravació"
        );
        assert_eq!(name("disk: C:\\Vídeos speed"), "Disc: C:\\Vídeos · velocitat");
    }

    #[test]
    fn translates_encoder_self_test() {
        let detail = "1920x1080 at 60 fps: 3 validated Hevc pictures from Bgra8, first IDR present, using NVENC; pixel check skipped: no synchronous Media Foundation HEVC decoder installed; install the Media Feature Pack or HEVC Video Extensions";
        let out = text(detail);
        assert!(out.starts_with("1920x1080 a 60 fps: 3 imatges Hevc validades des de Bgra8"), "{out}");
        assert!(out.contains("primer IDR present"), "{out}");
        assert!(out.contains("amb NVENC"), "{out}");
        assert!(out.contains("comprovació de píxels omesa"), "{out}");
        assert!(!out.contains("validated") && !out.contains("pixel check"), "{out}");
    }

    #[test]
    fn translates_disk_and_permission_lines() {
        assert_eq!(text("granted"), "concedit");
        assert_eq!(
            text("9.7 GB free (NTFS) holds about 1.2 h at up to 117 MB/minute"),
            "9.7 GB lliures (NTFS) caben unes 1.2 h a fins a 117 MB/minut"
        );
    }
}
