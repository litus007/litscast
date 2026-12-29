# Browser sources

Browser sources (`kind = "browser"`) render a local file or URL at a configured
`width`, `height` and `fps` with transparent background, optional custom CSS,
and optional isolated page audio (`control_audio = true`, the default).

## Process model per platform

  owns an offscreen `NSWindow` and `WKWebView` on `litscastd`'s main thread
  (WebKit's WebContent, GPU and Networking work runs in Apple's own XPC helper
  processes).
- **Windows (`crates/litscast-browser/src/win.rs`, `crates/litscast-browser-host`):**
  Each browser source runs in a dedicated `litscast-browser.exe` helper process
  inside a kill-on-close Job Object, hosting a `CoreWebView2CompositionController`
  whose root `Visual` is captured offscreen with `Windows.Graphics.Capture`
  (`GraphicsCaptureItem::CreateFromVisual`).
  Each browser source runs in a dedicated `litscast-browser` helper process on a
  private `gtk4-broadwayd` display with `webkit6::WebView`, supervised with
  memory and hang watchdogs.

## Video capture reference points and pacing

Every browser video frame is stamped on the engine's host clock (`Time`) at its
capture reference point rather than when pixels finish readback or arrive over
the helper pipe:

  absolute `NOTE_CRITICAL | NOTE_MACHTIME` kqueue timer) ticks at the source's
  configured `fps` (`30 Hz` for a `30 fps` source) and dispatches
  `takeSnapshotWithConfiguration` on the main queue when no snapshot is in
  flight. Once the session `Timeline`'s epoch (`grid`) is started, the pacer
  phase-aligns its deadlines to `grid.add_ticks(k, fps) + 1 / (2 * fps)` so each
  snapshot's reference timestamp `host_time() - 1 / (2 * fps)` (`16.67 ms` at
  `30 fps`, `8.33 ms` at `60 fps`, captured when the snapshot is requested
  before `NSImage` rasterization) lands on the recorder slot boundary
  (`grid.add_ticks(k, fps)`) plus main-queue dispatch latency (centered inside
  `IsoRunner`'s `±1 / (2 * fps)` selection window), eliminating run-to-run
  `33.33 ms` beat drift
  between the snapshot pacer and `IsoRunner` / program composition. Frames are
  never retried back-to-back on slow hosts, avoiding WebContent main-thread
  starvation.
- **Windows:** `litscast-browser.exe` subscribes to
  `Direct3D11CaptureFramePool::FrameArrived`. When a pacer tick precedes DWM's
  composition vblank (`TryGetNextFrame` empty), the helper wakes immediately on
  `FrameArrived` and phase-aligns its `fps` pacer to DWM's vblank instead of
  waiting another full `1 / fps` interval. After staging readback and
  unpremultiply, the helper emits a `FRMT` record carrying
  `age_us = (now_qpc - frame.SystemRelativeTime())`, and `litscast-browser-host`
  stamps the frame at `arrived - min(age_us, 500 ms)`.
  `1 / fps` schedule (skipping ticks while a snapshot is in flight rather than
  running snapshots back-to-back) and emits `FRMT` with
  `age_us = 1 / (2 * max(fps, 60)) + snapshot_and_download_elapsed`.

On every platform, computed frame timestamps are clamped to at least
`previous_frame + 1 ns` so variable snapshot or readback durations can never
reorder frame timestamps.

| Build / snapshot rate | Size @ 30 fps | `litscastd` CPU | `WebContent` CPU | `WebKit.GPU` CPU | Total CPU |
|---|---|---:|---:|---:|---:|
| `main` (`30 Hz` `NSTimer`, completion stamp) | `320x180` | `21.40%` | `10.38%` | `7.38%` | `39.71%` |
| `60 Hz` poll + request stamp | `320x180` | `23.09%` | `11.37%` | `9.03%` | `44.09%` |
| **`fps` (`30 Hz`) kqueue pacer + request stamp** | `320x180` | **`21.60%`** | **`10.48%`** | **`7.33%`** | **`40.01%`** |
| `main` (`30 Hz` `NSTimer`, completion stamp) | `1920x1080` | `17.27%` | `5.74%` | `16.62%` | `39.93%` |
| `60 Hz` poll + request stamp | `1920x1080` | `22.31%` | `5.74%` | `27.40%` | `55.75%` |
| **`fps` (`30 Hz`) kqueue pacer + request stamp** | `1920x1080` | **`17.36%`** | **`5.89%`** | **`16.72%`** | **`40.27%`** |

At `1920x1080@30`, polling at `60 Hz` cost `+15.8` percentage points of CPU
(`WebKit.GPU` `16.6% -> 27.4%`, `litscastd` `17.3% -> 22.3%`). Replacing
`NSTimer` (which lost 112 ticks over 62 s to RunLoop timer coalescing) with
`pacing::sleep_until` at exact `fps` (`30 Hz`) keeps CPU identical to `main`
(`40.27%` vs `39.93%`) while delivering `1858/1860` unique snapshots in 62 s
with `0.00 ms` A/V drift (`-28.77 ms` median).

## Page audio capture and the A/V sync model

When `control_audio = true`, `audio.js` redirects the page's WebAudio connections
to `AudioContext.destination` and same-origin `<video>`/`<audio>` elements
(`createMediaElementSource`) into a silent tap (`AudioWorkletNode`, with a
`ScriptProcessorNode` fallback for strict CSP pages) so page sound goes to the
recorder instead of the host's speakers.

### Run-anchored wall-clock timing and slew bound

1. `audio.js` buffers 1,024 stereo frames (`21.33 ms` at 48 kHz) and posts each
   chunk with `Date.now()` in microseconds (`endUs`) plus a `resumed` flag (`+`
   after an intentional `suspend()`/`resume()`, context handoff, or worklet gap;
   `@` for continuous chunks). An uncaptured keepalive oscillator feeds input 1
   of `AudioWorkletNode` (`process()` reads only `inputs[0]`) so WebKit never
   marks a silent offscreen `WKWebView` graph idle and throttles `AudioContext`
   rendering to `2 Hz` (`~520 ms` quanta).
2. To distinguish an involuntary `>= 30 ms` render hiccup right before
   `suspend()` from a late `pause` message arriving after the pause gap, the
   worklet records `gapEndMs` and only consumes `pause` immediately when
   `gapEndMs > pause.at`; otherwise it flushes pre-pause frames as `Continuous`
   and keeps `pauseArmed` set for the real suspend hole.
3. Output-latency compensation is **effectively fixed at each continuous run's
   first chunk**: `audio.js` locks `lockedLatencyUs` once the backend reports a
   non-zero `outputLatency`, and `BrowserAudioStamper`
   (`crates/litscast-engine/src/time.rs`) stitches `Continuous` chunks
   sample-accurately (`at = next`) from the run's first chunk whenever
   `|desired_at - next| < 150 ms` (`RESYNC`), re-anchoring only on a `Resumed`
   boundary or `>= 150 ms` resync so a host default-output change mid-run cannot
   jump timestamps or synthesize a false gap.
4. In a `> MIX_DELAY` startup or IPC burst (`desired_at < now - MAX_LAG`, where
   `MAX_LAG = 195 ms` sits inside `MIX_DELAY = 200 ms`),
   `BrowserAudioStamper::stamp_timed` drops chunks whose target falls before the
   lag limit (`None`) for up to `1 s` of real time while keeping `PageClock` on
   its wall-anchored origin, and reports one coalesced gap ending at the first
   retained chunk so the live tail stays aligned without overlap instead of
   placing stale audio at the live edge. If continuous lag drops persist for
   `>= 1 s` of real time, `stamp_timed` reports the accumulated gap and falls
   back to the self-healing `now - MAX_LAG` clamp; and `BrowserAudioStamper::finish`
   flushes any shorter pending gap on source stop or document reload.
5. Over long takes, `PageClock::observe_wall` runs a 64-chunk (`~1.37 s`)
   tumbling min-filter on `wall_us - end_us` (picking the lowest-IPC-delay chunk
   in each window) so NTP wall-clock slew relative to the monotonic host clock
   cannot accumulate past `MAX_LAG` (`195 ms`).

### Output-latency model: `<video>` elements vs WebAudio

A recording should match what a viewer of the page would see and hear, without
baking an unrelated Bluetooth headphone delay into WebAudio animations when the
captured audio never plays through those headphones. Hardware measurements
across `<video>` MP4 playback and WebAudio (`raw currentTime` vs
`getOutputTimestamp()`) revealed two distinct browser behaviors:

### Measured A/V offsets (`beep_pts - flash_pts`, 30 fps)

| Platform & default output | `base + output` | `<video>` MP4 | WebAudio (`currentTime` / `rAF`) | WebAudio (`getOutputTimestamp` / `rAF`) |
|---|---:|---:|---:|---:|
| Windows RTX 5070 — USB WASAPI | `10.0 + 40.0 = 50.0 ms` | **`-7.81 ms`** (`+54.29 ms` with `outputLatency`) | **`-16.15 ms`** 16 s / **`-17.40 ms`** 60 s (was `-87.73 ms`) | `-82.81 ms` (page-delayed draw + 67 ms DWM) |

### End-to-end test coverage (`scenario_browser_audio_gap` Take 3)

`scenario_browser_audio_gap` Take 3 (`scripts/e2e.py`) checks simultaneous
canvas flash + WebAudio beep pulses on both `web` and `program` using
`browser_sync_check`:

- **Why `browser_sync_check` differs from `test_pattern` + `tone`:** Engine-internal
  `test_pattern` + `tone` share one sample/slot clock, so a flash is never split
  across adjacent slots. An asynchronous browser page (`requestAnimationFrame`
  at `~60 Hz`) captured at `30 fps` (`33.33 ms` slots) can land a flash in either
  adjacent slot even at zero mean offset (`e.g. +33.85 ms` when a `0.52 ms` beep
  lands just past slot `N` while `rAF` painted into slot `N - 1`). Take 3
  therefore uses a per-pulse bound of **`1 / fps + 2 ms`** (`35.33 ms` at
  `30 fps`) to cover adjacent-slot quantization plus jitter, steps its pulse
  period by **`26 / 27 s`** (`28 + 8/9` frames at `30 fps`) so 9 interior pulses
  sample all 9 sub-frame phases rather than aliasing to one fixed phase, and
  enforces **`|median(beep - flash)| <= 0.5 / fps`** (`16.67 ms` at `30 fps`) so
  any constant shift of half a frame or more fails.
- **Hardware vs hosted runners:** Test Macs and Windows GPU hardware
  run Take 3 strictly (`lost = None`, zero writer drops, zero audio dropouts,
  hold-accounted per-pulse bound of **`1 / fps + 1 / 60 + 2 ms`** (`52.0 ms` at
  `30 fps`, with no median gate) because two free-running `30 Hz` timers
  (`litscast-browser`'s `glib::timeout` snapshot loop and `litscastd`'s
  `IsoRunner`) lock to a random phase in `[0, 33.3 ms)` per run and combine with
  `60 Hz` `rAF` (`16.7 ms`) for a `50.0 ms` physical span, while still catching
  hardware, leaving WebKit's dummy `AudioWorklet` `nanosleep` timer subject to
  `> 150 ms` timer-coalescing stalls, #203) and Windows software-WARP VMs
  (`windows-latest` and cloud VMs, which have no GPU and no audio output device,
  so `AudioContext` reports `0 ms` WASAPI latency against `32–66 ms` CPU
  Chromium + WARP DWM composition) skip Take 3 while keeping `win_browser`
  strict on `windows-latest`.

## Litscast's own pages: chat

A `chat` source (`crates/litscast-engine/src/chat.rs` and `chat/`) is a page
built into the engine, rendered like any browser source. The differences:

- **Where it is.** Written to an owner-only temporary folder while the source
  runs. It holds the settings; messages exist only in the page's memory.
- **What it can reach.** Its content policy allows its own script and style,
  `wss://irc-ws.chat.twitch.tv` and pictures from
  `https://static-cdn.jtvnw.net`, nothing else. Everything in a message is
  untrusted: text becomes text nodes, a colour must match `#rrggbb`, and an
  emote's id must match a pattern before it goes into an address.
- **What it tells the engine** (`BrowserPage::own`; the page posts text to the
  `litscastPage` handler, which helpers forward as a `PAGE` record):
  `paint MS` when what it draws changes, `ready` once it has joined, `warn …`
  pictures only when it changes, so `paint` isn't forwarded.
- **Opening.** The chat page supplies pictures as soon as it opens. The
  program and chat ISO can record and split while Twitch is unreachable.
  A channel change during ISO recording waits until the recording stops.
  The source stays `opening` with the reason in `detail` until the channel
  joins or fails. `apply_checked` and `litscast.wait` for `settled` wait for
  that outcome, so they can time out during an outage.
  Twitch says nothing about a channel that doesn't exist, so one that isn't
  joined 4.5 s after connecting is reported as missing. Before the first join
  a connection failure leaves the source `opening` with a `warning`. After a
  join the source stays `running` with a `warning` during an outage. In both
  cases the page keeps trying, up to 30 s apart.

CPU on an M5 Max, a 1120×1560 chat on a 4K canvas, all processes, percent of
one core: a busy channel (about 5 pictures a second) 15%, a silent one 0.6%,
the same as the engine with no chat.

`LITSCAST_TEST_TWITCH_CHAT=ws://127.0.0.1:PORT` points it at a stand-in server;
no other address is accepted. `scripts/e2e.py --only chat` uses it.