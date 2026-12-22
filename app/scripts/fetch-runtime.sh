#!/bin/sh
# Everything the app ships besides its own code. usage (Git Bash, from app/): sh scripts/fetch-runtime.sh
set -e
res=src-tauri/resources
mkdir -p $res/dll $res/models/det $res/models/rec $res/morph
sh scripts/fetch-pdfium.sh
# OCR models: official PaddlePaddle repositories
hf=https://huggingface.co/PaddlePaddle
for f in inference.onnx inference.yml; do
  curl -fsSL -o $res/models/det/$f $hf/PP-OCRv5_mobile_det_onnx/resolve/main/$f
  curl -fsSL -o $res/models/rec/$f $hf/ta_PP-OCRv5_mobile_rec_onnx/resolve/main/$f
done
# Typst (makes the PDF) and the Noto Tamil fonts (Open Font License)
mkdir -p $res/typst $res/fonts
tmp=$(mktemp -d)
curl -fsSL -o "$tmp/typst.zip" https://github.com/typst/typst/releases/download/v0.14.2/typst-x86_64-pc-windows-msvc.zip
unzip -q "$tmp/typst.zip" -d "$tmp"
cp "$tmp"/typst-x86_64-pc-windows-msvc/typst.exe "$tmp"/typst-x86_64-pc-windows-msvc/LICENSE $res/typst/
rm -rf "$tmp"
noto=https://github.com/notofonts/notofonts.github.io/raw/main/fonts/NotoSerifTamil/hinted/ttf
for w in Regular Bold; do curl -fsSL -o $res/fonts/NotoSerifTamil-$w.ttf $noto/NotoSerifTamil-$w.ttf; done
curl -fsSL -o $res/fonts/OFL.txt https://raw.githubusercontent.com/notofonts/tamil/main/OFL.txt
# DirectML (needed by ONNX Runtime): Microsoft's NuGet package
tmp=$(mktemp -d)
curl -fsSL -o "$tmp/dml.zip" https://www.nuget.org/api/v2/package/Microsoft.AI.DirectML
unzip -q "$tmp/dml.zip" bin/x64-win/DirectML.dll LICENSE.txt -d "$tmp"
cp "$tmp/bin/x64-win/DirectML.dll" $res/dll/
cp "$tmp/LICENSE.txt" $res/dll/DirectML-LICENSE.txt
rm -rf "$tmp"
# Visual C++ runtime, which a clean PC may not have
for d in msvcp140.dll msvcp140_1.dll vcruntime140.dll vcruntime140_1.dll; do cp "$SYSTEMROOT/System32/$d" $res/dll/; done
