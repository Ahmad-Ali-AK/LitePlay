#!/usr/bin/env bash
set -euo pipefail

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

echo "Cross-compiling liteplay.exe (x86_64-pc-windows-gnu)..."
RUSTFLAGS="-C linker-flavor=ld.lld -C link-arg=-L$MINGW_LIB -C link-arg=-L$GCC_LIB -C link-arg=$MINGW_LIB/crt2.o -C link-arg=$GCC_LIB/crtbegin.o" \
CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER="$WRAP" \
"$CARGO" build --release --manifest-path "$WIN_DIR/Cargo.toml" --target x86_64-pc-windows-gnu

EXE="$WIN_DIR/target/x86_64-pc-windows-gnu/release/liteplay.exe"
if [ ! -f "$EXE" ]; then
    echo "Error: liteplay.exe was not produced" >&2
    exit 1
fi

STAGE="$WIN_DIR/target/portable/LitePlay-1.3.0-win64"
rm -rf "$STAGE"
mkdir -p "$STAGE"
cp "$EXE" "$STAGE/liteplay.exe"
cp "$REPO_DIR/assets/liteplay.svg" "$STAGE/liteplay.svg"
cat > "$STAGE/README-WINDOWS.txt" <<'TXT'
LitePlay v1.2.0 for Windows (x64)
=================================
Created by Ahmed — Made with Love in Pakistan
GitHub: https://github.com/Ahmad-Ali-AK/LitePlay-/

How to run:
1. Place `libmpv-2.dll` (64-bit) in this same folder next to `liteplay.exe`
   (or anywhere in your system PATH).
   Download from: https://sourceforge.net/projects/mpv-player-windows/files/libmpv/
2. Double-click `liteplay.exe` (or drag & drop a video onto it).

Shortcuts:
  Space        Play / Pause
  F / F11      Fullscreen (Esc to exit)
  Left / Right Seek -5s / +5s (Shift: 1s, Ctrl: 60s)
  Up / Down    Volume -5% / +5% (up to 150%)
  M            Mute / Unmute
  [ / ] / BS   Speed -0.25x / +0.25x / 1.0x
  . / ,        Frame step forward / back
  S            Screenshot
  V / C / B    Toggle Sub / Cycle Sub / Cycle Audio
  L            A-B Loop
  P            Toggle Playlist sidebar
  Ctrl+O       Open File(s)
  Q            Quit
TXT

OUT_ZIP="$REPO_DIR/liteplay-1.3.0-windows-x64.zip"
rm -f "$OUT_ZIP"
(cd "$WIN_DIR/target/portable" && zip -q -r "$OUT_ZIP" "LitePlay-1.3.0-win64")
cp "$EXE" "$REPO_DIR/liteplay.exe"

echo "Built Windows deliverables:"
ls -lh "$REPO_DIR/liteplay.exe" "$OUT_ZIP"
