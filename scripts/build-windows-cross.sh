#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
TARGET="${CODEX_DESKTOP_WINDOWS_TARGET:-x86_64-pc-windows-gnu}"
DIST_DIR="$ROOT_DIR/dist"
STAGE="$ROOT_DIR/build/windows/CodexDesktop"
CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$ROOT_DIR/target}"
EXE="$CARGO_TARGET_DIR/$TARGET/release/codex-desktop.exe"
CODEX_VERSION="${CODEX_WINDOWS_CODEX_VERSION:-0.125.0-win32-x64}"
CODEX_TGZ_DIR="$ROOT_DIR/build/codex-win32-x64"
CODEX_TGZ="$CODEX_TGZ_DIR/codex-win32-x64.tgz"
CODEX_EXE="$CODEX_TGZ_DIR/package/vendor/x86_64-pc-windows-msvc/codex/codex.exe"
CODEX_VENDOR_ROOT="$CODEX_TGZ_DIR/package/vendor/x86_64-pc-windows-msvc"
WINDOWS_ICON="$ROOT_DIR/packaging/windows/codex-desktop.ico"

copy_if_exists() {
  local source="$1"
  local destination="$2"
  if [[ -e "$source" ]]; then
    cp -r "$source" "$destination"
  fi
}

find_codex_exe() {
  if [[ -n "${CODEX_APP_SERVER_BIN:-}" && -f "${CODEX_APP_SERVER_BIN:-}" ]]; then
    printf '%s\n' "$CODEX_APP_SERVER_BIN"
    return 0
  fi

  local candidates=(
    "$ROOT_DIR/packaging/vendor/codex.exe"
  )
  local path
  shopt -s nullglob
  for path in "${candidates[@]}"; do
    if [[ -f "$path" ]]; then
      printf '%s\n' "$path"
      return 0
    fi
  done

  if download_codex_exe; then
    printf '%s\n' "$CODEX_EXE"
    return 0
  fi
  return 1
}

download_codex_exe() {
  if ! command -v curl >/dev/null 2>&1 || ! command -v tar >/dev/null 2>&1; then
    return 1
  fi
  if [[ ! -f "$CODEX_EXE" ]]; then
    rm -rf "$CODEX_TGZ_DIR"
    mkdir -p "$CODEX_TGZ_DIR"
    curl -L "https://registry.npmjs.org/@openai/codex/-/codex-${CODEX_VERSION}.tgz" \
      -o "$CODEX_TGZ"
    tar -xzf "$CODEX_TGZ" -C "$CODEX_TGZ_DIR"
  fi
  [[ -f "$CODEX_EXE" ]]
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

if ! command -v x86_64-w64-mingw32-gcc >/dev/null 2>&1; then
  echo "x86_64-w64-mingw32-gcc is required for Linux-to-Windows builds." >&2
  exit 1
fi

if [[ "${CODEX_DESKTOP_SKIP_RUSTUP_TARGET_ADD:-0}" != "1" ]]; then
  rustup target add "$TARGET"
fi
export CARGO_TARGET_DIR
cargo build --manifest-path "$ROOT_DIR/Cargo.toml" --release --target "$TARGET"

rm -rf "$STAGE"
mkdir -p "$STAGE/bin" "$STAGE/fonts" "$STAGE/vendor/x86_64-pc-windows-msvc" "$STAGE/default-skills" "$DIST_DIR"
cp "$EXE" "$STAGE/codex-desktop.exe"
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
if [[ -d "$ROOT_DIR/packaging/default-skills" ]]; then
  cp -a "$ROOT_DIR/packaging/default-skills/." "$STAGE/default-skills/"
fi

for dll in libgcc_s_seh-1.dll libstdc++-6.dll libwinpthread-1.dll; do
  dll_path="$(find /usr -name "$dll" -type f -print -quit 2>/dev/null)"
  if [[ -n "$dll_path" ]]; then
    cp "$dll_path" "$STAGE/"
  fi
done

if CODEX_EXE="$(find_codex_exe)"; then
  cp "$CODEX_EXE" "$STAGE/codex.exe"
  copy_if_exists "$CODEX_VENDOR_ROOT/codex/codex-command-runner.exe" "$STAGE/bin/"
  copy_if_exists "$CODEX_VENDOR_ROOT/codex/codex-windows-sandbox-setup.exe" "$STAGE/bin/"
  copy_if_exists "$CODEX_VENDOR_ROOT/path/rg.exe" "$STAGE/bin/"
  copy_if_exists "$CODEX_VENDOR_ROOT/codex" "$STAGE/vendor/x86_64-pc-windows-msvc/"
  copy_if_exists "$CODEX_VENDOR_ROOT/path" "$STAGE/vendor/x86_64-pc-windows-msvc/"
  echo "Bundled codex app-server binary: $CODEX_EXE"
else
  echo "Warning: no codex.exe found; Windows zip will require codex.exe next to codex-desktop.exe or in PATH." >&2
fi

ZIP_PATH="$DIST_DIR/codex-desktop_0.1.0_windows-x64.zip"
rm -f "$ZIP_PATH"
(cd "$STAGE/.." && zip -qr "$ZIP_PATH" CodexDesktop)
echo "$ZIP_PATH"

if command -v makensis >/dev/null 2>&1; then
  SETUP_PATH="$DIST_DIR/codex-desktop_0.1.0_windows-x64_setup.exe"
  makensis \
    "-DROOT=$ROOT_DIR" \
    "-DOUT=$SETUP_PATH" \
    "$ROOT_DIR/packaging/windows/codex-desktop.nsi"
  echo "$SETUP_PATH"
else
  echo "Warning: makensis unavailable; generated zip only." >&2
fi
