"""Trial: how many planted look-alike errors does each setup catch, without paid OCR calls?
usage: <murugavel-ocr>/.venv/Scripts/python.exe flag_recall.py <murugavel-ocr> <book folder name>
Reads the old project's cached pages; writes only to ./out."""
import collections, json, pathlib, random, re, shutil, subprocess, sys

OLD, NAME = pathlib.Path(sys.argv[1]).resolve(), sys.argv[2]
sys.path[:0] = [str(OLD / "ocr"), str(OLD / "review/server")]
from common import core, merge_lines
from lexicon import Lexicon, TAMIL
from gold import inject

BOOK, OUT = OLD / "work" / NAME, pathlib.Path(__file__).parent / "out"
SOURCE = (OLD / "ocr/hybrid.py").read_text(encoding="utf-8")
RULE = '"Surya and Tesseract agree against Sarvam"'
assert RULE in SOURCE
lex = Lexicon()


def make(variant, seed):
    """A scratch copy of the book with errors planted in Sarvam's text."""
    book = OUT / f"{variant}-{seed}"
    shutil.rmtree(book, ignore_errors=True)
    (book / "sarvam").mkdir(parents=True)
    rng, planted = random.Random(seed), []
    for f in sorted(BOOK.glob("p*.json")):
        d = json.loads(f.read_text(encoding="utf-8"))
        n = d["page"]
        md = (BOOK / "sarvam" / f"p{n:04}.md").read_text(encoding="utf-8")
        words = list(re.finditer(r"[\u0b80-\u0bff]{3,}", md))
        picks = []
        for m in rng.sample(words, len(words)):
            bad = inject(m.group(), rng)
            if bad:
                picks.append((m.start(), m.end(), bad))
            if len(picks) == 10:
                break
        for start, end, bad in sorted(picks, reverse=True):
            md = md[:start] + bad + md[end:]
            planted.append((n, bad))
        (book / "sarvam" / f"p{n:04}.md").write_text(md, encoding="utf-8")
        if variant == "tesseract":      # no GPU: Tesseract's words stand in for Surya's lines
            d["surya"] = [{"box": w["box"], "t": w["t"], "conf": 0.9, "words": [{**w, "conf": 0.9}]}
                          for w in d["tess"] if w["t"].strip()]
        (book / f.name).write_text(json.dumps(d, ensure_ascii=False), encoding="utf-8")
    return book, planted


def run_hybrid(book, variant):
    code = SOURCE
    if variant == "tesseract":          # with one second reading, "both agree against" is meaningless
        code = code.replace("if ours and theirs and", "if False and")
    script = OUT / f"hybrid_{variant}.py"
    script.write_text(f"import sys; sys.path.insert(0, {str(OLD / 'ocr')!r})\n" + code, encoding="utf-8")
    subprocess.run([sys.executable, str(script), str(book)], check=True, capture_output=True)
    pages = json.loads((book / "flags.hybrid.json").read_text(encoding="utf-8"))
    words = [(p["page"], w) for p in pages for l in p["lines"] for w in l["words"]]
    return words


def dictionary_only(book):
    """The Google Docs case: one reading, flag every word the dictionaries do not accept."""
    out = []
    for f in sorted((book / "sarvam").glob("p*.md")):
        n = int(f.stem[1:])
        for t in f.read_text(encoding="utf-8").split():
            w = {"t": t}
            if not all(x in lex.approved or lex.valid(x) for x in TAMIL.findall(t)):
                w["flags"] = 1
            out.append((n, w))
    return out


if __name__ == "__main__":
    OUT.mkdir(exist_ok=True)
    totals = collections.defaultdict(collections.Counter)
    for seed in (1, 2, 3):
        for variant in ("surya+tesseract", "tesseract", "dictionary"):
            book, planted = make(variant, seed)
            words = dictionary_only(book) if variant == "dictionary" else run_hybrid(book, variant)
            flagged = collections.Counter((n, x) for n, w in words if "flags" in w for x in TAMIL.findall(w["t"]))
            want = collections.Counter(planted)
            t = totals[variant]
            t["planted"] += len(planted)
            t["caught"] += sum((want & flagged).values())
            t["flags"] += sum("flags" in w for _, w in words)
            t["words"] += len(words)
    for v, t in totals.items():
        print(f"{v:16} caught {t['caught']}/{t['planted']} ({t['caught'] / t['planted']:.0%})   "
              f"words flagged {t['flags'] / t['words']:.1%}")
