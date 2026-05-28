#!/usr/bin/env bash
# Build a vapor_game_engine example to WebAssembly.
# Usage: ./tools/build.sh [example-name] [--release]
set -euo pipefail
example="${1:-3d_basic}"
flag="--dev"
if [[ "${2:-}" == "--release" ]]; then flag="--release"; fi

repo="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
dir="$repo/examples/$example"
if [[ ! -d "$dir" ]]; then
    echo "Unknown example '$example' (looked at $dir)" >&2
    exit 1
fi

echo ">> wasm-pack build --target web --out-dir pkg $flag  ($example)"
( cd "$dir" && wasm-pack build --target web --out-dir pkg "$flag" )
echo "Built $example -> $dir/pkg"
echo "Run './tools/serve.sh $example' to open it in the browser."
