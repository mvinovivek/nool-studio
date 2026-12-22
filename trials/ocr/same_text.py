"""How alike are two PaddleOCR runs? usage: python same_text.py out/paddle out/paddle-rust"""
import difflib, json, pathlib, sys
a, b = map(pathlib.Path, sys.argv[1:3])
def words(f):
    lines = json.loads(f.read_text(encoding="utf-8"))["lines"]
    return " ".join(l["t"] for l in sorted(lines, key=lambda l: (l["box"][1] // 30, l["box"][0]))).split()
same = total = 0
secs = {a: 0.0, b: 0.0}
for f in sorted(a.glob("p*.json")):
    x, y = words(f), words(b / f.name)
    same += sum(m.size for m in difflib.SequenceMatcher(None, x, y, autojunk=False).get_matching_blocks())
    total += len(x)
    for d in secs:
        secs[d] += json.loads((d / f.name).read_text(encoding="utf-8"))["seconds"]
print(f"words identical and in order: {same}/{total} ({same / total:.1%})   seconds: {a.name} {secs[a]:.0f}, {b.name} {secs[b]:.0f}")
