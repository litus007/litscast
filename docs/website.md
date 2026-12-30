# litscast.com

The site is one static page in `website/public/` that mounts a prebuilt Rune
WebAssembly build of the Litscast desktop UI (dual WebGPU and WebGL2 fallback)
under a minimal header (Litscast, an OS-aware Download picker, and GitHub).
While the WebAssembly bundle streams in, a static preview image and a 2 px
progress bar are shown; on Data Saver or 2G connections, loading waits for a
click. No site bundler runs at deploy time: `website/public/` is served as is
from the domain root, and `website/` around it holds only the deploy config.

The committed WebAssembly bundle (`BUILD = '6da9c508'` in `boot.js`) is a
prebuilt `0.0.11` browser demo; the `wasm32` build target for `litscast-rune`
is not yet on `main`, so releases do not rebuild it automatically.

## Hosting and deployment

### Vercel

`vercel.json` in the repository root deploys the site as a static project
with no build step: `framework: null`, `outputDirectory: website/public` and
`cleanUrls: true`. The CSP, security headers and cache rules from `_headers`
are repeated in `vercel.json` because Vercel ignores Cloudflare's `_headers`.
The repository also holds the Rust app, the Android app and the docs, so
Vercel's import screen sees a monorepo. To keep the project small and avoid
wrong framework detection, import `https://github.com/litus007/litscast` and
set **Root Directory** to `website/public`. That folder has its own
`vercel.json` with the same headers and cache rules, so no build is needed.
Do not run the `npm` scripts under `website/`, which are only for Cloudflare.

If you keep the repository root as Root Directory instead, the root
`vercel.json` already sets `outputDirectory: website/public`; `.vercelignore`
keeps the other folders out of the upload.

### Cloudflare

litscast.com is a Cloudflare Worker with static assets and no code of its own:
`litscast-site`, on the `anomaly-production` account
(`15d29c8639fd3733b1b5486a2acfd968`), serving `litscast.com` and
`www.litscast.com` (zone `litscast.com`, Always Use HTTPS). The config, in
`website/`:

- `cloudflare.config.ts`: the Worker's name, compatibility date, domains and
  observability, and how assets are served: `notFoundHandling: "404-page"`
  (a missing path gets `404.html` with status 404) and
  `htmlHandling: "auto-trailing-slash"`;
- `wrangler.config.ts`: the assets directory, `public/`;
- `package.json` and `package-lock.json`: the pinned `cf` and `wrangler`
  that package and deploy it.

Only `public/` is uploaded. `node_modules/` and the build output
`.cloudflare/` stay out of git (`website/.gitignore`) and out of the upload.

Before minting any credential, the job runs `npm ci` and `npx cf deploy --dry-run`. It then assumes `arn:aws:iam::604439173067:role/github/litscast-production` via OIDC (`output-env-credentials: false`), mints a short-lived, step-scoped Cloudflare token with `.github/release/cloudflare-token.sh` (no stored Cloudflare token), runs `npx cf deploy`, and smoke-tests `/`, `/nope` (404), `/llms.txt`, `/img/og-0.0.11.jpg` and `/app_bg.wasm` (`Content-Type: application/wasm` and Brotli wire size).

To dry-run asset packaging locally from `website/`:

```sh
npm ci            # once, and after package-lock.json changes
npm run check     # cf deploy --dry-run --profile work: builds, uploads nothing
```

`npm run deploy` (`cf deploy --profile work`) remains in `package.json`, but
requires write permission on `anomaly-production` (read-only accounts receive
403); use `deploy-website.yml` for production deploys.

## Files the site serves

Everything in `website/public/`:

- `index.html`, `404.html`, `llms.txt`, `robots.txt`, `sitemap.xml`,
  `site.webmanifest`, `favicon.ico` and `_headers` (response headers, which
  Cloudflare applies and doesn't serve as a file);
- `style.css`, `boot.js` (OS-aware download handler, streaming WASM progress,
  Data Saver / 2G prompt, and `BUILD` / `RAW_WASM` / `WIRE_LABEL`) and
  `loader.js` (dual-GPU variant selector and WebGL2 fallback loader,
  originally copied from Rune's `scripts/web-loader.mjs`);
- `app.js` and `app_bg.wasm` (WebGPU build), `app-webgl.js` and
  `app-webgl_bg.wasm` (WebGL2 fallback build), and `snippets/`
  (`wasm-bindgen` JS helpers in hashed subdirectories);
- `img/`: `favicon.svg`, `icon-32.png`, `icon-64.png`, `icon-192.png`,
  `icon-512.png`, `apple-touch-icon.png`, `og-0.0.11.jpg` (1200×630 Open
  Graph preview), `preview-desktop.jpg` and `preview-mobile.jpg` (static
  first-frame posters);
- `media/`: `litscast-sans.woff2`, `litscast-display.woff2` and
  `MartianMono-ExtraLight.woff2` with `LICENSE-mona-sans`,
  `LICENSE-hubot-sans` and `LICENSE-martian-mono` (Mona Sans and Hubot Sans
  are renamed for their OFL Reserved Font Names); demo loops
  `cam-cream-loop.mp4` and `solstice-loop.mp4`; stills `cam-cream.jpg`,
  `screen-cad.jpg`, `screen-wave.jpg` and `solstice-3.jpg`; and `favicon.svg`.
  Do not rename files in `media/` without rebuilding the WebAssembly binaries:
  `./media/...` paths are baked into `app_bg.wasm` and `app-webgl_bg.wasm`.
  Those binaries come from the earlier Isocast build, so they still request
  `./media/isocast-sans.woff2` and `./media/isocast-display.woff2`; keep those
  two aliases next to the `litscast-*` files. The WebGPU/WebGL glue in
  `app.js` and `app-webgl.js` maps the old `isocast-rune-*` snippet module
  name to the committed `litscast-rune-*` helper, and the demo canvas keeps
  the `#isocast` id that the binary looks up.

## Headers, CSP and caching

`_headers` applies these headers to `/*`:

- **Content-Security-Policy:** `default-src 'none'`;
  `script-src 'self' 'wasm-unsafe-eval' https://static.cloudflareinsights.com/beacon.min.js/`
  (WebAssembly execution, never JS `eval`, plus the Cloudflare Web Analytics
  beacon); `style-src 'self' 'unsafe-inline'` (Rune injects runtime
  accessibility and cursor `<style>` nodes); `img-src 'self' blob: data:`;
  `media-src 'self' blob:`; `font-src 'self' data:`;
  `worker-src 'self' blob:`; `connect-src 'self' https://api.github.com`
  `base-uri 'none'`; `form-action 'none'`; `frame-ancestors 'none'`.
- **Other security headers:** `X-Content-Type-Options: nosniff`,
  `Referrer-Policy: strict-origin-when-cross-origin`,
  `Permissions-Policy: camera=(), microphone=(), geolocation=(), payment=(), usb=()`,
  `Cross-Origin-Opener-Policy: same-origin`, `X-Frame-Options: DENY` and
  `Strict-Transport-Security: max-age=31536000`.

Cache rules in `_headers`:

- `/`, `/index.html`, `/404.html`, `/style.css`, `/boot.js`, `/loader.js` and
  `/llms.txt`: `public, max-age=0, must-revalidate` (`/llms.txt` also sets
  `Content-Type: text/plain; charset=utf-8`).
- `/*.wasm`, `/app.js`, `/app-webgl.js` and `/snippets/*`:
  `public, max-age=31536000, immutable`. `snippets/` uses `wasm-bindgen`
  content hashes, while `app*.js` and `*_bg.wasm` rely on `?v=<BUILD>` passed
  by `boot.js` — always bump `BUILD` (along with `RAW_WASM` and `WIRE_LABEL`)
  when replacing them, or clients can stay pinned to stale or mismatched
  files for up to a year.
- `/media/*`: `public, max-age=3600, must-revalidate` (unhashed filenames, no
  `?v=`, so not `immutable`).
- `/img/*` and `/favicon.ico`: `public, max-age=604800`.

## Preview

Serve `website/public/` locally with a static server that serves `.wasm` as
`application/wasm` (for example `python -m http.server 8000 --bind 127.0.0.1
--directory website/public`). Check `_headers` and 404 handling on the deployed
site (`curl -sI https://litscast.com/nope`).

## A new release

The page has no hardcoded release version (`data-version` was removed with the old static site).

After publishing a release, verify the Download button and check the claims in
`index.html` and `llms.txt` against the release notes
([docs/releasing.md](releasing.md), "Cut a release", step 8). If you refresh the embedded Rune WebAssembly bundle, keep `loader.js`'s
`options.selection` and `onFallback` support intact, bump `BUILD`, `RAW_WASM`
and `WIRE_LABEL` in `boot.js`, and update `img/preview-*.jpg` and the Open
Graph image (plus its path in `index.html` and `deploy-website.yml`).