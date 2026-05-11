#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"

if [[ "$(lsb_release -rs 2>/dev/null || true)" != "24.04" ]]; then
  echo "Warning: this release script is intended to run on Ubuntu 24.04." >&2
fi

"$ROOT_DIR/scripts/build-deb.sh"
