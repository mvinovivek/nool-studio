"""Trial: flag recall with PaddleOCR (CPU) as the second reading. Run paddle_cpu.py first.
usage: <murugavel-ocr venv python> with_paddle.py <murugavel-ocr> <book folder name> [paddle output folder]"""
import collections, json, sys
import flag_recall as fr

PADDLE = fr.OUT / (sys.argv[3] if len(sys.argv) > 3 else "paddle")
fr.OUT.mkdir(exist_ok=True)

for label, keep_tess in (("Sarvam + Paddle + Tesseract", True), ("Sarvam + Paddle", False)):
    t = collections.Counter()
    for seed in (1, 2, 3):
        book, planted = fr.make("surya+tesseract", seed)      # same planted errors as the other rows
        for f in book.glob("p*.json"):
            d = json.loads(f.read_text(encoding="utf-8"))
            lines = json.loads((PADDLE / f.name).read_text(encoding="utf-8"))["lines"]
            d["surya"] = [{**l, "words": [{"t": w, "conf": l["conf"], "box": l["box"]} for w in l["t"].split()]}
                          for l in lines]
            if not keep_tess:
                d["tess"] = []
            f.write_text(json.dumps(d, ensure_ascii=False), encoding="utf-8")
        words = fr.run_hybrid(book, "surya+tesseract" if keep_tess else "tesseract")
        flagged = collections.Counter((n, x) for n, w in words if "flags" in w for x in fr.TAMIL.findall(w["t"]))
        t["caught"] += sum((collections.Counter(planted) & flagged).values())
        t["planted"] += len(planted)
        t["flags"] += sum("flags" in w for _, w in words)
        t["words"] += len(words)
    print(f"{label:30} caught {t['caught']}/{t['planted']} ({t['caught'] / t['planted']:.0%})   words flagged {t['flags'] / t['words']:.1%}")
