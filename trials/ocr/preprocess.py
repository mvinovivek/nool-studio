"""Trial: does cleaning up the page image help the free local engines?
usage: <murugavel-ocr venv python> preprocess.py <murugavel-ocr> <book folder name> <paddle.exe> <onnx model folder>
Scores each treatment as the share of reviewed words the engine read, in order. Sarvam is not run (paid)."""
import difflib, json, pathlib, re, subprocess, sys, unicodedata
from concurrent.futures import ThreadPoolExecutor
from PIL import Image, ImageFilter, ImageOps

OLD, NAME, EXE, MODELS = pathlib.Path(sys.argv[1]), sys.argv[2], sys.argv[3], sys.argv[4]
BOOK, OUT = OLD / "work" / NAME, pathlib.Path(__file__).parent / "out/pre"


def scaled(im, k):
    return im.resize((round(im.width * k), round(im.height * k)), Image.LANCZOS)


TREATMENTS = {
    "as scanned": lambda im: im,
    "more contrast": lambda im: ImageOps.autocontrast(im, cutoff=(2, 40)),
    "sharpen": lambda im: im.filter(ImageFilter.UnsharpMask(radius=2, percent=150)),
    "black and white": lambda im: im.point(lambda v: 255 if v > 160 else 0),
    "thicker strokes": lambda im: im.filter(ImageFilter.MinFilter(3)),
    "slight blur": lambda im: im.filter(ImageFilter.GaussianBlur(1)),
    "shrink to 70%": lambda im: scaled(im, 0.7),
    "enlarge to 150%": lambda im: scaled(im, 1.5),
}


def words(s):
    return re.findall(r"[\u0b80-\u0bff]+", unicodedata.normalize("NFC", s.replace("\u200c", "")))


fix = json.loads((BOOK / "corrections.json").read_text(encoding="utf-8"))
truth = {p["page"]: words(" ".join(fix.get(f"{p['page']}:{i}", " ".join(w["t"] for w in l["words"]))
                                   for i, l in enumerate(p["lines"])))
         for p in json.loads((BOOK / "flags.json").read_text(encoding="utf-8"))}


def right(page, text):
    return sum(m.size for m in difflib.SequenceMatcher(None, truth[page], words(text), autojunk=False).get_matching_blocks())


def tesseract(png):
    return subprocess.run(["tesseract", str(png), "stdout", "-l", "tam+eng", "--tessdata-dir", str(OLD / "tools/tessdata")],
                          capture_output=True, check=True).stdout.decode("utf-8")


total = sum(map(len, truth.values()))
for label, treat in TREATMENTS.items():
    folder = OUT / label.replace(" ", "-").replace("%", "")
    folder.mkdir(parents=True, exist_ok=True)
    for page in truth:
        treat(Image.open(BOOK / f"p{page:04}.png").convert("L")).save(folder / f"p{page:04}.png")
    subprocess.run([EXE, MODELS, str(folder), str(folder / "paddle")], check=True, capture_output=True)
    paddle = 0
    for page in truth:
        lines = json.loads((folder / "paddle" / f"p{page:04}.json").read_text(encoding="utf-8"))["lines"]
        k = Image.open(folder / f"p{page:04}.png").width / Image.open(BOOK / f"p{page:04}.png").width
        lines.sort(key=lambda l: (l["box"][1] / k // 30, l["box"][0]))
        paddle += right(page, " ".join(l["t"] for l in lines))
    with ThreadPoolExecutor(6) as pool:
        texts = pool.map(tesseract, [folder / f"p{page:04}.png" for page in truth])
    tess = sum(right(page, t) for page, t in zip(truth, texts))
    print(f"{label:18} PaddleOCR {paddle / total:.1%}   Tesseract {tess / total:.1%}   ({total} words)", flush=True)
