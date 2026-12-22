"""Same words through pyfoma and the Rust matcher. usage: <murugavel-ocr venv python> compare.py <murugavel-ocr>"""
import pathlib, re, subprocess, sys
OLD = pathlib.Path(sys.argv[1]).resolve()
sys.path.insert(0, str(OLD / "ocr"))
from lexicon import Lexicon, norm, graphemes
here = pathlib.Path(__file__).parent
words = set()
for f in (OLD / "work").glob("*/sarvam/p*.md"):
    words.update(re.findall(r"[\u0b80-\u0bff]+", norm(f.read_text(encoding="utf-8"))))
# plus pieces and damaged forms, so there are plenty of words that should be rejected
words |= {w[::-1] for w in list(words)[::3]} | {"".join(graphemes(w)[1:]) for w in words}
words = sorted(w for w in words if w)
(here / "out/words.txt").write_text("\n".join(words), encoding="utf-8")
lex = Lexicon()
exe = here / "target/release/morph.exe"
run = subprocess.run([str(exe), str(OLD / "tools/thamizhi-morph/FST-Models"), str(here / "out/words.txt")],
                     capture_output=True, text=True, encoding="utf-8", check=True)
rust = dict(l.split("\t") for l in run.stdout.splitlines())
differ = [w for w in words if (rust[w] == "1") != lex.morph(w)]
print(run.stderr.strip())
print(f"words {len(words)}  accepted by Python {sum(map(lex.morph, words))}  by Rust {sum(v == '1' for v in rust.values())}  disagreements {len(differ)}")
(here / "out/differ.txt").write_text("\n".join(differ), encoding="utf-8")
