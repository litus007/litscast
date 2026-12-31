#!/bin/sh
# The offscreen snapshot loop against a throwaway engine with synthetic
# sources (scripts/screenshots/offscreen.toml), never your own:
#
#   scripts/snapshot.sh [litscast-rune arguments…]
#   scripts/snapshot.sh --snapshot out.png --size 1440x900 --scale 2 --state record
#
# LITSCAST_BIN holds litscast, litscastd and litscast-rune (default
# target/release). litscast-rune refuses offscreen runs on your own engine,
# because states such as `record` act for real; this script
# gives it an engine of its own in a scratch folder, recordings included,
# and removes both when it ends.
set -eu
export LITSCAST_CALIBRATION=off
here="$(cd "$(dirname "$0")" && pwd)"
bin="${LITSCAST_BIN:-$here/../target/release}"
[ -f "$here/native-app-target.sh" ] || { echo "snapshot.sh: scripts/native-app-target.sh is missing from this checkout" >&2; exit 2; }
. "$here/native-app-target.sh"
work="$(mktemp -d "${TMPDIR:-/tmp}/litscast-snapshot.XXXXXX")"
export LITSCAST_SOCKET="$work/engine.sock"
export LITSCAST_ENGINE=local LITSCAST_SETUP="$work/live.toml" LITSCAST_PLUGINS="$work/plugins"
export LITSCAST_UI_PREFS="$work/layout.json" RUNE_PREFS_DIR="$work/prefs"
# A dev app that doesn't exist, so the CLI starts the litscastd beside it.
export LITSCAST_DEV_APP="$work/none.app"
engine_pid=""
cleanup() {
    "$bin/litscast" engine stop >/dev/null 2>&1 || true
    # The engine's command line doesn't name the scratch folder, so stop it
    # by the pid it reported, in case `engine stop` didn't.
    [ -n "$engine_pid" ] && kill "$engine_pid" 2>/dev/null || true
    rm -rf "${work:?}"
}
trap cleanup EXIT INT TERM
cp "$here/screenshots/landscape.jpg" "$here/screenshots/brb.jpg" "$work/"
# Recordings (from the `record` state) stay in the scratch folder.
sed "s|^folder = \"recordings\"|folder = \"$work/recordings\"|" "$here/screenshots/offscreen.toml" >"$work/offscreen.toml"
"$bin/litscast" apply --revision 0 "$work/offscreen.toml" >/dev/null
"$bin/litscast" engine start >/dev/null
engine_pid="$("$bin/litscast" status --json | /usr/bin/python3 -c 'import json,sys; print((json.load(sys.stdin).get("daemon") or {}).get("pid") or "")')"
"$bin/litscast" scene main --cut >/dev/null
"$bin/litscast" preview intro >/dev/null
"$bin/$app_target" "$@"
