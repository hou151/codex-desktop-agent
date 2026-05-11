#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
PKG_NAME="codex-desktop"
VERSION="0.1.0"
ARCH="$(dpkg --print-architecture)"
BUILD_DIR="$ROOT_DIR/build/deb-root"
DIST_DIR="$ROOT_DIR/dist"
PKG_DIR="$BUILD_DIR"
CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$ROOT_DIR/target}"
CODEX_APP_SERVER_VERSION="${CODEX_APP_SERVER_VERSION:-0.125.0-linux-x64}"
CODEX_APP_SERVER_PLATFORM_DIR="${CODEX_APP_SERVER_PLATFORM_DIR:-x86_64-unknown-linux-musl}"
shopt -s nullglob

select_rust_target() {
  if [[ -n "${CODEX_DESKTOP_TARGET:-}" ]]; then
    printf '%s\n' "$CODEX_DESKTOP_TARGET"
    return 0
  fi

  printf '%s\n' ""
}

find_codex_bin() {
  if [[ -n "${CODEX_APP_SERVER_BIN:-}" && -x "${CODEX_APP_SERVER_BIN:-}" ]]; then
    printf '%s\n' "$CODEX_APP_SERVER_BIN"
    return 0
  fi

  local preferred=(
    "$ROOT_DIR/packaging/vendor/codex"
  )

  local path
  for path in "${preferred[@]}"; do
    if [[ -x "$path" ]]; then
      printf '%s\n' "$path"
      return 0
    fi
  done

  if path="$(download_codex_npm_bin)"; then
    printf '%s\n' "$path"
    return 0
  fi

  local fallbacks=(
    /usr/lib/codex-desktop/codex
    /usr/local/lib/codex-desktop/codex
    /usr/bin/codex
    /usr/local/bin/codex
  )

  for path in "${fallbacks[@]}"; do
    if [[ -x "$path" ]]; then
      printf '%s\n' "$path"
      return 0
    fi
  done
  return 1
}

download_codex_npm_bin() {
  if ! command -v curl >/dev/null 2>&1 || ! command -v tar >/dev/null 2>&1; then
    return 1
  fi

  local cache_dir="$ROOT_DIR/build/codex-linux-x64"
  local tgz="$cache_dir/codex-${CODEX_APP_SERVER_VERSION}.tgz"
  local bin="$cache_dir/package/vendor/${CODEX_APP_SERVER_PLATFORM_DIR}/codex/codex"
  local url="https://registry.npmjs.org/@openai/codex/-/codex-${CODEX_APP_SERVER_VERSION}.tgz"

  if [[ ! -x "$bin" ]]; then
    rm -rf "$cache_dir"
    mkdir -p "$cache_dir"
    echo "Downloading official Codex app-server package: @openai/codex@$CODEX_APP_SERVER_VERSION" >&2
    curl -fsSL "$url" -o "$tgz"
    tar -xzf "$tgz" -C "$cache_dir"
    chmod 0755 "$bin"
  fi

  [[ -x "$bin" ]] || return 1
  printf '%s\n' "$bin"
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

RUST_TARGET="$(select_rust_target)"
TARGET_ARGS=()
if [[ -n "$RUST_TARGET" ]]; then
  TARGET_ARGS=(--target "$RUST_TARGET")
  BIN_PATH="$CARGO_TARGET_DIR/$RUST_TARGET/release/codex-desktop"
  WECOM_BIN_PATH="$CARGO_TARGET_DIR/$RUST_TARGET/release/wecom-bridge"
  echo "Building Rust target: $RUST_TARGET"
else
  BIN_PATH="$CARGO_TARGET_DIR/release/codex-desktop"
  WECOM_BIN_PATH="$CARGO_TARGET_DIR/release/wecom-bridge"
  echo "Building Rust target: host GNU"
fi

export CARGO_TARGET_DIR
cargo build --manifest-path "$ROOT_DIR/Cargo.toml" --release --bins "${TARGET_ARGS[@]}"

BASE_DEPS="ca-certificates, git, libasound2 | libasound2t64, libegl1, libfontconfig1, libfreetype6, libgcc-s1, libgl1, libnotify-bin, libwayland-client0, libx11-6, libxcb1, libxkbcommon0, zenity"
MAX_GLIBC="$(
  objdump -T "$BIN_PATH" 2>/dev/null \
    | sed -n -E 's/.*GLIBC_([0-9.]+).*/\1/p' \
    | sort -Vu \
    | tail -1
)"
if [[ -n "$MAX_GLIBC" ]]; then
  DEPENDS="libc6 (>= $MAX_GLIBC), $BASE_DEPS"
else
  DEPENDS="$BASE_DEPS"
fi

rm -rf "$BUILD_DIR"
mkdir -p "$PKG_DIR/DEBIAN"
mkdir -p "$PKG_DIR/usr/bin"
mkdir -p "$PKG_DIR/usr/lib/codex-desktop"
mkdir -p "$PKG_DIR/usr/lib/systemd/user"
mkdir -p "$PKG_DIR/usr/share/codex-desktop/fonts"
mkdir -p "$PKG_DIR/usr/share/codex-desktop/default-skills"
mkdir -p "$PKG_DIR/usr/share/applications"
mkdir -p "$PKG_DIR/usr/share/metainfo"
mkdir -p "$PKG_DIR/usr/share/doc/codex-desktop"
mkdir -p "$PKG_DIR/usr/share/icons/hicolor/scalable/apps"
mkdir -p "$DIST_DIR"

cp "$BIN_PATH" "$PKG_DIR/usr/bin/codex-desktop"
cp "$WECOM_BIN_PATH" "$PKG_DIR/usr/bin/codex-desktop-wecom"
if CODEX_BIN="$(find_codex_bin)"; then
  cp "$CODEX_BIN" "$PKG_DIR/usr/lib/codex-desktop/codex"
  chmod 0755 "$PKG_DIR/usr/lib/codex-desktop/codex"
  echo "Bundled codex app-server binary: $CODEX_BIN"
else
  echo "Warning: no codex app-server binary found; installed app will require codex in PATH." >&2
fi
cp "$ROOT_DIR/packaging/codex-desktop.desktop" "$PKG_DIR/usr/share/applications/codex-desktop.desktop"
cp "$ROOT_DIR/packaging/codex-desktop-wecom.service" "$PKG_DIR/usr/lib/systemd/user/codex-desktop-wecom.service"
cp "$ROOT_DIR/packaging/codex-desktop.metainfo.xml" "$PKG_DIR/usr/share/metainfo/codex-desktop.metainfo.xml"
cp "$ROOT_DIR/packaging/icons/codex-desktop.svg" "$PKG_DIR/usr/share/icons/hicolor/scalable/apps/codex-desktop.svg"
if CJK_FONT="$(find_cjk_font)"; then
  cp "$CJK_FONT" "$PKG_DIR/usr/share/codex-desktop/fonts/NotoSansCJK-Regular.ttc"
  echo "Bundled CJK font: $CJK_FONT"
else
  echo "Warning: no CJK font found; Chinese text will rely on system fonts." >&2
fi
if [[ -d "$ROOT_DIR/packaging/default-skills" ]]; then
  cp -a "$ROOT_DIR/packaging/default-skills/." "$PKG_DIR/usr/share/codex-desktop/default-skills/"
fi
gzip -9c "$ROOT_DIR/packaging/changelog" > "$PKG_DIR/usr/share/doc/codex-desktop/changelog.gz"
cp "$ROOT_DIR/packaging/copyright" "$PKG_DIR/usr/share/doc/codex-desktop/copyright"

chmod 0755 "$PKG_DIR/usr/bin/codex-desktop"
chmod 0755 "$PKG_DIR/usr/bin/codex-desktop-wecom"
chmod 0644 "$PKG_DIR/usr/lib/systemd/user/codex-desktop-wecom.service"
chmod 0644 "$PKG_DIR/usr/share/applications/codex-desktop.desktop"
chmod 0644 "$PKG_DIR/usr/share/metainfo/codex-desktop.metainfo.xml"
chmod 0644 "$PKG_DIR/usr/share/icons/hicolor/scalable/apps/codex-desktop.svg"
chmod 0644 "$PKG_DIR/usr/share/codex-desktop/fonts/"* 2>/dev/null || true
find "$PKG_DIR/usr/share/codex-desktop/default-skills" -type d -exec chmod 0755 {} + 2>/dev/null || true
find "$PKG_DIR/usr/share/codex-desktop/default-skills" -type f -exec chmod 0644 {} + 2>/dev/null || true
chmod 0644 "$PKG_DIR/usr/share/doc/codex-desktop/changelog.gz"
chmod 0644 "$PKG_DIR/usr/share/doc/codex-desktop/copyright"

cat > "$PKG_DIR/DEBIAN/control" <<CONTROL
Package: $PKG_NAME
Version: $VERSION
Section: utils
Priority: optional
Architecture: $ARCH
Maintainer: Local Builder <local@example.invalid>
Depends: $DEPENDS, hicolor-icon-theme, xdg-utils
Description: Standalone Codex desktop agent
 A Rust desktop app for Ubuntu that starts codex app-server,
 accepts OpenAI API key login, shows Codex threads, streams agent messages,
 and handles command and file-change approvals.
CONTROL

cat > "$PKG_DIR/DEBIAN/postinst" <<'POSTINST'
#!/usr/bin/env bash
set -e
if command -v update-desktop-database >/dev/null 2>&1; then
  update-desktop-database -q /usr/share/applications || true
fi
exit 0
POSTINST

cat > "$PKG_DIR/DEBIAN/postrm" <<'POSTRM'
#!/usr/bin/env bash
set -e
if command -v update-desktop-database >/dev/null 2>&1; then
  update-desktop-database -q /usr/share/applications || true
fi
exit 0
POSTRM

chmod 0755 "$PKG_DIR/DEBIAN/postinst" "$PKG_DIR/DEBIAN/postrm"

dpkg-deb --build --root-owner-group "$PKG_DIR" "$DIST_DIR/${PKG_NAME}_${VERSION}_${ARCH}.deb"
echo "$DIST_DIR/${PKG_NAME}_${VERSION}_${ARCH}.deb"
