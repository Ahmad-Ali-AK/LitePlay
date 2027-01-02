#!/usr/bin/env bash
set -euo pipefail

APP_NAME="liteplay"
VERSION="5.1.3"
WITH_CODECS="${WITH_CODECS:-0}"
ARCH="$(dpkg --print-architecture)"
ROOT_DIR="$(cd "$(dirname "$0")/.." && pwd)"
BUILD_DIR="$ROOT_DIR/target/deb"
if [ "$WITH_CODECS" = "1" ]; then
    PKG_DIR="$BUILD_DIR/${APP_NAME}_${VERSION}_with-codecs_${ARCH}"
    OUT_DEB="$ROOT_DIR/${APP_NAME}_${VERSION}_with-codecs_${ARCH}.deb"
else
    PKG_DIR="$BUILD_DIR/${APP_NAME}_${VERSION}_${ARCH}"
    OUT_DEB="$ROOT_DIR/${APP_NAME}_${VERSION}_${ARCH}.deb"
fi

echo "Building ${APP_NAME} (release)..."
if command -v cargo >/dev/null 2>&1; then
    CARGO="cargo"
elif [ -x "$HOME/.cargo/bin/cargo" ]; then
    CARGO="$HOME/.cargo/bin/cargo"
else
    echo "Error: cargo not found. Install Rust toolchain first." >&2
    exit 1
fi

"$CARGO" build --release --manifest-path "$ROOT_DIR/Cargo.toml"

BIN_PATH="$ROOT_DIR/target/release/$APP_NAME"
if [ ! -f "$BIN_PATH" ]; then
    echo "Error: built binary not found at $BIN_PATH" >&2
    exit 1
fi

echo "Staging Debian package layout..."
rm -rf "$PKG_DIR"
if [ "$WITH_CODECS" = "1" ]; then
    mkdir -p \
        "$PKG_DIR/DEBIAN" \
        "$PKG_DIR/usr/bin" \
        "$PKG_DIR/usr/lib/liteplay" \
        "$PKG_DIR/usr/share/applications" \
        "$PKG_DIR/usr/share/icons/hicolor/scalable/apps"

    install -m 0755 "$BIN_PATH" "$PKG_DIR/usr/lib/liteplay/liteplay.bin"
    strip --strip-unneeded "$PKG_DIR/usr/lib/liteplay/liteplay.bin" 2>/dev/null || true
    bash "$ROOT_DIR/scripts/bundle_codecs.sh" "$PKG_DIR/usr/lib/liteplay"

    cat > "$PKG_DIR/usr/bin/$APP_NAME" <<'EOF'
#!/bin/sh
export LD_LIBRARY_PATH="/usr/lib/liteplay${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
exec /usr/lib/liteplay/liteplay.bin "$@"
EOF
    chmod 0755 "$PKG_DIR/usr/bin/$APP_NAME"
    EXTRA_DEPENDS=""
else
    mkdir -p \
        "$PKG_DIR/DEBIAN" \
        "$PKG_DIR/usr/bin" \
        "$PKG_DIR/usr/share/applications" \
        "$PKG_DIR/usr/share/icons/hicolor/scalable/apps"

    install -m 0755 "$BIN_PATH" "$PKG_DIR/usr/bin/$APP_NAME"
    strip --strip-unneeded "$PKG_DIR/usr/bin/$APP_NAME" 2>/dev/null || true
    EXTRA_DEPENDS=", libmpv2 (>= 0.35)"
fi

install -m 0644 "$ROOT_DIR/assets/liteplay.desktop" "$PKG_DIR/usr/share/applications/liteplay.desktop"
install -m 0644 "$ROOT_DIR/assets/liteplay.svg" "$PKG_DIR/usr/share/icons/hicolor/scalable/apps/liteplay.svg"

INSTALLED_SIZE="$(du -sk "$PKG_DIR/usr" | cut -f1)"

cat > "$PKG_DIR/DEBIAN/control" <<EOF
Package: ${APP_NAME}
Version: ${VERSION}
Section: video
Priority: optional
Architecture: ${ARCH}
Installed-Size: ${INSTALLED_SIZE}
Depends: libc6${EXTRA_DEPENDS}, libgtk-4-1 (>= 4.10), libglib2.0-0t64 | libglib2.0-0, libegl1, libglx0
Maintainer: Ahmed Ali (احمد) <https://github.com/Ahmad-Ali-AK/LitePlay>
Homepage: https://github.com/Ahmad-Ali-AK/LitePlay
Description: Lightweight VLC-like media player written in Rust
 LitePlay is a fast, minimal, bloat-free desktop media player built in Rust
 using GTK4 and libmpv. It keeps the essential playback features you expect
 from VLC—hardware-accelerated video, audio/subtitle track switching, external
 subtitles, playback speed, aspect ratio, rotation, picture adjustments,
 A-B loop, screenshots, playlists (M3U/M3U8), network streams, drag-and-drop,
 and classic hotkeys—with no telemetry, plugins, cloud feeds, or extra bloat.
 .
 Created by Ahmed Ali (احمد) — Made with Love 🇵🇰
 GitHub: https://github.com/Ahmad-Ali-AK/LitePlay
EOF

cat > "$PKG_DIR/DEBIAN/postinst" <<'EOF'
#!/bin/sh
set -e
if command -v update-desktop-database >/dev/null 2>&1; then
    update-desktop-database -q /usr/share/applications || true
fi
if command -v gtk-update-icon-cache >/dev/null 2>&1; then
    gtk-update-icon-cache -q -t -f /usr/share/icons/hicolor || true
fi
exit 0
EOF
chmod 0755 "$PKG_DIR/DEBIAN/postinst"

cat > "$PKG_DIR/DEBIAN/postrm" <<'EOF'
#!/bin/sh
set -e
if command -v update-desktop-database >/dev/null 2>&1; then
    update-desktop-database -q /usr/share/applications || true
fi
if command -v gtk-update-icon-cache >/dev/null 2>&1; then
    gtk-update-icon-cache -q -t -f /usr/share/icons/hicolor || true
fi
exit 0
EOF
chmod 0755 "$PKG_DIR/DEBIAN/postrm"

chmod 0755 "$PKG_DIR/DEBIAN"
find "$PKG_DIR/usr" -type d -exec chmod 0755 {} +
chmod 0755 "$PKG_DIR"
dpkg-deb -Zgzip --root-owner-group --build "$PKG_DIR" "$OUT_DEB"

echo "Built package: $OUT_DEB"
ls -lh "$OUT_DEB" "$BIN_PATH"
