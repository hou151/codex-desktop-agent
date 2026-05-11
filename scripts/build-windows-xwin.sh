#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
TARGET="${CODEX_DESKTOP_WINDOWS_TARGET:-x86_64-pc-windows-msvc}"
DIST_DIR="$ROOT_DIR/dist"
STAGE="$ROOT_DIR/build/windows/CodexDesktop"
CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$ROOT_DIR/target}"
CODEX_VERSION="${CODEX_WINDOWS_CODEX_VERSION:-0.125.0-win32-x64}"
CODEX_TGZ_DIR="$ROOT_DIR/build/codex-win32-x64"
CODEX_TGZ="$CODEX_TGZ_DIR/codex-win32-x64.tgz"
CODEX_EXE="$CODEX_TGZ_DIR/package/vendor/x86_64-pc-windows-msvc/codex/codex.exe"
NSIS_ROOT="$ROOT_DIR/build/tools/nsis"
WINDOWS_ICON="$ROOT_DIR/packaging/windows/codex-desktop.ico"

find_makensis() {
  if command -v makensis >/dev/null 2>&1; then
    command -v makensis
    return 0
  fi
  if [[ -x "$NSIS_ROOT/usr/bin/makensis" ]]; then
    printf '%s\n' "$NSIS_ROOT/usr/bin/makensis"
    return 0
  fi
  return 1
}

ensure_local_nsis() {
  if find_makensis >/dev/null 2>&1; then
    return 0
  fi
  if ! command -v apt-get >/dev/null 2>&1 || ! command -v dpkg-deb >/dev/null 2>&1; then
    return 1
  fi
  local deb_dir="$ROOT_DIR/build/tools/nsis-debs"
  rm -rf "$deb_dir" "$NSIS_ROOT"
  mkdir -p "$deb_dir" "$NSIS_ROOT"
  (cd "$deb_dir" && apt-get download nsis nsis-common)
  local deb
  for deb in "$deb_dir"/*.deb; do
    dpkg-deb -x "$deb" "$NSIS_ROOT"
  done
}

find_cjk_font() {
  local path
  for path in \
    "$ROOT_DIR/packaging/fonts/NotoSansCJK-Regular.ttc" \
    /usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc \
    /usr/share/fonts/opentype/noto/NotoSansCJK-Medium.ttc \
    /usr/share/fonts/truetype/droid/DroidSansFallbackFull.ttf; do
    if [[ -f "$path" ]]; then
      printf '%s\n' "$path"
      return 0
    fi
  done
  return 1
}

if ! command -v cargo-xwin >/dev/null 2>&1; then
  cargo install cargo-xwin --locked
fi

rustup target add "$TARGET"
export CARGO_TARGET_DIR
cargo xwin build --manifest-path "$ROOT_DIR/Cargo.toml" --release --target "$TARGET"

rm -rf "$CODEX_TGZ_DIR"
mkdir -p "$CODEX_TGZ_DIR"
curl -L "https://registry.npmjs.org/@openai/codex/-/codex-${CODEX_VERSION}.tgz" \
  -o "$CODEX_TGZ"
tar -xzf "$CODEX_TGZ" -C "$CODEX_TGZ_DIR"

rm -rf "$STAGE"
mkdir -p "$STAGE/bin" "$STAGE/fonts" "$STAGE/vendor/x86_64-pc-windows-msvc" "$DIST_DIR"
cp "$CARGO_TARGET_DIR/$TARGET/release/codex-desktop.exe" "$STAGE/codex-desktop.exe"
cp "$ROOT_DIR/README.md" "$STAGE/README.md"
cp "$ROOT_DIR/packaging/copyright" "$STAGE/LICENSE.txt"
if [[ -f "$WINDOWS_ICON" ]]; then
  cp "$WINDOWS_ICON" "$STAGE/codex-desktop.ico"
fi
if CJK_FONT="$(find_cjk_font)"; then
  cp "$CJK_FONT" "$STAGE/fonts/NotoSansCJK-Regular.ttc"
  echo "Bundled CJK font: $CJK_FONT"
else
  echo "Warning: no CJK font found; Windows Chinese text will rely on system fonts." >&2
fi
cp "$CODEX_EXE" "$STAGE/codex.exe"
cp "$CODEX_TGZ_DIR/package/vendor/x86_64-pc-windows-msvc/codex/codex-command-runner.exe" "$STAGE/bin/"
cp "$CODEX_TGZ_DIR/package/vendor/x86_64-pc-windows-msvc/codex/codex-windows-sandbox-setup.exe" "$STAGE/bin/"
cp "$CODEX_TGZ_DIR/package/vendor/x86_64-pc-windows-msvc/path/rg.exe" "$STAGE/bin/"
cp -r "$CODEX_TGZ_DIR/package/vendor/x86_64-pc-windows-msvc/codex" "$STAGE/vendor/x86_64-pc-windows-msvc/"
cp -r "$CODEX_TGZ_DIR/package/vendor/x86_64-pc-windows-msvc/path" "$STAGE/vendor/x86_64-pc-windows-msvc/"

ZIP_PATH="$DIST_DIR/codex-desktop_0.1.0_windows-x64.zip"
rm -f "$ZIP_PATH"
(cd "$STAGE/.." && zip -qr "$ZIP_PATH" CodexDesktop)
echo "$ZIP_PATH"

if ensure_local_nsis; then
  MAKENSIS="$(find_makensis)"
  NSIS_SHARE="$NSIS_ROOT/usr/share/nsis"
  if [[ ! -d "$NSIS_SHARE" ]]; then
    NSIS_SHARE="/usr/share/nsis"
  fi
  SETUP_PATH="$DIST_DIR/codex-desktop_0.1.0_windows-x64_setup.exe"
  NSISDIR="$NSIS_SHARE" "$MAKENSIS" \
    "-DROOT=$ROOT_DIR" \
    "-DOUT=$SETUP_PATH" \
    "$ROOT_DIR/packaging/windows/codex-desktop.nsi"
  echo "$SETUP_PATH"
else
  echo "Warning: makensis unavailable; generated zip only." >&2
fi
