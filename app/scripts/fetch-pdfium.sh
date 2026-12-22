#!/bin/sh
# PDFium (Google's PDF renderer), prebuilt for Windows x64 by https://github.com/bblanchon/pdfium-binaries
# usage (Git Bash, from app/): sh scripts/fetch-pdfium.sh
set -e
tmp=$(mktemp -d)
curl -fL -o "$tmp/pdfium.tgz" https://github.com/bblanchon/pdfium-binaries/releases/latest/download/pdfium-win-x64.tgz
tar -xzf "$tmp/pdfium.tgz" -C "$tmp"
cp "$tmp/bin/pdfium.dll" src-tauri/resources/pdfium.dll
cp "$tmp/LICENSE" src-tauri/resources/pdfium-LICENSE.txt
cat "$tmp/VERSION"
rm -rf "$tmp"
