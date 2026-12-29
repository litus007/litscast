#!/bin/sh
# Build Litscast with profile-guided optimisation (PGO) on Linux or macOS.
#
# Usage:
#   scripts/pgo-build.sh [workspace-bin ...]
#
# Default binaries: litscastd litscast-rune.  The script runs an instrumented
# build, asks you to record or stream for about a minute (the training run),
# merges the profiles and rebuilds with them.  The result lands in
# target/pgo/<bin>, the normal `cargo build` output is not touched.
#
# Requirements: a nightly toolchain (rustup component llvm-tools) and, on
# Debian/Ubuntu, the llvm package that provides llvm-profdata.  Set
# LLVM_PROFDATA if the tool is not in PATH.
set -eu

here=$(cd "$(dirname "$0")/.." && pwd)
cd "$here"

bins=${*:-"litscastd litscast-rune"}
profdata=${LLVM_PROFDATA:-llvm-profdata}
pgo_dir=$here/target/pgo
prof_dir=$pgo_dir/profiles
rm -rf "$pgo_dir"
mkdir -p "$prof_dir"

if ! command -v "$profdata" >/dev/null 2>&1; then
  echo "pgo-build.sh: $profdata not found; set LLVM_PROFDATA (for example to the llvm-profdata of your llvm-tools component)" >&2
  exit 1
fi

RUSTFLAGS="-Cprofile-generate=$prof_dir" cargo +nightly build --profile dist --bins
echo
echo "Instrumented build ready in target/dist."
echo "Now run your normal workflow (record or stream for about a minute, switch scenes, open Settings)."
echo "Press Enter when you are done with the training run."
read -r _

"$profdata" merge -o "$pgo_dir/merged.profdata" "$prof_dir"

RUSTFLAGS="-Cprofile-use=$pgo_dir/merged.profdata -Cllvm-args=-pgo-warn-missing-function" \
  cargo +nightly build --profile dist --bins

mkdir -p "$pgo_dir/bin"
for bin in $bins; do
  for candidate in "target/dist/$bin" "target/dist/$bin.exe"; do
    if [ -f "$candidate" ]; then
      cp "$candidate" "$pgo_dir/bin/"
      echo "PGO binary: $pgo_dir/bin/$(basename "$candidate")"
    fi
  done
done
