# How Litscast works

```text
        │                │                │              │
        └────────────────┴───── JSON-RPC ─┴──────────────┘
                      over a local Unix socket
                                 │
   ┌─────────────────────────────┴──────────────────────────────┐
   │ litscastd (the engine)                                      │
   │   setup document (revisioned)  ·  one clock  ·  scenes     │
   │   GPU compositor (wgpu)  ·  audio mixer  ·  plugin host    │
   └──────────┬───────────────────────────────────┬─────────────┘
     capture: ScreenCaptureKit,          encode and write: VideoToolbox,
```

- **One engine, many clients.** `litscastd` does all the work: capture,
  compositing, mixing, encoding, writing files and streaming. The app, the
  `litscast` command, MCP and plugins are thin clients of one method table.
  No feature exists only in the app.
- **One document.** A setup is plain data (TOML for people, JSON for the
  API) with one JSON Schema (`litscast setup schema`). Clients read it, plan
  a change and apply it at a revision, so the app, a script and an agent
  can change the same setup without overwriting each other.
- **Ids, not names.** Sources, scenes and items have stable ids.
- **One clock.** The program and every ISO file share one clock; each
  recording writes a `session.json` that says where every file starts, plus
  scene switches and markers.
- **Crash-tolerant files.** Recordings are fragmented movies (500 ms fragments
  fragments stay playable and are repaired on the next launch; only the
  trailing fragment is lost, and a file killed before its first fragment may
  (`F_FULLFSYNC`) on pause and Stop, with periodic flushing off by default
  (`LITSCAST_CRASH_SAFE_FSYNC_SECONDS=0`; `LITSCAST_CRASH_SAFE=0` still selects
  and kernel panics are still not covered between flushes: while periodic
  flushing is off during an active recording, what the OS still held in memory
  can be lost, and how much survives isn't guaranteed
  ([crash-safe takes](crash-safe-takes.md)). The engine checks disk space
  before it starts and reports every dropped frame.

## Crates

| Crate | Job |
|---|---|
| `litscast-protocol` | The setup document, validation, JSON Schema and API types |
| `litscast-engine` | Sessions, clock, recording, scenes, compositor, mixer, plugins |
| `litscast-platform-windows` | Windows capture, NVENC / Media Foundation encoding, file writing, devices |
| `litscast-daemon` | `litscastd`: the engine process and its control socket |
| `litscast-client` | The client side of the socket, used by the CLI and app |
| `litscast-cli` | The `litscast` command and its MCP server |
| `litscast-surfaces` | Shared GPU surfaces between processes |
