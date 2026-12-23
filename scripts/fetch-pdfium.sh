#!/usr/bin/env bash
# 下载当前平台的 PDFium 动态库到 src-tauri/resources/pdfium/。
#
# 来源：https://github.com/bblanchon/pdfium-binaries
# 用法：bash scripts/fetch-pdfium.sh
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
DEST="$ROOT/src-tauri/resources/pdfium"

OS="$(uname -s)"
ARCH="$(uname -m)"
case "$OS-$ARCH" in
  Darwin-arm64)  ASSET="pdfium-mac-arm64.tgz"; LIB_NAME="libpdfium.dylib"; LIB_DIR="lib" ;;
  Darwin-x86_64) ASSET="pdfium-mac-x64.tgz";   LIB_NAME="libpdfium.dylib"; LIB_DIR="lib" ;;
  Linux-x86_64)  ASSET="pdfium-linux-x64.tgz"; LIB_NAME="libpdfium.so";    LIB_DIR="lib" ;;
  Linux-aarch64) ASSET="pdfium-linux-arm64.tgz"; LIB_NAME="libpdfium.so";  LIB_DIR="lib" ;;
  MINGW*|MSYS*|CYGWIN*)
    ASSET="pdfium-win-x64.tgz"; LIB_NAME="pdfium.dll"; LIB_DIR="bin" ;;
  *)
    echo "❌ 不支持的平台：$OS-$ARCH" >&2
    exit 1
    ;;
esac

URL="https://github.com/bblanchon/pdfium-binaries/releases/latest/download/$ASSET"
TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT

echo "→ 下载 $ASSET"
curl -fL --retry 3 "$URL" -o "$TMP/pdfium.tgz"
tar xzf "$TMP/pdfium.tgz" -C "$TMP"

mkdir -p "$DEST"
cp "$TMP/$LIB_DIR/$LIB_NAME" "$DEST/$LIB_NAME"
[ -f "$TMP/LICENSE" ] && cp "$TMP/LICENSE" "$DEST/LICENSE"

echo "✅ PDFium 已就位：$DEST/$LIB_NAME"
