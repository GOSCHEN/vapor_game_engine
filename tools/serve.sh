#!/usr/bin/env bash
# Serve a built example over HTTP on http://localhost:PORT/
# Usage: ./tools/serve.sh [example-name] [port]
set -euo pipefail
example="${1:-3d_basic}"
port="${2:-8080}"

repo="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
dir="$repo/examples/$example"
if [[ ! -d "$dir" ]]; then
    echo "Unknown example '$example' (looked at $dir)" >&2
    exit 1
fi
if [[ ! -d "$dir/pkg" ]]; then
    echo "warn: pkg/ missing - run ./tools/build.sh $example first" >&2
fi

echo ">> http://localhost:$port/  ($example)"
python3 -m http.server -d "$dir" "$port"
