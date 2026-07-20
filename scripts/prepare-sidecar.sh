#!/usr/bin/env bash
# Prepare the backend binary as a Tauri v2 sidecar.
#
# Tauri expects external binaries under src-tauri/bin/ with a `-<target-triple>`
# suffix (e.g. lifeline-x86_64-apple-darwin). `tauri build` will not compile the
# backend for you, so run this first (or wire it into CI before `tauri build`).
#
# Usage: scripts/prepare-sidecar.sh
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
BIN_DIR="$ROOT/src-tauri/bin"
TRIPLE="$(rustc -vV | awk -F' ' '/host:/ {print $2}')"

echo "[prepare-sidecar] target triple: $TRIPLE"
mkdir -p "$BIN_DIR"

echo "[prepare-sidecar] building release backend..."
( cd "$ROOT" && cargo build --release )

SRC="$ROOT/target/release/lifeline"
DST="$BIN_DIR/lifeline-$TRIPLE"
cp "$SRC" "$DST"
chmod +x "$DST"
echo "[prepare-sidecar] sidecar ready at $DST"
