#!/usr/bin/env bash
set -euo pipefail

DEST_LIB_DIR="$1"
mkdir -p "$DEST_LIB_DIR"

MPV_SO="$(ldconfig -p | awk '/libmpv\.so\.2 /{print $NF; exit}')"
if [ -z "$MPV_SO" ] || [ ! -f "$MPV_SO" ]; then
    MPV_SO="/usr/lib/x86_64-linux-gnu/libmpv.so.2"
fi

if [ ! -f "$MPV_SO" ]; then
    echo "Error: libmpv.so.2 not found" >&2
    exit 1
fi

cp -L "$MPV_SO" "$DEST_LIB_DIR/libmpv.so.2"

# Copy all codec/multimedia dependencies of libmpv, excluding core OS/graphics/audio-daemon libs
ldd "$MPV_SO" | awk '/=> \// {print $3}' | while read -r lib; do
    base="$(basename "$lib")"
    case "$base" in
        libc.so*|libm.so*|libdl.so*|libpthread.so*|librt.so*|libresolv.so*|libnsl.so*|ld-linux*|\
        libgcc_s.so*|libstdc++.so*|\
        libGL*|libEGL*|libGLES*|libglapi*|libdrm*|libgbm*|libvulkan*|\
        libX11*|libXext*|libXau*|libXdmcp*|libXfixes*|libXrandr*|libXrender*|libXinerama*|libXi*|libXcursor*|libxcb*|libxshmfence*|\
        libwayland*|libxkbcommon*|\
        libglib-2.0*|libgobject-2.0*|libgio-2.0*|libgmodule-2.0*|libpcre2*|\
        libdbus*|libsystemd*|libudev*|libcap*|libselinux*|liblzma*|libz.so*|libzstd*|\
        libpulse*|libpipewire*|libasound*|libjack*|libsndio*|\
        libfontconfig*|libfreetype*|libharfbuzz*|libfribidi*|libexpat*|libpng16*|libbz2*|\
        libffi*|libmount*|libblkid*|libuuid*)
            continue
            ;;
        *)
            if [ -f "$lib" ] && [ ! -e "$DEST_LIB_DIR/$base" ]; then
                cp -L "$lib" "$DEST_LIB_DIR/$base"
            fi
            ;;
    esac
done

echo "Bundled $(ls -1 "$DEST_LIB_DIR" | wc -l) codec/mpv libraries into $DEST_LIB_DIR"
