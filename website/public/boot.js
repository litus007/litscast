import { bootRune, selectGpuVariant } from '/loader.js';

const BUILD = '6da9c508';
const RAW_WASM = { webgpu: 14667409, webgl: 16416265 };
const WIRE_LABEL = { webgpu: '4.2 MB', webgl: '4.8 MB' };
const LATEST_PAGE = 'https://github.com/anomalyco/litscast/releases/latest';
const LATEST_API = 'https://api.github.com/repos/anomalyco/litscast/releases/latest';
const DOWNLOAD_ORIGIN = 'https://github.com';
const DOWNLOAD_PREFIX = '/anomalyco/litscast/releases/download/';

// ── OS-aware download ────────────────────────────────────────────────────────
const download = document.querySelector('#download');
const systems = document.querySelector('select');
const platformEl = document.querySelector('#platform');
const rawPlatform = navigator.userAgentData?.platform || navigator.platform || '';

function matchAsset(os, name) {
  if (os === 'Mac') return /-arm64\.dmg$/i.test(name);
  if (os === 'Windows') return /-windows-x64-setup\.exe$/i.test(name);
  return false;
}

function safeDownloadUrl(raw) {
  if (typeof raw !== 'string') return null;
  try {
    const url = new URL(raw);
    return url.origin === DOWNLOAD_ORIGIN
      && !url.username
      && !url.password
      && url.pathname.startsWith(DOWNLOAD_PREFIX)
      && url.pathname.length > DOWNLOAD_PREFIX.length
      ? url.href
      : null;
  } catch {
    return null;
  }
}

let latestReleasePromise = null;
let downloadPending = false;

function fetchLatestRelease() {
  if (!latestReleasePromise) {
    latestReleasePromise = Promise.resolve()
      .then(() => fetch(LATEST_API, {
        headers: { Accept: 'application/vnd.github+json' },
        signal: AbortSignal.timeout(1800),
      }))
      .then((res) => (res.ok ? res.json() : null))
      .catch(() => null)
      .then((rel) => {
        if (!Array.isArray(rel?.assets)) {
          latestReleasePromise = null;
          return null;
        }
        return rel;
      });
  }
  return latestReleasePromise;
}

function selectPlatform() {
  platformEl.textContent = systems.value;
  download.setAttribute('aria-label', `Baixa per a ${systems.value}`);
  download.href = LATEST_PAGE;
}
const detected = /^win/i.test(rawPlatform) || /windows/i.test(navigator.userAgent)
  ? 'Windows'
  : (/linux/i.test(`${rawPlatform} ${navigator.userAgent}`) && !/android|cros/i.test(navigator.userAgent) ? 'Linux' : 'Mac');
// Only offer what index.html lists; setting an unlisted value blanks the picker.
systems.value = [...systems.options].some((o) => o.value === detected) ? detected : systems.options[0].value;
systems.addEventListener('change', selectPlatform);
selectPlatform();

download.addEventListener('click', async (event) => {
  if (event.button || event.metaKey || event.ctrlKey || event.shiftKey || event.altKey) return;
  if (downloadPending) {
    event.preventDefault();
    return;
  }
  const os = systems.value;
  // Linux ships Ubuntu 24.04/Debian 12 .debs, tarballs, and SHA256SUMS on the release page.
  if (os === 'Linux') return;
  event.preventDefault();
  downloadPending = true;
  download.setAttribute('aria-busy', 'true');
  let dest = LATEST_PAGE;
  try {
    const rel = await fetchLatestRelease();
    const hit = rel?.assets.find((a) => typeof a?.name === 'string' && matchAsset(os, a.name));
    dest = safeDownloadUrl(hit?.browser_download_url) || LATEST_PAGE;
  } finally {
    downloadPending = false;
    download.removeAttribute('aria-busy');
  }
  location.assign(dest);
});

// ── Streaming WASM progress & slow-connection handling ───────────────────────
const poster = document.querySelector('#poster');
const progress = document.querySelector('#progress');
const progressBar = document.querySelector('#progress-bar');
const pill = document.querySelector('#pill');
const pillText = document.querySelector('#pill-text');
const pillBtn = document.querySelector('#pill-btn');

let done = false;
let stallTimer = 0;

function setProgress(frac, label) {
  if (done) return;
  const clamped = Math.max(0.04, Math.min(0.99, frac));
  progress.hidden = false;
  progress.classList.remove('is-indet');
  progress.setAttribute('aria-valuenow', String(Math.round(clamped * 100)));
  progressBar.style.transform = `scaleX(${clamped.toFixed(3)})`;
  if (label) {
    pill.hidden = false;
    pillText.textContent = label;
  }
}

function setPrompt(text, btnLabel, onClick) {
  if (done) return;
  clearTimeout(stallTimer);
  progress.hidden = true;
  pill.hidden = false;
  pillText.textContent = text;
  if (btnLabel && onClick) {
    pillBtn.textContent = btnLabel;
    pillBtn.hidden = false;
    pillBtn.onclick = () => {
      pillBtn.hidden = true;
      onClick();
    };
  } else {
    pillBtn.hidden = true;
  }
}

function finish() {
  if (done) return;
  done = true;
  clearTimeout(stallTimer);
  try { sessionStorage.removeItem(RETRY_KEY); } catch { /* ignore */ }
  poster.hidden = true;
  progress.hidden = true;
  pill.hidden = true;
}

const RETRY_KEY = 'litscast:webgl-retry';
const MAX_RETRIES = 2;

// A cold WebGL start can hit the shader compilation timeout on the first
// load. Reload once or twice: the browser's shader cache is warm by then.
function retryWebgl() {
  if (done || activeVariant !== 'webgl' || !booted) return false;
  let attempts = 0;
  try { attempts = Number(sessionStorage.getItem(RETRY_KEY) || 0); } catch { return false; }
  if (attempts >= MAX_RETRIES) return false;
  try { sessionStorage.setItem(RETRY_KEY, String(attempts + 1)); } catch { return false; }
  booted = false;
  setProgress(0.1, 'Recuperant la vista');
  setTimeout(() => location.reload(), 600);
  return true;
}

document.addEventListener('litscast:ready', finish, { once: true });

// Wrap fetch solely to report decompressed streaming progress for *_bg.wasm
// while keeping WebAssembly.instantiateStreaming intact.
const origFetch = globalThis.fetch.bind(globalThis);
let activeVariant = 'webgpu';
globalThis.fetch = async (input, init) => {
  const url = typeof input === 'string' ? input : (input instanceof Request ? input.url : String(input));
  const res = await origFetch(input, init);
  if (done || !res.ok || !/\.wasm(\?|$)/.test(url)) return res;
  if (typeof TransformStream !== 'function' || !res.body) {
    progress.classList.add('is-indet');
    return res;
  }
  const expectedRaw = url.includes('app-webgl') ? RAW_WASM.webgl : (RAW_WASM[activeVariant] || RAW_WASM.webgpu);
  let loaded = 0;
  let lastPaint = 0;
  const ts = new TransformStream({
    transform(chunk, controller) {
      loaded += chunk.byteLength;
      const now = performance.now();
      if (now - lastPaint > 90 || loaded >= expectedRaw) {
        lastPaint = now;
        const frac = loaded / expectedRaw;
        setProgress(frac, frac >= 0.99 ? 'Arrencant' : `Carregant ${Math.min(99, Math.round(frac * 100))}%`);
      }
      controller.enqueue(chunk);
    },
    flush() {
      setProgress(0.99, 'Arrencant');
    },
  });
  const headers = new Headers();
  headers.set('content-type', res.headers.get('content-type') || 'application/wasm');
  return new Response(res.body.pipeThrough(ts), { status: res.status, statusText: res.statusText, headers });
};

let booted = false;
let gpuSelection = null;
async function startApp() {
  if (booted || done) return;
  booted = true;
  if (gpuSelection) activeVariant = gpuSelection.variant;
  setProgress(0.05, `Carregant ${WIRE_LABEL[activeVariant]}`);
  clearTimeout(stallTimer);
  stallTimer = setTimeout(() => {
    if (!done) setPrompt('Connexió lenta', 'Recarrega', () => location.reload());
  }, 45000);
  try {
    await bootRune({
      baseUrl: '',
      cacheBust: BUILD,
      selection: gpuSelection,
      onFallback: () => {
        activeVariant = 'webgl';
        setProgress(0.1, 'Passant a WebGL');
      },
    });
  } catch (err) {
    console.error(err);
    booted = false;
    setPrompt('Vista prèvia no disponible', 'Torna-ho a provar', startApp);
  }
}

window.addEventListener('runepanic', (e) => {
  e?.preventDefault?.();
  if (retryWebgl()) return;
  booted = false;
  setPrompt('Vista prèvia no disponible', 'Torna-ho a provar', () => location.reload());
});
window.addEventListener('runegpufallback', (e) => {
  // Defer a microtask so loader.js's one-shot WebGL2 reload can call preventDefault first.
  queueMicrotask(() => {
    if (e?.defaultPrevented || done) return;
    if (retryWebgl()) return;
    booted = false;
    setPrompt('Vista prèvia no disponible', 'Torna-ho a provar', () => location.reload());
  });
});

// Check GPU variant first (zero bytes fetched), then respect Data Saver / 2G.
try {
  gpuSelection = await selectGpuVariant();
  activeVariant = gpuSelection.variant;
} catch { /* default webgpu */ }

const conn = navigator.connection || navigator.mozConnection || navigator.webkitConnection;
const constrained = !!(conn && (conn.saveData || /^(slow-)?2g$/.test(conn.effectiveType || '')));
if (constrained) {
  setPrompt('Vista prèvia estàtica', `Carrega l’app (${WIRE_LABEL[activeVariant]})`, startApp);
} else {
  startApp();
}