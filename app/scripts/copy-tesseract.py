"""Tesseract and only the libraries it needs, plus the Tamil and English data, into resources/tesseract.
usage (from app/): python scripts/copy-tesseract.py <Tesseract install folder> <tessdata folder>
Needs `objdump` (binutils) on the PATH to follow which libraries are used."""
import pathlib, re, shutil, subprocess, sys

src, data = pathlib.Path(sys.argv[1]), pathlib.Path(sys.argv[2])
out = pathlib.Path(__file__).resolve().parent.parent / "src-tauri/resources/tesseract"
todo, seen = ["tesseract.exe"], set()
while todo:
    name = todo.pop()
    if name in seen:
        continue
    seen.add(name)
    listing = subprocess.run(["objdump", "-p", str(src / name)], capture_output=True, check=True, text=True).stdout
    todo += [n for n in re.findall(r"DLL Name: (\S+)", listing) if (src / n).exists()]
shutil.rmtree(out, ignore_errors=True)
(out / "tessdata").mkdir(parents=True)
for name in seen:
    shutil.copy(src / name, out / name)
for lang in ("tam", "eng"):
    shutil.copy(data / f"{lang}.traineddata", out / "tessdata")
shutil.copy(src / "doc/LICENSE", out / "LICENSE.txt")
print(f"{len(seen)} program files, {sum(f.stat().st_size for f in out.rglob('*') if f.is_file()) / 1e6:.0f} MB in all")
