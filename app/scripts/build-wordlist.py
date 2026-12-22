"""Word list and morphology models for the checks, taken from a murugavel-ocr checkout.
usage (from app/): python scripts/build-wordlist.py <murugavel-ocr>
Sources and credits: docs/credits.md. Only these go in: the Kaniyam word frequencies (public domain),
Winslow's dictionary and the Sorkuvai words. Do not add a dictionary without checking its terms and crediting it."""
import collections, gzip, pathlib, re, shutil, sys, unicodedata

old = pathlib.Path(sys.argv[1])
res = pathlib.Path(__file__).resolve().parent.parent / "src-tauri/resources"
TAMIL = re.compile(r"[\u0b80-\u0bff]+")
norm = lambda s: unicodedata.normalize("NFC", s.replace("\u200c", "").replace("\u200d", ""))

freq = collections.Counter()
for f in (old / "data/words_and_frequency").iterdir():
    for line in f.open(encoding="utf-8", errors="ignore"):
        w, _, n = line.rstrip().rpartition(",")
        if n.isdigit() and TAMIL.fullmatch(norm(w)):
            freq[norm(w)] += int(n)
dictionary = set()
kept = sorted(f for f in (old / "tools/neech").glob("*.csv") if f.name.lower().startswith(("winslow", "sorkuvai")))
if not any("winslow" in f.name.lower() for f in kept) or len(kept) < 2:
    sys.exit("Winslow and Sorkuvai files not found in tools/neech")
for f in kept:
    for line in f.open(encoding="utf-8", errors="ignore"):
        dictionary.update(TAMIL.findall(norm(line)))
words = sorted(dictionary | {w for w, n in freq.items() if n >= 5})
with gzip.open(res / "words.tsv.gz", "wt", encoding="utf-8", newline="\n") as out:
    for w in words:
        out.write(f"{w}\t{freq[w]}\t{int(w in dictionary)}\n")

(res / "morph").mkdir(exist_ok=True)
for f in (old / "tools/thamizhi-morph/FST-Models").glob("*.fst"):
    if "guess" not in f.name:
        shutil.copy(f, res / "morph" / f.name)
shutil.copy(old / "tools/thamizhi-morph/LICENSE", res / "morph/LICENSE")
print(f"{len(words)} words, {(res / 'words.tsv.gz').stat().st_size / 1e6:.1f} MB")
