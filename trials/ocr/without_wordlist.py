"""Trial: how much do the flags depend on the Kaniyam word list (licence unclear)?
usage: <murugavel-ocr venv python> without_wordlist.py <murugavel-ocr> <book folder name>"""
import collections
import flag_recall as fr

def run(label):
    for f in (fr.lex.known, fr.lex.valid):
        f.cache_clear()
    t = collections.Counter()
    for seed in (1, 2, 3):
        book, planted = fr.make("dictionary", seed)
        words = fr.dictionary_only(book)
        flagged = collections.Counter((n, x) for n, w in words if "flags" in w for x in fr.TAMIL.findall(w["t"]))
        t["caught"] += sum((collections.Counter(planted) & flagged).values())
        t["planted"] += len(planted)
        t["flags"] += sum("flags" in w for _, w in words)
        t["words"] += len(words)
    print(f"{label:28} caught {t['caught'] / t['planted']:.0%}   words flagged {t['flags'] / t['words']:.1%}")

fr.OUT.mkdir(exist_ok=True)
run("with Kaniyam list")
fr.lex.freq = collections.Counter()
run("Neechalkaran + analyser only")
