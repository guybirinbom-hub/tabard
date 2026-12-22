#!/bin/sh
# Builds the browser version: static files in web/dist, to be served or published as they are.
#   tools/web.sh [--text]
# --text packs the program as text, for hosts that do not take .wasm files.
# Needs the wasm32-unknown-unknown target, wasm-bindgen (same version as in Cargo.lock), wasm-opt
# from binaryen, and pyftsubset with brotli for the loading screen. WASM_BINDGEN and WASM_OPT may
# say where the first two are.
set -eu
cd "$(dirname "$0")/.."
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$PWD/target}"
dist=web/dist
build=$CARGO_TARGET_DIR/web-build

# SIMD halves the time it takes to draw. The larger stack is for deeply nested designs.
RUSTFLAGS="-C target-feature=+simd128 -C link-arg=-zstack-size=8388608" \
  cargo build -p tabard-app --profile web --target wasm32-unknown-unknown

rm -rf "$dist" "$build"
mkdir -p "$dist" "$build"
"${WASM_BINDGEN:-wasm-bindgen}" --target web --no-typescript --out-dir "$build" --out-name studio \
  "$CARGO_TARGET_DIR/wasm32-unknown-unknown/web/tabard.wasm"
"${WASM_OPT:-wasm-opt}" -O3 --strip-debug --strip-producers --enable-simd --enable-bulk-memory --enable-nontrapping-float-to-int \
  --enable-sign-ext --enable-mutable-globals --enable-reference-types --enable-multivalue \
  -o "$dist/studio.wasm" "$build/studio_bg.wasm"
cp "$build/studio.js" web/tabard.js web/worker.js "$dist"

program=studio.wasm
if [ "${1:-}" = --text ]; then
  program=studio.wasm.txt
  base64 -w0 "$dist/studio.wasm" >"$dist/$program"
  rm "$dist/studio.wasm"
fi
tools/web_page.py "$dist" "$program"

for f in "$dist"/*; do
  printf '%9d bytes  %8d gzipped  %s\n' "$(wc -c <"$f")" "$(gzip -9c "$f" | wc -c)" "${f#"$dist"/}"
done
