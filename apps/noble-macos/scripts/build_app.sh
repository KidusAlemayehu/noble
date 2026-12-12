#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
MACOS_DIR="$(cd "$SCRIPT_DIR/.." && pwd)"

TARGET="${1:-aarch64-apple-darwin}"
APP_DIR="$MACOS_DIR/dist/Noble.app"

if [[ "$(uname -s)" != "Darwin" ]]; then
  echo "error: Noble.app bundling requires macOS with Swift and Xcode Command Line Tools." >&2
  exit 1
fi

"$SCRIPT_DIR/build_rust_ffi.sh" "$TARGET"

cd "$MACOS_DIR"
export NOBLE_FFI_LIB_DIR="$MACOS_DIR/Native/lib"

if [[ "$TARGET" == "universal" ]]; then
  swift build -c release --arch arm64 --arch x86_64
  BIN_PATH="$(swift build -c release --arch arm64 --arch x86_64 --show-bin-path)/Noble"
else
  ARCH_FLAG="arm64"
  if [[ "$TARGET" == "x86_64-apple-darwin" ]]; then
    ARCH_FLAG="x86_64"
  fi
  swift build -c release --arch "$ARCH_FLAG"
  BIN_PATH="$(swift build -c release --arch "$ARCH_FLAG" --show-bin-path)/Noble"
fi

rm -rf "$APP_DIR"
mkdir -p "$APP_DIR/Contents/MacOS" "$APP_DIR/Contents/Resources"

cp "$BIN_PATH" "$APP_DIR/Contents/MacOS/Noble"
cp "$MACOS_DIR/Noble/Resources/Info.plist" "$APP_DIR/Contents/Info.plist"
chmod +x "$APP_DIR/Contents/MacOS/Noble"

if [[ -n "${CODESIGN_IDENTITY:-}" ]]; then
  codesign --force --options runtime --timestamp --sign "$CODESIGN_IDENTITY" "$APP_DIR"
else
  codesign --force --sign - "$APP_DIR"
fi

echo "Built bundle: $APP_DIR"
