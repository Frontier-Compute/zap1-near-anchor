#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$0")"

echo "building zap1-near-anchor..."
RUSTFLAGS='-C link-arg=-s' cargo build --target wasm32-unknown-unknown --release

WASM="target/wasm32-unknown-unknown/release/zap1_near_anchor.wasm"
if [ -f "$WASM" ]; then
    SIZE=$(du -h "$WASM" | cut -f1)
    echo "done: $WASM ($SIZE)"
else
    echo "build failed - no wasm output"
    exit 1
fi
