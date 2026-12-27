#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
CLI="${SOLIDCRAFT_CLI:-solidcraft-cli}"
(cd crate && cargo test --quiet && cargo build --release --target wasm32-unknown-unknown)
wasm-tools component new crate/target/wasm32-unknown-unknown/release/kle_import.wasm -o kle-import/kle-import.wasm
"$CLI" plugin check kle-import
"$CLI" plugin test kle-import --require-cases
SOLIDCRAFT_CLI="$CLI" node scripts/check-reuse.mjs kle-import
rm -f kle-import.zip
(cd kle-import && zip -rq ../kle-import.zip plugin.json kle-import.wasm icons)
echo "done: kle-import.zip"
