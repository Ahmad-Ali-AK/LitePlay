#!/usr/bin/env bash
set -euo pipefail

VERSION="4.9.8"
WIN_DIR="$(cd "$(dirname "$0")" && pwd)"
REPO_DIR="$(cd "$WIN_DIR/.." && pwd)"
MINGW_ROOT="$HOME/.local/mingw-sysroot/root"
MINGW_LIB="$MINGW_ROOT/usr/x86_64-w64-mingw32/lib"
GCC_LIB="$(find "$MINGW_ROOT/usr/lib/gcc/x86_64-w64-mingw32" -maxdepth 2 -name "libgcc.a" -printf "%h\n" 2>/dev/null | head -n 1 || true)"
RUST_LLD="$HOME/.rustup/toolchains/stable-x86_64-unknown-linux-gnu/lib/rustlib/x86_64-unknown-linux-gnu/bin/rust-lld"
CARGO="$HOME/.cargo/bin/cargo"

if [ ! -d "$MINGW_LIB" ] || [ -z "$GCC_LIB" ]; then
    echo "Error: MinGW sysroot libraries not found in $MINGW_ROOT" >&2
    exit 1
fi

WRAP="$WIN_DIR/.rust-lld-win.sh"
cat > "$WRAP" <<EOF
#!/usr/bin/env bash
exec "$RUST_LLD" "\$@"
EOF
chmod +x "$WRAP"

COMMON_RUSTFLAGS="-C linker-flavor=ld.lld -C link-arg=-L$MINGW_LIB -C link-arg=-L$GCC_LIB -C link-arg=$MINGW_LIB/crt2.o -C link-arg=$GCC_LIB/crtbegin.o"

echo "Cross-compiling LitePlay-${VERSION}-x64.exe (non-bundled)..."
RUSTFLAGS="$COMMON_RUSTFLAGS" \
CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER="$WRAP" \
"$CARGO" build --release --manifest-path "$WIN_DIR/Cargo.toml" --target x86_64-pc-windows-gnu

EXE="$WIN_DIR/target/x86_64-pc-windows-gnu/release/liteplay.exe"
if [ ! -f "$EXE" ]; then
    echo "Error: liteplay.exe was not produced" >&2
    exit 1
fi

cp "$EXE" "$REPO_DIR/LitePlay-${VERSION}-x64.exe"
ls -lh "$REPO_DIR/LitePlay-${VERSION}-x64.exe"

LIBMPV_DLL="${LITEPLAY_LIBMPV_DLL:-$WIN_DIR/libmpv-2.dll}"
if [ -f "$LIBMPV_DLL" ]; then
    echo "Cross-compiling LitePlay-${VERSION}-with-codecs-x64.exe (bundled libmpv-2.dll)..."
    LITEPLAY_LIBMPV_DLL="$LIBMPV_DLL" \
    RUSTFLAGS="$COMMON_RUSTFLAGS" \
    CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER="$WRAP" \
    "$CARGO" build --release --manifest-path "$WIN_DIR/Cargo.toml" --target x86_64-pc-windows-gnu --features bundled-codecs
    cp "$EXE" "$REPO_DIR/LitePlay-${VERSION}-with-codecs-x64.exe"
    ls -lh "$REPO_DIR/LitePlay-${VERSION}-with-codecs-x64.exe"
else
    echo "Note: $LIBMPV_DLL not found locally; skipping bundled-codecs Windows .exe (CI will fetch & build both)."
fi

if command -v makensis >/dev/null 2>&1; then
    echo "Building NSIS installer LitePlay-${VERSION}-Setup-x64.exe..."
    makensis -DVERSION="$VERSION" -DVARIANT="" -DEXE_PATH="$REPO_DIR/LitePlay-${VERSION}-x64.exe" -DOUT_FILE="$REPO_DIR/LitePlay-${VERSION}-Setup-x64.exe" "$WIN_DIR/installer.nsi"
    if [ -f "$REPO_DIR/LitePlay-${VERSION}-with-codecs-x64.exe" ]; then
        echo "Building NSIS installer LitePlay-${VERSION}-with-codecs-Setup-x64.exe..."
        makensis -DVERSION="$VERSION" -DVARIANT=" (With Codecs)" -DEXE_PATH="$REPO_DIR/LitePlay-${VERSION}-with-codecs-x64.exe" -DOUT_FILE="$REPO_DIR/LitePlay-${VERSION}-with-codecs-Setup-x64.exe" "$WIN_DIR/installer.nsi"
    fi
else
    echo "Note: makensis not found locally; skipping NSIS installers (CI will build both)."
fi
