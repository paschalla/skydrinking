#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "${SCRIPT_DIR}/.." && pwd)"
cd "$REPO_ROOT"

echo "[test] Running cargo test..."
cargo test

echo "[wasm] Building skydrinking_core (wasm32-unknown-unknown --release)..."
cargo build --target wasm32-unknown-unknown --release

echo "[dist] Packaging web shell + WASM into dist/..."
cp target/wasm32-unknown-unknown/release/skydrinking_core.wasm dist/skydrinking_core.wasm
cp web/index.html dist/index.html
cp web/app.js dist/app.js
cp web/_headers dist/_headers

ls -lh dist/
