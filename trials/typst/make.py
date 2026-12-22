"""Trial: typeset reviewed verse pages with Typst. usage: python make.py <murugavel-ocr book folder>"""
import json, pathlib, subprocess, sys
book = pathlib.Path(sys.argv[1])
md = next(book.glob("*[0-9].md")).read_text(encoding="utf-8")
here = pathlib.Path(__file__).parent
(here / "out").mkdir(exist_ok=True)
paras = [p for p in md.split("\n\n") if p.strip()][:40]
body = "\n\n".join(f"#para-or-verse({json.dumps(p, ensure_ascii=False)})" for p in paras)
(here / "out/book.typ").write_text('''#set page(paper: "a5", margin: 16mm, numbering: "1")
#set text(font: "Nirmala UI", lang: "ta", size: 10pt)
#set par(justify: true, leading: 0.8em)
#let para-or-verse(s) = {
  if s.contains("\\n") { block(inset: (left: 1.5em), s.split("\\n").map(l => l.trim()).join(linebreak())) }
  else { par(s) }
}
''' + body, encoding="utf-8")
subprocess.run(["typst", "compile", "out/book.typ", "out/page-{p}.png", "--ppi", "150"], cwd=here, check=True)
subprocess.run(["typst", "compile", "out/book.typ", "out/book.pdf"], cwd=here, check=True)

# second version: Markdown marks removed, long words may break between syllables
import re
def breakable(word):
    g = re.findall(r"[\u0b80-\u0bff][\u0bbe-\u0bcd\u0bd7\u0b82]*|.", word)
    if len(g) < 6:
        return word
    out = "".join(g[:3])
    for i in range(3, len(g)):
        # never start a line with a bare consonant (one carrying a pulli)
        out += ("\u00ad" if i <= len(g) - 3 and not g[i].endswith("\u0bcd") else "") + g[i]
    return out

src = (here / "out/book.typ").read_text(encoding="utf-8")
head, rest = src.split("\n\n#para-or-verse", 1) if "\n\n#para-or-verse" in src else (src, "")
clean = [re.sub(r"<!--.*?-->|\*\*|^#+ |^> ?", "", p, flags=re.M).strip() for p in paras]
body = "\n\n".join(f"#para-or-verse({json.dumps(re.sub(r'[\u0b80-\u0bff]+', lambda m: breakable(m.group()), p), ensure_ascii=False)})"
                   for p in clean if p)
(here / "out/clean.typ").write_text(head.split("\n#para-or-verse")[0] + "\n" + body, encoding="utf-8")
subprocess.run(["typst", "compile", "out/clean.typ", "out/clean-{p}.png", "--ppi", "150"], cwd=here, check=True)
