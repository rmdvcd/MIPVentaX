#!/usr/bin/env bash
# FFI-06 — Compila `libmipventax_ffi.so` para las 3 ABIs Android (`arm64-v8a`,
# `armeabi-v7a`, `x86_64`) usando `cargo-ndk` y genera el binding `cu.mipventax.core`.
set -euo pipefail

RAIZ="$(cd "$(dirname "$0")/.." && pwd)"
JNI_OUT="${1:-$RAIZ/android/app/src/main/jniLibs}"
KT_OUT="${2:-$RAIZ/android/app/src/main/java}"
PERFIL="${3:-debug}"
CONFIG="$RAIZ/crates/mipventax-ffi/uniffi-global.toml"

if ! command -v cargo-ndk >/dev/null 2>&1; then
  echo "ERROR: falta cargo-ndk. Instala con: cargo install --locked cargo-ndk" >&2
  exit 1
fi

CARGO_FLAGS=()
if [ "$PERFIL" = "release" ]; then
  CARGO_FLAGS+=(--release)
fi

mkdir -p "$JNI_OUT" "$KT_OUT"

cargo ndk \
  --platform "${ANDROID_PLATFORM:-26}" \
  -t arm64-v8a \
  -t armeabi-v7a \
  -t x86_64 \
  -o "$JNI_OUT" \
  build -p mipventax-ffi --lib --locked ${CARGO_FLAGS[@]+"${CARGO_FLAGS[@]}"}

cargo run -p mipventax-ffi --features bindgen-cli --bin uniffi-bindgen --locked -- \
  generate --library "$JNI_OUT/arm64-v8a/libmipventax_ffi.so" \
  --language kotlin \
  --config "$CONFIG" \
  --out-dir "$KT_OUT"

echo "OK FFI-06: jniLibs (3 ABIs) en $JNI_OUT y bindings Kotlin en $KT_OUT"
