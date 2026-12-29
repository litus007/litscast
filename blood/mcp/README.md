# `blood/mcp` — Standalone `litscast-mcp` (Blood v0.0.21)

An optional, standalone, `libSystem.B.dylib`-only sync-stdio MCP server for
Litscast written in Blood `v0.0.21` using only Blood `std` (zero external
packages, zero custom FFI, zero GUI frameworks, zero entitlements). `cargo
build` does not depend on Blood or anything in this directory.

## Layout

- `package.blood` — package manifest (`litscast_mcp`, entry `litscast_mcp.main`).
- `gen_openrpc.py` — stdlib-only Python generator reading `docs/openrpc.json`,
  `docs/scene-design.md`, `Cargo.toml`, `crates/litscast-cli/src/mcp/compact.rs`,
  and `crates/litscast-cli/src/mcp.rs`.
- `gen_index.blood` — generated read-only packed index (131 methods, 77 `Setup`
  fields, 539 TypeScript types, scene design guide, compact and chat tool
  schemas, `PERSON_ONLY`, streaming, `by`-strip, and `ChatOnly` tables).
- `main.blood` — CLI flags and blocking newline-delimited JSON-RPC 2.0 stdio
  loop (4 MiB line cap with drain-and-recover, UTF-8/depth/surrogate checks,
  `initialize` version negotiation, `ping`, `tools/list`, `tools/call`,
  `resources/list`, `resources/read`, graceful EOF and broken-pipe exit).
- `ipc.blood` — lazy, reconnecting JSON-RPC 2.0 client over `litscastd`'s local
  Unix socket (`LITSCAST_SOCKET` or `litscast_protocol::api::socket_path()`
  default), 32 MiB response cap, stale-socket probe before sending, and buffer
  shrinking after large replies.
- `tools.blood` — the 7 compact tools (`overview`, `apply`, `snapshot`,
  `history`, `search`, `call`, `run`) and `--tools chat` (`read_chat`).
- `history.blood` — `history` action routing and `history_undo` ownership guard
  across `steps`, `restored_from`, and the active collection.
- `search.blood` — zero-startup-allocation scan over the packed `.rodata`
  OpenRPC blobs (stemmer, stopwords, domain/field synonyms, 32-token query cap,
  scene-design guide routing).
- `format.blood` — streaming compact `status`, `history_list` `mine` tags,
  `apply` guide hints, and bounded PNG/JPEG magic-validated image extraction.
- `policy.blood` — `PERSON_ONLY` and conditional method guards, `std.SecureMap`
  duplicate-key rejection, caller `by` formatting, and canvas/image checks.
- `scrub.blood` — bounded `std.SecureMap`-deduplicated secret store (env-pinned
  `LITSCAST_STREAM_KEY` / `LITSCAST_WEBSOCKET_PASSWORD`, zeroized on exit) and
  URL/assignment/`live_` error scrubbing. Nothing is logged to disk or stderr
  during normal operation.
- `delegate.blood` — resolves `litscast` (`LITSCAST_CLI`, sibling binary, then
  `PATH`); delegates `run` to a short-lived `litscast mcp` child with a hard
  timeout and 16 MiB stdout cap (keeping QuickJS-NG out of idle memory), and
  delegates `--tools all`, non-local `--engine` / `LITSCAST_ENGINE`, and
  `install`/`uninstall` via `std.sys.run_raw_inherit`.

## Regenerate the index

```sh
python3 blood/mcp/gen_openrpc.py
python3 blood/mcp/gen_openrpc.py --check
```

## Build, lint, and test (Blood v0.0.21)

```sh
cd blood/mcp
MACOSX_DEPLOYMENT_TARGET=14.0 blood --db <store> --all-errors load .
blood --db <store> lint --dead --entry litscast_mcp.main
BLOOD_RT_SCRUB=1 BLOOD_RT_NOCACHE=1 MACOSX_DEPLOYMENT_TARGET=14.0 \
  blood --db <store> test --engine native .
MACOSX_DEPLOYMENT_TARGET=14.0 blood --db <store> build \
  --release --opt z --lto full litscast_mcp.main -o out/litscast-mcp
strip out/litscast-mcp
codesign --force --sign - out/litscast-mcp
```

## Usage & runtime notes

```sh
litscast-mcp [--tools compact|chat|all] [--engine NAME]
```

- Connects to `litscastd` only when a daemon-backed tool is called; policy checks
  run before connecting. If `litscastd` is stopped, returns a clean error
  without launching it (`shutdown_if_idle` returns `{"stopped":true}`).
- `run` delegates to `litscast mcp`, so QuickJS scripts currently enforce the
  host `litscast` binary's `call_engine_for_mcp` policy. Daemon-side enforcement
  remains required for `snapshot` `hidden_apps`/cover, `apply`
  `recording.folder` and `stream.server`, `history_restore`, and
  `hotkeys_input`.
