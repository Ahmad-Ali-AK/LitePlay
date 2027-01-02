#!/usr/bin/env bash
set -euo pipefail

VERSION="5.1.3"
WITH_CODECS="${WITH_CODECS:-0}"
ROOT_DIR="$(cd "$(dirname "$0")/.." && pwd)"

if ! command -v snapcraft >/dev/null 2>&1; then
    echo "Error: snapcraft not found. Install with: sudo snap install snapcraft --classic" >&2
    exit 1
fi

if [ "$WITH_CODECS" = "1" ]; then
    echo "Building Snap package (with codecs): liteplay-codecs_${VERSION}_amd64.snap..."
    ln -sf snap-with-codecs/snapcraft.yaml "$ROOT_DIR/snap/snapcraft.yaml.codecs"
    cp "$ROOT_DIR/snap/snapcraft.yaml" "$ROOT_DIR/.snapcraft-lite.bak"
    cp "$ROOT_DIR/snap-with-codecs/snapcraft.yaml" "$ROOT_DIR/snap/snapcraft.yaml"
    trap 'mv "$ROOT_DIR/.snapcraft-lite.bak" "$ROOT_DIR/snap/snapcraft.yaml"; rm -f "$ROOT_DIR/snap/snapcraft.yaml.codecs"' EXIT
    (cd "$ROOT_DIR" && snapcraft pack --destructive-mode)
else
    echo "Building Snap package (lite): liteplay_${VERSION}_amd64.snap..."
    (cd "$ROOT_DIR" && snapcraft pack --destructive-mode)
fi

ls -lh "$ROOT_DIR"/*.snap
