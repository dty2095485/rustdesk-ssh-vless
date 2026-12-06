#!/usr/bin/env bash
# Cross-compile the in-process Android Xray core (c-shared libxraycore.so) from
# libXray's cgo_bridge. Runs in WSL, like build_android_core.sh.
#
# usage: build_libxray_android.sh [LIBXRAY_SRC]
#   LIBXRAY_SRC  libXray source checkout (default: $LIBXRAY_SRC or
#                /mnt/d/AGG/RD/work/libxray/src)
#
# environment:
#   LIBXRAY_TAG       tag to clone when LIBXRAY_SRC is absent (default v26.11.9)
#   LIBXRAY_WORK      clone parent directory (default /opt/build/libxray)
#   ANDROID_NDK_HOME  NDK root (default /opt/android/android-ndk-r28c)
#   GO_BIN            go executable (default: go from PATH)
#   CLIENT_DIR        client tree; when set, copy the library into jniLibs
#   OUT_DIR           output directory (default: <libXray>/android_out)
set -euo pipefail

LIBXRAY_SRC=${1:-${LIBXRAY_SRC:-/mnt/d/AGG/RD/work/libxray/src}}
LIBXRAY_TAG=${LIBXRAY_TAG:-v26.11.9}
LIBXRAY_WORK=${LIBXRAY_WORK:-/opt/build/libxray}
ANDROID_NDK_HOME=${ANDROID_NDK_HOME:-/opt/android/android-ndk-r28c}
GO_BIN=${GO_BIN:-go}
CLIENT_DIR=${CLIENT_DIR:-}
OUT_DIR=${OUT_DIR:-}

if [ ! -d "$LIBXRAY_SRC/cgo_bridge" ]; then
  echo "== clone libXray $LIBXRAY_TAG =="
  mkdir -p "$LIBXRAY_WORK"
  LIBXRAY_SRC="$LIBXRAY_WORK/libxray-$LIBXRAY_TAG"
  if [ ! -d "$LIBXRAY_SRC/.git" ]; then
    git clone --depth 1 --branch "$LIBXRAY_TAG" \
      https://github.com/XTLS/libXray "$LIBXRAY_SRC"
  fi
fi

[ -d "$LIBXRAY_SRC/cgo_bridge" ] || { echo "not a libXray tree: $LIBXRAY_SRC"; exit 1; }
[ -x "$ANDROID_NDK_HOME/toolchains/llvm/prebuilt/linux-x86_64/bin/aarch64-linux-android24-clang" ] \
  || { echo "Android NDK not found: $ANDROID_NDK_HOME"; exit 1; }

if [ -z "$OUT_DIR" ]; then
  OUT_DIR="$LIBXRAY_SRC/android_out"
fi
mkdir -p "$OUT_DIR"

export GOOS=android
export GOARCH=arm64
export CGO_ENABLED=1
export CC="$ANDROID_NDK_HOME/toolchains/llvm/prebuilt/linux-x86_64/bin/aarch64-linux-android24-clang"
export CXX="$ANDROID_NDK_HOME/toolchains/llvm/prebuilt/linux-x86_64/bin/aarch64-linux-android24-clang++"
export GOTOOLCHAIN=${GOTOOLCHAIN:-auto}

echo "== source =="
echo "LIBXRAY_SRC=$LIBXRAY_SRC"
cd "$LIBXRAY_SRC"

echo "== go build c-shared =="
"$GO_BIN" build -buildmode=c-shared -trimpath \
  -ldflags="-s -w -buildid= -checklinkname=0 -extldflags=-Wl,-z,max-page-size=16384" \
  -o "$OUT_DIR/libxraycore.so" ./cgo_bridge

READELF="$ANDROID_NDK_HOME/toolchains/llvm/prebuilt/linux-x86_64/bin/llvm-readelf"
if [ -x "$READELF" ]; then
  "$READELF" --dyn-syms "$OUT_DIR/libxraycore.so" > "$OUT_DIR/libxraycore.syms"
  grep -q 'CGoInvoke' "$OUT_DIR/libxraycore.syms" \
    || { echo "CGoInvoke export missing"; exit 1; }
  grep -q 'CGoFree' "$OUT_DIR/libxraycore.syms" \
    || { echo "CGoFree export missing"; exit 1; }
  echo "== exports ok =="
fi
ls -l "$OUT_DIR/libxraycore.so"

if [ -n "$CLIENT_DIR" ]; then
  JNI="$CLIENT_DIR/flutter/android/app/src/main/jniLibs/arm64-v8a"
  mkdir -p "$JNI"
  cp "$OUT_DIR/libxraycore.so" "$JNI/libxraycore.so"
  echo "== copied to $JNI/libxraycore.so =="
fi

echo ANDROID_LIBXRAY_READY
