#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT/kfig-rs/kfig-wasm"

if ! command -v wasm-pack >/dev/null 2>&1; then
  echo "wasm-pack not found; install with: cargo install wasm-pack"
  exit 1
fi

wasm-pack build --target web --release --out-dir "$ROOT/playground/wasm"

python3 "$ROOT/tools/update-playground-manifest.py"
echo "WASM build output: $ROOT/playground/wasm"