#!/usr/bin/env bash
set -euo pipefail

VERSION="5.1.3"
WITH_CODECS="${WITH_CODECS:-0}"
ROOT_DIR="$(cd "$(dirname "$0")/.." && pwd)"
BUILD_DIR="$ROOT_DIR/target/flatpak-build"
REPO_DIR="$ROOT_DIR/target/flatpak-repo"

if ! command -v flatpak-builder >/dev/null 2>&1; then
    echo "Error: flatpak-builder not found. Install with: sudo apt install flatpak flatpak-builder" >&2
    exit 1
fi

if [ "$WITH_CODECS" = "1" ]; then
    APP_ID="io.github.ahmad_ali_ak.LitePlay.Codecs"
    MANIFEST="$ROOT_DIR/flatpak/io.github.ahmad_ali_ak.LitePlay.with-codecs.yml"
    OUT_FILE="$ROOT_DIR/LitePlay-${VERSION}-with-codecs-x86_64.flatpak"
else
    APP_ID="io.github.ahmad_ali_ak.LitePlay"
    MANIFEST="$ROOT_DIR/flatpak/io.github.ahmad_ali_ak.LitePlay.yml"
    OUT_FILE="$ROOT_DIR/LitePlay-${VERSION}-x86_64.flatpak"
fi

mkdir -p "$BUILD_DIR" "$REPO_DIR"
flatpak-builder --force-clean --repo="$REPO_DIR" "$BUILD_DIR" "$MANIFEST"
flatpak build-bundle "$REPO_DIR" "$OUT_FILE" "$APP_ID"

echo "Built Flatpak bundle: $OUT_FILE"
ls -lh "$OUT_FILE"
