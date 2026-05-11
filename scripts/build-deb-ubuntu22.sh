#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
IMAGE_NAME="codex-desktop-ubuntu22-builder"
shopt -s nullglob

find_host_codex_bin() {
  if [[ -n "${CODEX_APP_SERVER_BIN:-}" && -x "${CODEX_APP_SERVER_BIN:-}" ]]; then
    printf '%s\n' "$CODEX_APP_SERVER_BIN"
    return 0
  fi

  local candidates=(
    "$ROOT_DIR/packaging/vendor/codex"
    /usr/lib/codex-desktop/codex
    /usr/local/lib/codex-desktop/codex
    /usr/bin/codex
    /usr/local/bin/codex
  )

  local path
  for path in "${candidates[@]}"; do
    if [[ -x "$path" ]]; then
      printf '%s\n' "$path"
      return 0
    fi
  done
  return 1
}

if command -v docker >/dev/null 2>&1 && docker info >/dev/null 2>&1; then
  ENGINE=(docker)
elif command -v docker >/dev/null 2>&1 && command -v sudo >/dev/null 2>&1 && sudo docker info >/dev/null 2>&1; then
  ENGINE=(sudo docker)
elif command -v podman >/dev/null 2>&1; then
  ENGINE=(podman)
else
  echo "docker or podman is required for the Ubuntu 22.04 compatibility build" >&2
  exit 1
fi

"${ENGINE[@]}" build -f "$ROOT_DIR/packaging/Dockerfile.ubuntu22" -t "$IMAGE_NAME" "$ROOT_DIR"

CODEX_MOUNT_ARGS=()
if HOST_CODEX_BIN="$(find_host_codex_bin)"; then
  CODEX_MOUNT_ARGS=(
    -v "$HOST_CODEX_BIN:/tmp/codex-app-server:ro"
    -e CODEX_APP_SERVER_BIN=/tmp/codex-app-server
  )
  echo "Using codex app-server binary: $HOST_CODEX_BIN"
else
  echo "No host codex app-server binary specified; container build will fetch the official @openai/codex artifact." >&2
fi

"${ENGINE[@]}" run --rm \
  -v "$ROOT_DIR:/work" \
  "${CODEX_MOUNT_ARGS[@]}" \
  -e CARGO_TARGET_DIR=/work/target-ubuntu22-docker \
  -w /work \
  "$IMAGE_NAME" \
  ./scripts/build-deb.sh
