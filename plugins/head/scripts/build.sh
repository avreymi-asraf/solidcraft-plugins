#!/bin/sh
# Builds the Head plugin: plugin.json from the fields (head-tool manifest), the WebAssembly
# component, and dist/head/ (the folder SolidCraft installs) and dist/head.zip.
# Needs: rustup target wasm32-unknown-unknown, wasm-tools. Run from plugins/head.
set -e
cd "$(dirname "$0")/.."
cargo build --release --bin head-tool -j3
target/release/head-tool manifest > plugin.json
id=$(sed -n 's/^  "id": *"\([^"]*\)".*/\1/p' plugin.json)
cargo build --release --lib --target wasm32-unknown-unknown -j3
rm -rf "dist/$id" "dist/$id.zip"
mkdir -p "dist/$id"
wasm-tools component new target/wasm32-unknown-unknown/release/plugin.wasm -o "dist/$id/plugin.wasm"
cp plugin.json "dist/$id/"
cp -R icons "dist/$id/"
for d in pictures swatches tests; do
  if [ -d "$d" ]; then cp -R "$d" "dist/$id/"; fi
done
(cd "dist/$id" && zip -qr "../$id.zip" . -x 'tests/*')
echo "dist/$id.zip"
