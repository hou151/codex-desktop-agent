#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
IMAGE_NAME="${CODEX_DESKTOP_WINDOWS_IMAGE:-codex-desktop-windows-builder}"

if command -v docker >/dev/null 2>&1 && docker info >/dev/null 2>&1; then
  ENGINE=(docker)
elif command -v docker >/dev/null 2>&1 && command -v sudo >/dev/null 2>&1 && sudo docker info >/dev/null 2>&1; then
  ENGINE=(sudo docker)
elif command -v podman >/dev/null 2>&1; then
  ENGINE=(podman)
else
  echo "docker or podman is required for the Windows compatibility build" >&2
  exit 1
fi

"${ENGINE[@]}" build -f "$ROOT_DIR/packaging/Dockerfile.windows" -t "$IMAGE_NAME" "$ROOT_DIR"

"${ENGINE[@]}" run --rm \
  -v "$ROOT_DIR:/work" \
  -e CARGO_TARGET_DIR=/work/target-windows-docker \
  -w /work \
  "$IMAGE_NAME" \
  ./scripts/build-windows-cross.sh
