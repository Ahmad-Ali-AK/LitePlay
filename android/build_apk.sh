#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "$0")" && pwd)"
REPO_DIR="$(cd "$ROOT_DIR/.." && pwd)"
TOOLCHAIN="$HOME/.local/android-toolchain"
JAVA_HOME="$TOOLCHAIN/jdk"
SDK="$TOOLCHAIN/sdk"
BT="$SDK/build-tools/35.0.0"
PLATFORM="$SDK/platforms/android-35/android.jar"

export JAVA_HOME
export PATH="$JAVA_HOME/bin:$BT:$PATH"

BUILD="$ROOT_DIR/build"
rm -rf "$BUILD"
mkdir -p "$BUILD/compiled_res" "$BUILD/gen" "$BUILD/classes" "$BUILD/dex"

echo "1) Compiling Android resources with aapt2..."
"$BT/aapt2" compile --dir "$ROOT_DIR/res" -o "$BUILD/compiled_res/res.zip"

echo "2) Linking resources & generating R.java..."
"$BT/aapt2" link \
    -o "$BUILD/base.apk" \
    -I "$PLATFORM" \
    --manifest "$ROOT_DIR/AndroidManifest.xml" \
    --java "$BUILD/gen" \
    --auto-add-overlay \
    "$BUILD/compiled_res/res.zip"

echo "3) Compiling Java sources..."
javac -source 11 -target 11 \
    -classpath "$PLATFORM" \
    -d "$BUILD/classes" \
    "$BUILD/gen/com/liteplay/player/R.java" \
    "$ROOT_DIR"/src/com/liteplay/player/*.java

echo "4) Converting bytecode to DEX with d8..."
"$BT/d8" \
    --release \
    --min-api 26 \
    --lib "$PLATFORM" \
    --output "$BUILD/dex" \
    "$BUILD"/classes/com/liteplay/player/*.class

echo "5) Packaging classes.dex into APK..."
cp "$BUILD/base.apk" "$BUILD/unsigned.apk"
(cd "$BUILD/dex" && zip -q -u "$BUILD/unsigned.apk" classes.dex)

echo "6) Aligning APK..."
"$BT/zipalign" -f -p 4 "$BUILD/unsigned.apk" "$BUILD/aligned.apk"

KEYSTORE="$ROOT_DIR/liteplay-release.keystore"
if [ ! -f "$KEYSTORE" ]; then
    echo "Generating signing keystore..."
    "$JAVA_HOME/bin/keytool" -genkeypair -v \
        -keystore "$KEYSTORE" \
        -alias liteplay \
        -keyalg RSA -keysize 2048 -validity 10000 \
        -storepass liteplay123 -keypass liteplay123 \
        -dname "CN=LitePlay,O=LitePlay,C=US" >/dev/null 2>&1
fi

OUT_APK="$REPO_DIR/liteplay-1.3.0.apk"
echo "7) Signing APK..."
"$BT/apksigner" sign \
    --ks "$KEYSTORE" \
    --ks-key-alias liteplay \
    --ks-pass pass:liteplay123 \
    --key-pass pass:liteplay123 \
    --out "$OUT_APK" \
    "$BUILD/aligned.apk"

echo "8) Verifying APK signature..."
"$BT/apksigner" verify --print-certs "$OUT_APK" | head -n 5
ls -lh "$OUT_APK"
