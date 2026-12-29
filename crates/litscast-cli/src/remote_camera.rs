//! Prototip de la màscara pròpia de càmera remota de Litscast.
//!
//! Reutilitza OBS Ninja (VDO.Ninja) com a transport WebRTC, però l'usuari
//! només veu pàgines de Litscast: configuració de la sala, enllaç d'invitació
//! i vista per a la font `browser`. Les pàgines incrusten el navegador
//! d'OBS Ninja amb la interfície tancada (`cleanoutput`, `hideheader`,
//! `noheader`, `transparent`).

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream, UdpSocket};
use std::process::ExitCode;
use std::time::Duration;

use anyhow::{Context, Result};
use clap::Args;

#[derive(Args)]
pub struct RemoteCameraArgs {
    /// Adreça local on escolta el servidor de la màscara.
    #[arg(long, default_value = "127.0.0.1")]
    bind: String,
    /// Port local del servidor de la màscara.
    #[arg(long, default_value_t = 8787)]
    port: u16,
    /// Adreça pública que surt als enllaços (per exemple la IP de la xarxa
    /// local o un túnel HTTPS). Per defecte es calcula amb la IP local.
    #[arg(long)]
    public_url: Option<String>,
    /// Servei OBS Ninja a fer servir per sota (per autoallotjar-lo, canvia'l).
    #[arg(long, default_value = "https://vdo.ninja")]
    vdo: String,
}

struct Config {
    base: String,
    vdo: String,
}

pub fn run(args: RemoteCameraArgs) -> Result<ExitCode> {
    let listener = TcpListener::bind((args.bind.as_str(), args.port))
        .with_context(|| format!("no s'ha pogut obrir {}:{}", args.bind, args.port))?;
    let port = listener.local_addr()?.port();
    let vdo = args.vdo.trim_end_matches('/').to_string();
    let base = args
        .public_url
        .map(|url| url.trim_end_matches('/').to_string())
        .or_else(|| local_ipv4().map(|ip| format!("http://{ip}:{port}")))
        .unwrap_or_else(|| format!("http://127.0.0.1:{port}"));
    let config = Config { base, vdo };
    let local_url = format!("http://127.0.0.1:{port}/");
    println!("Màscara de càmera remota de Litscast (prototip)");
    println!("Obre la configuració al navegador: {local_url}");
    println!("Adreça per a l'invitat: {}/", config.base);
    println!(
        "Afegeix l'adreça de la vista com a font Navegador a Litscast (les pàgines ho recorden)."
    );
    println!("Prem Ctrl+C per aturar-la.");
    serve(listener, &config)
}

fn serve(listener: TcpListener, config: &Config) -> Result<ExitCode> {
    for stream in listener.incoming() {
        match stream {
            Ok(mut stream) => {
                let _ = stream.set_nonblocking(false);
                let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
                let _ = stream.set_write_timeout(Some(Duration::from_secs(5)));
                if let Err(error) = handle(&mut stream, config) {
                    eprintln!("error en una petició: {error:#}");
                }
            }
            Err(error) => eprintln!("error d'escolta: {error}"),
        }
    }
    Ok(ExitCode::SUCCESS)
}

fn handle(stream: &mut TcpStream, config: &Config) -> Result<()> {
    let mut buffer = [0u8; 16 * 1024];
    let read = stream.read(&mut buffer)?;
    if read == 0 {
        return Ok(());
    }
    let request = String::from_utf8_lossy(&buffer[..read]);
    let line = request.lines().next().unwrap_or_default();
    let mut parts = line.split_whitespace();
    let method = parts.next().unwrap_or_default();
    let target = parts.next().unwrap_or("/");
    if method != "GET" && method != "HEAD" {
        return respond(stream, "405 Method Not Allowed", "text/plain; charset=utf-8", "Només GET");
    }
    let (path, _query) = target.split_once('?').unwrap_or((target, ""));
    let (status, body) = match path {
        "/" | "/host" | "/index.html" => ("200 OK", render_page(HOST_HTML, config)),
        "/join" => ("200 OK", render_page(JOIN_HTML, config)),
        "/view" => ("200 OK", render_page(VIEW_HTML, config)),
        "/health" => ("200 OK", "ok".to_string()),
        _ => ("404 Not Found", render_page(NOT_FOUND_HTML, config)),
    };
    let body = if method == "HEAD" { String::new() } else { body };
    respond(stream, status, "text/html; charset=utf-8", &body)
}

fn respond(stream: &mut TcpStream, status: &str, content_type: &str, body: &str) -> Result<()> {
    let response = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    stream.write_all(response.as_bytes())?;
    stream.flush()?;
    Ok(())
}

fn render_page(template: &str, config: &Config) -> String {
    template
        .replace("__PAGE_STYLE__", PAGE_STYLE)
        .replace("__VDO_ORIGIN__", &js_string(&config.vdo))
        .replace("__DEFAULT_BASE__", &js_string(&config.base))
}

fn js_string(value: &str) -> String {
    serde_json::to_string(value)
        .unwrap_or_else(|_| "\"\"".into())
        .replace('<', "\\u003c")
}

fn local_ipv4() -> Option<String> {
    let socket = UdpSocket::bind("0.0.0.0:0").ok()?;
    socket.connect("8.8.8.8:80").ok()?;
    let ip = socket.local_addr().ok()?.ip();
    (!ip.is_loopback()).then(|| ip.to_string())
}

#[cfg(test)]
fn enc(value: &str) -> String {
    let mut out = String::new();
    for byte in value.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~') {
            out.push(byte as char);
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

/// Enllaç de publicació per a l'invitat, amb la interfície d'OBS Ninja tancada.
#[cfg(test)]
fn push_url(
    vdo: &str,
    id: &str,
    password: &str,
    name: &str,
    quality: &str,
    bitrate: &str,
) -> String {
    format!(
        "{vdo}/?push={}&password={}&label={}&quality={}&videobitrate={}&cleanoutput&hideheader&noheader&transparent",
        enc(id),
        enc(password),
        enc(name),
        enc(quality),
        enc(bitrate)
    )
}

/// Enllaç de visualització per a la font `browser` de Litscast.
#[cfg(test)]
fn view_url(
    vdo: &str,
    id: &str,
    password: &str,
    quality: &str,
    bitrate: &str,
    preview: bool,
) -> String {
    let audio = if preview { "&noaudio" } else { "" };
    format!(
        "{vdo}/?view={}&password={}&quality={}&videobitrate={}&solo&cleanoutput&hideheader&noheader&transparent{audio}",
        enc(id),
        enc(password),
        enc(quality),
        enc(bitrate)
    )
}

const PAGE_STYLE: &str = r#"
*{box-sizing:border-box}html,body{margin:0;min-height:100%;background:#14110e;color:#f4efe5;font-family:system-ui,-apple-system,'Segoe UI',Roboto,sans-serif}
body{display:flex;flex-direction:column}header{display:flex;align-items:center;gap:12px;padding:14px 18px;background:#1d1914;border-bottom:1px solid #33291f}
.logo{width:34px;height:34px;border-radius:9px;display:grid;place-items:center;background:linear-gradient(135deg,#f5b942,#e86a92);color:#1a1208;font-weight:800;font-size:19px;letter-spacing:-1px}
h1{font-size:19px;margin:0;font-weight:700}.sub{color:#b9ac9b;font-size:13px;margin-top:2px}
.badge{margin-left:auto;border:1px solid #f5b942;color:#f5b942;border-radius:999px;padding:4px 10px;font-size:12px;white-space:nowrap}
main{flex:1;width:100%;max-width:1060px;margin:0 auto;padding:20px;display:grid;gap:18px}
.card{background:#1c1712;border:1px solid #342a20;border-radius:14px;padding:18px}
h2{font-size:14px;text-transform:uppercase;letter-spacing:.08em;color:#c9bda9;margin:0 0 12px}
label{display:block;font-size:13px;color:#d8cdbb;margin:0 0 5px}
input,select{width:100%;padding:11px 12px;border-radius:9px;border:1px solid #4a3b2d;background:#120f0b;color:#f4efe5;font-size:16px;min-width:0}
input:focus,select:focus{outline:2px solid #f5b942;outline-offset:1px}
.row{display:grid;grid-template-columns:repeat(auto-fit,minmax(170px,1fr));gap:12px}
.field{margin-bottom:12px}.actions{display:flex;flex-wrap:wrap;gap:10px;margin-top:6px}
button{cursor:pointer;border:0;border-radius:10px;padding:12px 16px;font-size:15px;font-weight:700;background:#2a231c;color:#f4efe5}
button:hover{filter:brightness(1.12)}button.primary{background:#f5b942;color:#1a1208}button.danger{background:#c94d4d;color:#fff}
.hint{color:#b9ac9b;font-size:13px;line-height:1.45}.linkrow{display:flex;gap:8px;margin-top:6px}.linkrow input{font-size:13px}.linkrow button{white-space:nowrap;padding:10px 12px}
.stage{position:relative;background:#000;border:1px solid #342a20;border-radius:14px;overflow:hidden;aspect-ratio:16/9;width:100%}
.stage iframe{position:absolute;inset:0;width:100%;height:100%;border:0;background:#000}
.stage .empty{position:absolute;inset:0;display:grid;place-items:center;color:#8d8070;font-size:14px;padding:20px;text-align:center}
.guest main{max-width:900px;padding:0 0 18px;gap:0}.guest .bar{position:relative;z-index:2;display:flex;align-items:center;gap:10px;padding:12px 16px;background:#1d1914;border-bottom:1px solid #33291f}
.guest .bar .name{font-weight:700;overflow:hidden;text-overflow:ellipsis;white-space:nowrap}
.guest .stage{border-radius:0;border-left:0;border-right:0}
.guest .controls{padding:14px 16px;display:flex;flex-wrap:wrap;gap:10px;align-items:center;background:#1d1914}
.guest .controls button{flex:1;min-width:160px}
#viewPage{background:#000;overflow:hidden}#viewPage iframe{position:fixed;inset:0;width:100%;height:100%;border:0;background:#000}
#viewLoading{position:fixed;inset:0;display:grid;place-items:center;color:#777;font-family:system-ui,sans-serif;font-size:13px;pointer-events:none}
@media (max-width:640px){.badge{display:none}main{padding:14px}.guest .controls button{min-width:100%}}
"#;

const HOST_HTML: &str = r##"<!doctype html>
<html lang="ca"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>Litscast · Càmera remota</title><style>__PAGE_STYLE__</style></head>
<body>
<header><div class="logo">L</div><div><h1>Litscast · Càmera remota</h1><div class="sub">Convida algú a compartir la càmera del seu mòbil o ordinador</div></div><span class="badge">Màscara pròpia</span></header>
<main>
<section class="card">
<h2>1. Sala i invitació</h2>
<div class="row">
<div class="field"><label for="guest">Nom de l'invitat</label><input id="guest" value="Convidat" maxlength="40"></div>
<div class="field"><label for="quality">Qualitat</label><select id="quality"><option value="720p">720p · 2,5 Mb/s</option><option value="1080p" selected>1080p · 4,5 Mb/s</option><option value="360p">360p · 1,2 Mb/s</option></select></div>
<div class="field"><label for="base">Adreça pública per als enllaços</label><input id="base" placeholder="http://192.168.0.10:8787"></div>
</div>
<div class="actions"><button id="newRoom">Genera una sala nova</button><button id="reload">Actualitza els enllaços</button></div>
<div class="field" style="margin-top:14px"><label>Enllaç per a l'invitat (obre'l al navegador del mòbil o ordinador)</label><div class="linkrow"><input id="invite" readonly><button id="copyInvite">Copia</button></div></div>
<div class="field"><label>Adreça per a la font Navegador de Litscast</label><div class="linkrow"><input id="viewLink" readonly><button id="copyView">Copia</button></div></div>
<p class="hint" id="warn" style="display:none;color:#f0a35e"></p>
<p class="hint">Afegeix aquesta adreça com a font <b>Navegador</b> a l'escena de Litscast. La vista mostra només el vídeo de l'invitat, amb la marca de Litscast. Si l'invitat encara no ha començat, la imatge apareix quan comparteixi la càmera.</p>
</section>
<section class="card">
<h2>2. Vista prèvia</h2>
<div class="stage"><div class="empty" id="previewEmpty">Prem «Carrega la vista prèvia» per veure la càmera remota aquí mateix.</div><iframe id="previewFrame" allow="autoplay; fullscreen; camera; microphone" title="Vista prèvia de la càmera remota"></iframe></div>
<div class="actions"><button id="loadPreview" class="primary">Carrega la vista prèvia</button><button id="stopPreview">Atura la vista prèvia</button></div>
<p class="hint" id="previewStatus">La vista prèvia no porta so per evitar acoblament; la font Navegador de Litscast sí que el rep.</p>
</section>
</main>
<script>
const DEFAULT_BASE = __DEFAULT_BASE__;
const $ = id => document.getElementById(id);
const enc = encodeURIComponent;
function randomChars(n, alphabet) {
  const bytes = new Uint8Array(n);
  crypto.getRandomValues(bytes);
  let out = '';
  for (const b of bytes) out += alphabet[b % alphabet.length];
  return out;
}
const state = { id: '', pw: '' };
function newRoom() {
  state.id = 'litscast' + randomChars(10, 'abcdefghijklmnopqrstuvwxyz0123456789');
  state.pw = randomChars(12, 'ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz23456789');
}
function cleanBase() {
  return ($('base').value.trim() || DEFAULT_BASE).replace(/\/+$/, '');
}
function bitrate() {
  return $('quality').selectedOptions[0] && $('quality').value === '1080p' ? '4500' : ($('quality').value === '360p' ? '1200' : '2500');
}
function inviteUrl() {
  const params = `id=${enc(state.id)}&pw=${enc(state.pw)}&name=${enc($('guest').value.trim() || 'Convidat')}&quality=${enc($('quality').value)}&bitrate=${enc(bitrate())}`;
  return `${cleanBase()}/join?${params}`;
}
function viewUrl(preview) {
  return `${cleanBase()}/view?id=${enc(state.id)}&pw=${enc(state.pw)}&quality=${enc($('quality').value)}&bitrate=${enc(bitrate())}` + (preview ? '&preview=1' : '');
}
function refreshLinks() {
  $('invite').value = inviteUrl();
  $('viewLink').value = viewUrl(false);
  const local = /^https?:\/\/(127\.0\.0\.1|localhost)(:|\/|$)/.test(cleanBase());
  $('warn').style.display = local ? '' : 'none';
  $('warn').textContent = local
    ? 'Aquesta adreça només funciona en aquest ordinador. Per convidar un mòbil, posa la IP local de l\'ordinador o un túnel HTTPS a «Adreça pública».'
    : '';
}
async function copy(input) {
  input.select();
  try { await navigator.clipboard.writeText(input.value); }
  catch (e) { document.execCommand('copy'); }
  const old = input.value; input.value = 'Copiat!';
  setTimeout(() => { input.value = old; }, 900);
}
$('newRoom').onclick = () => { newRoom(); refreshLinks(); $('previewFrame').src = 'about:blank'; $('previewEmpty').style.display = 'grid'; };
$('reload').onclick = refreshLinks;
$('guest').oninput = refreshLinks;
$('quality').onchange = refreshLinks;
$('base').oninput = refreshLinks;
$('copyInvite').onclick = () => copy($('invite'));
$('copyView').onclick = () => copy($('viewLink'));
$('loadPreview').onclick = () => {
  $('previewEmpty').style.display = 'none';
  $('previewFrame').src = viewUrl(true);
  $('previewStatus').textContent = 'Esperant l\'invitat. Quan premi «Comença a compartir» a la seva pàgina, la imatge sortirà aquí.';
};
$('stopPreview').onclick = () => {
  $('previewFrame').src = 'about:blank';
  $('previewEmpty').style.display = 'grid';
  $('previewStatus').textContent = 'Vista prèvia aturada.';
};
newRoom();
$('base').value = DEFAULT_BASE;
refreshLinks();
</script>
</body></html>"##;

const JOIN_HTML: &str = r##"<!doctype html>
<html lang="ca"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>Litscast · Comparteix la càmera</title><style>__PAGE_STYLE__</style></head>
<body class="guest">
<div class="bar"><div class="logo">L</div><div><div class="name" id="title">Litscast</div><div class="sub">Càmera remota · invitació</div></div><span class="badge">Litscast</span></div>
<div class="stage"><div class="empty" id="empty">Encara no comparteixes la càmera. Prem el botó de sota per començar.</div><iframe id="frame" allow="camera; microphone; fullscreen; display-capture; autoplay" title="Càmera"></iframe></div>
<div class="controls"><button id="start" class="primary">Comença a compartir</button><button id="stop" class="danger" style="display:none">Atura i tanca</button></div>
<div class="controls" id="shareControls" style="display:none"><button id="micBtn">Micròfon: actiu</button><button id="camBtn">Càmera: activa</button></div>
<div class="controls"><p class="hint" id="status" style="margin:0;flex:1">En prémer, el navegador et demanarà permís per a la càmera i el micròfon. La imatge i el so van directament a l'operador de Litscast.</p></div>
<script>
const VDO = __VDO_ORIGIN__;
const params = new URLSearchParams(location.search);
const id = params.get('id') || '';
const pw = params.get('pw') || '';
const name = params.get('name') || 'Convidat';
const quality = ['720p', '1080p', '360p'].includes(params.get('quality')) ? params.get('quality') : '720p';
const bitrate = params.get('bitrate') || (quality === '1080p' ? '4500' : quality === '360p' ? '1200' : '2500');
const $ = s => document.getElementById(s);
const frameOrigin = new URL(VDO).origin;
let micOn = true;
let camOn = true;
function shareControls(show) {
  $('shareControls').style.display = show ? 'flex' : 'none';
}
function resetToggles() {
  micOn = true;
  camOn = true;
  $('micBtn').textContent = 'Micròfon: actiu';
  $('camBtn').textContent = 'Càmera: activa';
}
$('title').textContent = name + ' · Litscast';
function pushUrl() {
  const q = `push=${encodeURIComponent(id)}&password=${encodeURIComponent(pw)}&label=${encodeURIComponent(name)}&quality=${encodeURIComponent(quality)}&videobitrate=${encodeURIComponent(bitrate)}&cleanoutput&hideheader&noheader&transparent`;
  return `${VDO}/?${q}`;
}
function stop() {
  $('frame').src = 'about:blank';
  $('start').style.display = '';
  $('stop').style.display = 'none';
  shareControls(false);
  resetToggles();
  $('empty').style.display = 'grid';
  $('empty').textContent = 'Càmera aturada. Pots tancar aquesta pàgina.';
  $('status').textContent = 'Has aturat la càmera.';
}
function sendCommand(command) {
  try { $('frame').contentWindow.postMessage(command, frameOrigin); } catch (e) {}
}
if (!/^[A-Za-z0-9]{1,30}$/.test(id)) {
  $('start').disabled = true;
  $('empty').textContent = 'Falta el codi de la sala o no és vàlid. Demana un enllaç nou a l\'operador.';
  $('status').textContent = 'Aquest enllaç no és complet.';
} else {
  $('start').onclick = () => {
    $('empty').style.display = 'none';
    $('frame').src = pushUrl();
    $('start').style.display = 'none';
    $('stop').style.display = '';
    shareControls(true);
    $('status').textContent = 'Demanant permís per a la càmera i el micròfon…';
  };
  $('stop').onclick = stop;
  $('micBtn').onclick = () => {
    micOn = !micOn;
    sendCommand({ mic: micOn });
    $('micBtn').textContent = micOn ? 'Micròfon: actiu' : 'Micròfon: silenciat';
  };
  $('camBtn').onclick = () => {
    camOn = !camOn;
    sendCommand({ camera: camOn });
    $('camBtn').textContent = camOn ? 'Càmera: activa' : 'Càmera: aturada';
  };
  window.addEventListener('message', event => {
    if (event.source !== $('frame').contentWindow) return;
    if (!event.data || event.data.action !== 'push-connection') return;
    $('status').textContent = event.data.value
      ? 'Connectat amb Litscast. La càmera s\'està enviant.'
      : 'Esperant l\'operador de Litscast…';
  });
}
</script>
</body></html>"##;

const VIEW_HTML: &str = r##"<!doctype html>
<html lang="ca"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>Litscast · Vista de càmera remota</title><style>__PAGE_STYLE__</style></head>
<body id="viewPage">
<div id="viewLoading">Connectant la càmera remota…</div>
<iframe id="frame" allow="autoplay; fullscreen" title="Càmera remota"></iframe>
<script>
const VDO = __VDO_ORIGIN__;
const params = new URLSearchParams(location.search);
const id = params.get('id') || '';
const pw = params.get('pw') || '';
const quality = ['720p', '1080p', '360p'].includes(params.get('quality')) ? params.get('quality') : '1080p';
const bitrate = params.get('bitrate') || (quality === '1080p' ? '4500' : quality === '360p' ? '1200' : '2500');
const preview = params.get('preview') === '1';
const frame = document.getElementById('frame');
if (/^[A-Za-z0-9]{1,30}$/.test(id)) {
  const q = `view=${encodeURIComponent(id)}&password=${encodeURIComponent(pw)}&quality=${encodeURIComponent(quality)}&videobitrate=${encodeURIComponent(bitrate)}&solo&cleanoutput&hideheader&noheader&transparent` + (preview ? '&noaudio' : '');
  frame.src = `${VDO}/?${q}`;
  frame.addEventListener('load', () => { document.getElementById('viewLoading').style.display = 'none'; });
} else {
  document.getElementById('viewLoading').textContent = 'Falta el codi de la sala.';
}
</script>
</body></html>"##;

const NOT_FOUND_HTML: &str = r##"<!doctype html>
<html lang="ca"><head><meta charset="utf-8"><title>Litscast · No trobat</title><style>__PAGE_STYLE__</style></head>
<body><header><div class="logo">L</div><div><h1>Litscast · Càmera remota</h1></div></header><main><section class="card"><h2>Pàgina no trobada</h2><p class="hint">Torna a la <a href="/" style="color:#f5b942">configuració de càmera remota</a>.</p></section></main></body></html>"##;

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::Arc;
    use std::thread;

    fn config() -> Config {
        Config {
            base: "http://192.168.1.20:8787".into(),
            vdo: "https://vdo.ninja".into(),
        }
    }

    #[test]
    fn push_url_hides_obs_ninja_interface_and_encodes_values() {
        let url = push_url(
            "https://vdo.ninja",
            "litscastabc123",
            "p&ss word",
            "Anna Maria",
            "1080p",
            "4500",
        );
        assert!(url.starts_with("https://vdo.ninja/?push=litscastabc123&password=p%26ss%20word&label=Anna%20Maria&quality=1080p&videobitrate=4500"));
        assert!(url.contains("&cleanoutput&hideheader&noheader&transparent"));
    }

    #[test]
    fn view_url_is_clean_and_preview_is_muted() {
        let live = view_url("https://vdo.ninja", "room1", "secret", "720p", "2500", false);
        let preview = view_url("https://vdo.ninja", "room1", "secret", "720p", "2500", true);
        assert!(live.contains("view=room1&password=secret"));
        assert!(live.contains("&solo&cleanoutput&hideheader&noheader&transparent"));
        assert!(!live.contains("noaudio"));
        assert!(preview.ends_with("&noaudio"));
    }

    #[test]
    fn pages_show_litscast_mask_without_visible_obs_ninja_brand() {
        let host = render_page(HOST_HTML, &config());
        let join = render_page(JOIN_HTML, &config());
        let view = render_page(VIEW_HTML, &config());
        assert!(host.contains("Litscast · Càmera remota"));
        assert!(host.contains("\"http://192.168.1.20:8787\""));
        assert!(host.contains("Aquesta adreça només funciona en aquest ordinador"));
        assert!(join.contains("Comença a compartir"));
        assert!(join.contains("Micròfon: actiu"));
        assert!(join.contains("postMessage(command, frameOrigin)"));
        assert!(join.contains("cleanoutput&hideheader&noheader&transparent"));
        assert!(view.contains("view=${encodeURIComponent(id)}"));
        for page in [host, join, view] {
            assert!(!page.contains("OBS.Ninja"));
            assert!(!page.contains("OBS Ninja"));
            assert!(!page.contains("VDO.Ninja"));
        }
    }

    #[test]
    fn server_answers_mask_routes_and_404() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let stop = Arc::new(AtomicBool::new(false));
        let stop_thread = stop.clone();
        thread::spawn(move || {
            listener.set_nonblocking(true).unwrap();
            while !stop_thread.load(Ordering::Relaxed) {
                match listener.accept() {
                    Ok((mut stream, _)) => {
                        let _ = stream.set_nonblocking(false);
                        let _ = handle(&mut stream, &config());
                    }
                    Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                        thread::sleep(Duration::from_millis(10));
                    }
                    Err(_) => break,
                }
            }
        });
        let base = format!("http://127.0.0.1:{port}");
        for (path, needle) in [
            ("/", "Litscast · Càmera remota"),
            ("/join", "Comparteix la càmera"),
            ("/view", "Vista de càmera remota"),
            ("/health", "ok"),
        ] {
            let body: String = ureq::get(&format!("{base}{path}")).call().unwrap().body_mut().read_to_string().unwrap();
            assert!(body.contains(needle), "{path}: {body}");
        }
        match ureq::get(&format!("{base}/missing")).call().unwrap_err() {
            ureq::Error::StatusCode(code) => assert_eq!(code, 404),
            other => panic!("expected 404, got {other:?}"),
        }
        stop.store(true, Ordering::Relaxed);
    }
}
