#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
MACOS_DIR="$(cd "$SCRIPT_DIR/.." && pwd)"
ROOT_DIR="$(cd "$MACOS_DIR/../.." && pwd)"
OUT_LIB_DIR="$MACOS_DIR/Native/lib"

TARGET="${1:-aarch64-apple-darwin}"

if [[ "$(uname -s)" != "Darwin" ]]; then
  echo "error: build_rust_ffi.sh must run on macOS to link Darwin static libraries for Swift." >&2
  exit 1
fi

mkdir -p "$OUT_LIB_DIR"

if [[ "$TARGET" == "universal" ]]; then
  echo "Building noble-ffi for aarch64-apple-darwin and x86_64-apple-darwin..."
  cargo build --manifest-path "$ROOT_DIR/Cargo.toml" --release -p noble-ffi --target aarch64-apple-darwin
  cargo build --manifest-path "$ROOT_DIR/Cargo.toml" --release -p noble-ffi --target x86_64-apple-darwin
  lipo -create \
    "$ROOT_DIR/target/aarch64-apple-darwin/release/libnoble_ffi.a" \
    "$ROOT_DIR/target/x86_64-apple-darwin/release/libnoble_ffi.a" \
    -output "$OUT_LIB_DIR/libnoble_ffi.a"
else
  echo "Building noble-ffi for $TARGET..."
  cargo build --manifest-path "$ROOT_DIR/Cargo.toml" --release -p noble-ffi --target "$TARGET"
  cp "$ROOT_DIR/target/$TARGET/release/libnoble_ffi.a" "$OUT_LIB_DIR/libnoble_ffi.a"
fi

echo "Staged FFI library at $OUT_LIB_DIR/libnoble_ffi.a"
