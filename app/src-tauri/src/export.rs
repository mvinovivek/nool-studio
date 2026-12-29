//! The finished book: Word, PDF (through Typst) and plain text, from the reviewed pages.
//! Paragraph rules ported from murugavel-ocr/review/server/compile.
use crate::checks::Line;
use crate::layout::FURNITURE;
use crate::lexicon::{graphemes, is_tamil};
use crate::project::write_safely;
use crate::review;
use regex::Regex;
use serde::Serialize;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

/// (பொ - உ) and friends, which open a commentary paragraph and are printed bold.
static OPENER: LazyLock<Regex> =
    LazyLock::new(|| Regex::new("^(\\(\\s*(?:பொ|சு|கு|வி)\\s*-\\s*[\u{b80}-\u{bff}]+\\s*\\.?\\))\\s*").expect("pattern"));

#[derive(Serialize, Debug, PartialEq)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Block {
    Heading { text: String },
    Para { lead: String, text: String },
    /// Verse or a quoted poem, line for line.
    Lines { quote: bool, lines: Vec<(u8, String)> },
    Source { text: String },
    Footnote { text: String },
}

fn text_of(l: &Line) -> String {
    l.words.iter().map(|w| w.t.as_str()).collect::<Vec<_>>().join(" ")
}

/// Add the next printed line, rejoining a word hyphenated across the two.
fn join(text: &mut String, next: &str) {
    if text.ends_with('-') && !text.ends_with(" -") {
        text.pop();
    } else if !text.is_empty() {
        text.push(' ');
    }
    text.push_str(next);
}

#[derive(Default)]
struct Builder {
    out: Vec<Block>,
    para: Vec<String>,
    verse: Vec<(u8, String)>,
    notes: Vec<String>,
    role: String,
}

impl Builder {
    /// End the paragraph or stanza. Footnotes waited for it, and between two stanzas of a poem they still wait.
    fn flush(&mut self, within_poem: bool) {
        if !self.para.is_empty() {
            let mut text = String::new();
            for t in self.para.drain(..) {
                join(&mut text, &t);
            }
            let (lead, text) = match OPENER.captures(&text) {
                Some(c) => (c[1].to_string(), text[c.get(0).map_or(0, |m| m.end())..].to_string()),
                None => (String::new(), text),
            };
            self.out.push(Block::Para { lead, text });
        }
        if !self.verse.is_empty() {
            self.out.push(Block::Lines { quote: self.role == "quote", lines: std::mem::take(&mut self.verse) });
        }
        if !within_poem {
            self.out.extend(self.notes.drain(..).map(|text| Block::Footnote { text }));
        }
    }

    /// Add a line. Says whether it begins a new paragraph, stanza or other block.
    fn line(&mut self, l: &Line) -> bool {
        let text = text_of(l);
        let role = if l.role.is_empty() { "prose" } else { l.role.as_str() };
        if text.is_empty() || FURNITURE.contains(&role) {
            return false;
        }
        if role == "footnote" {
            let last = self.notes.last_mut();
            // without a decision, every line stands by itself
            return match last {
                Some(note) if l.para == Some(false) => {
                    join(note, &text);
                    false
                }
                _ => {
                    self.notes.push(text);
                    true
                }
            };
        }
        let verse = matches!(role, "verse" | "quote");
        // is there a paragraph or stanza of this kind still open to add to?
        let open = if verse { !self.verse.is_empty() && role == self.role } else { !self.para.is_empty() };
        let starts = match role {
            "heading" | "source" => true,
            _ if l.para.is_some() => l.para == Some(true) || !open,
            _ if verse => role != self.role,
            _ => {
                !self.verse.is_empty()
                    || (role == "prose" && l.indent >= 1)
                    || OPENER.is_match(&text)
                    || ((role == "anvaya") != (self.role == "anvaya"))
            }
        };
        // at the top of a page a paragraph may carry on from the page before
        let begins = starts || (!open && !self.role.is_empty());
        if starts {
            self.flush(role == "verse" && self.role == "verse");
        }
        self.role = role.to_string();
        match role {
            "heading" => self.out.push(Block::Heading { text }),
            "source" => self.out.push(Block::Source { text }),
            _ if verse => match self.verse.last_mut() {
                Some(last) if l.cont => {
                    last.1.push(' ');
                    last.1.push_str(&text);
                }
                _ => self.verse.push((l.indent.saturating_sub(2), text)),
            },
            _ => self.para.push(text),
        }
        begins
    }
}

/// For each line of a page, whether a new block begins at it: what the Layout screen draws.
pub fn starts(lines: &[Line]) -> Vec<bool> {
    let mut b = Builder::default();
    lines.iter().map(|l| b.line(l)).collect()
}

/// Pages in book order to blocks. Paragraphs run across pages.
pub fn blocks<'a>(lines: impl IntoIterator<Item = &'a Line>) -> Vec<Block> {
    let mut b = Builder::default();
    for l in lines {
        b.line(l);
    }
    b.flush(false);
    b.out
}

fn xml(s: &str) -> String {
    s.chars()
        .filter(|&c| c >= ' ' || c == '\t')
        .collect::<String>()
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

fn run(text: &str, bold: bool) -> String {
    let b = if bold { "<w:rPr><w:b/><w:bCs/></w:rPr>" } else { "" };
    format!("<w:r>{b}<w:t xml:space=\"preserve\">{}</w:t></w:r>", xml(text))
}

fn paragraph(style: &str, indent: u8, runs: &str) -> String {
    let ind = if indent > 0 { format!("<w:ind w:left=\"{}\"/>", 567 + 227 * u32::from(indent)) } else { String::new() };
    format!("<w:p><w:pPr><w:pStyle w:val=\"{style}\"/>{ind}</w:pPr>{runs}</w:p>")
}

fn style(id: &str, name: &str, size: u32, para: &str, run: &str) -> String {
    format!("<w:style w:type=\"paragraph\" w:styleId=\"{id}\"><w:name w:val=\"{name}\"/>\
             <w:pPr>{para}</w:pPr><w:rPr>{run}<w:sz w:val=\"{size}\"/><w:szCs w:val=\"{size}\"/></w:rPr></w:style>")
}

/// A small Word file with named styles, so the person can restyle it in Word.
pub fn docx(title: &str, note: &str, blocks: &[Block]) -> Result<Vec<u8>, String> {
    let mut body = paragraph("Title", 0, &run(title, false));
    if !note.is_empty() {
        body += &paragraph("Footnote", 0, &run(note, false));
    }
    for b in blocks {
        body += &match b {
            Block::Heading { text } => paragraph("Heading2", 0, &run(text, false)),
            Block::Para { lead, text } if lead.is_empty() => paragraph("Normal", 0, &run(text, false)),
            Block::Para { lead, text } => paragraph("Normal", 0, &(run(&format!("{lead} "), true) + &run(text, false))),
            Block::Lines { quote, lines } => lines.iter().enumerate()
                .map(|(n, (i, t))| {
                    let p = paragraph(if *quote { "Quote" } else { "Verse" }, *i, &run(t, false));
                    // a clear gap after the last line of a stanza
                    if n + 1 == lines.len() { p.replacen("</w:pPr>", "<w:spacing w:after=\"280\"/></w:pPr>", 1) } else { p }
                })
                .collect(),
            Block::Source { text } => paragraph("Source", 0, &run(text, false)),
            Block::Footnote { text } => paragraph("Footnote", 0, &run(text, false)),
        };
    }
    const NS: &str = "xmlns:w=\"http://schemas.openxmlformats.org/wordprocessingml/2006/main\"";
    let fonts = "<w:rFonts w:ascii=\"Nirmala UI\" w:hAnsi=\"Nirmala UI\" w:cs=\"Nirmala UI\"/><w:lang w:bidi=\"ta-IN\"/>";
    let styles = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?><w:styles {NS}><w:docDefaults><w:rPrDefault><w:rPr>{fonts}</w:rPr></w:rPrDefault></w:docDefaults>{}{}{}{}{}{}{}</w:styles>",
        style("Normal", "Normal", 22, "<w:spacing w:after=\"120\"/><w:jc w:val=\"both\"/>", ""),
        style("Title", "Title", 36, "<w:jc w:val=\"center\"/>", "<w:b/><w:bCs/>"),
        style("Heading2", "heading 2", 28, "<w:keepNext/><w:spacing w:before=\"240\" w:after=\"120\"/><w:jc w:val=\"center\"/><w:outlineLvl w:val=\"1\"/>", "<w:b/><w:bCs/>"),
        style("Verse", "Verse", 22, "<w:keepNext/><w:spacing w:after=\"0\"/><w:ind w:left=\"567\"/>", ""),
        style("Quote", "Quote", 22, "<w:spacing w:after=\"0\"/><w:ind w:left=\"567\"/>", "<w:i/><w:iCs/>"),
        style("Source", "Source", 20, "<w:jc w:val=\"right\"/>", ""),
        style("Footnote", "Footnote", 18, "<w:spacing w:after=\"60\"/>", ""),
    );
    let files = [
        ("[Content_Types].xml", "<?xml version=\"1.0\" encoding=\"UTF-8\"?><Types xmlns=\"http://schemas.openxmlformats.org/package/2006/content-types\"><Default Extension=\"rels\" ContentType=\"application/vnd.openxmlformats-package.relationships+xml\"/><Default Extension=\"xml\" ContentType=\"application/xml\"/><Override PartName=\"/word/document.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml\"/><Override PartName=\"/word/styles.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.wordprocessingml.styles+xml\"/></Types>".to_string()),
        ("_rels/.rels", "<?xml version=\"1.0\" encoding=\"UTF-8\"?><Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\"><Relationship Id=\"rId1\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument\" Target=\"word/document.xml\"/></Relationships>".to_string()),
        ("word/_rels/document.xml.rels", "<?xml version=\"1.0\" encoding=\"UTF-8\"?><Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\"><Relationship Id=\"rId1\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/styles\" Target=\"styles.xml\"/></Relationships>".to_string()),
        ("word/styles.xml", styles),
        ("word/document.xml", format!("<?xml version=\"1.0\" encoding=\"UTF-8\"?><w:document {NS}><w:body>{body}</w:body></w:document>")),
    ];
    let fail = |e: std::io::Error| format!("cannot make the Word file: {e}");
    let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    for (name, content) in files {
        zip.start_file(name, zip::write::SimpleFileOptions::default()).map_err(|e| e.to_string())?;
        zip.write_all(content.as_bytes()).map_err(fail)?;
    }
    Ok(zip.finish().map_err(|e| e.to_string())?.into_inner())
}

pub fn plain(title: &str, note: &str, blocks: &[Block]) -> String {
    let mut out = vec![title.to_string()];
    if !note.is_empty() {
        out.push(note.to_string());
    }
    for b in blocks {
        out.push(match b {
            Block::Heading { text } | Block::Source { text } | Block::Footnote { text } => text.clone(),
            Block::Para { lead, text } => format!("{lead} {text}").trim().to_string(),
            Block::Lines { lines, .. } => lines.iter().map(|(i, t)| "  ".repeat(usize::from(*i) + 1) + t).collect::<Vec<_>>().join("\n"),
        });
    }
    out.join("\n\n") + "\n"
}

/// Typst has no Tamil hyphenation, so long words may break between syllables (trial 2).
fn breakable(text: &str) -> String {
    text.split(' ')
        .map(|word| {
            let g = graphemes(word);
            if g.len() < 6 || !word.chars().any(is_tamil) {
                return word.to_string();
            }
            let mut out = g[..3].concat();
            for i in 3..g.len() {
                // never start a line with a bare consonant
                if i <= g.len() - 3 && !g[i].ends_with('\u{bcd}') {
                    out.push('\u{ad}');
                }
                out.push_str(&g[i]);
            }
            out
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// The page design. All text arrives as data, so nothing in a book can be read as Typst code.
const TEMPLATE: &str = r##"
#let book = json("book.json")
#set document(title: book.title)
#set page(paper: book.paper, margin: (x: 16mm, y: 18mm), numbering: "1")
#set text(font: ("Noto Serif Tamil", "Libertinus Serif"), lang: "ta", size: book.size * 1pt)
#set par(justify: true, leading: 0.75em, spacing: 1em)
#align(center, text(size: 1.7em, weight: "bold", book.title))
#if book.note != "" { align(center, text(size: 0.8em, book.note)) }
#v(1em)
#for b in book.blocks {
  if b.kind == "heading" {
    block(above: 1.6em, below: 1em, sticky: true, width: 100%, align(center, text(weight: "bold", size: 1.15em, b.text)))
  } else if b.kind == "para" {
    par({ if b.lead != "" { strong(b.lead); [ ] }; b.text })
  } else if b.kind == "lines" {
    block(above: 1.8em, below: 1.8em, inset: (left: 1.5em), {
      set par(justify: false, hanging-indent: 2em)
      set text(style: if b.quote { "italic" } else { "normal" })
      for l in b.lines { par(spacing: 0.6em, { h(l.at(0) * 0.6em); l.at(1) }) }
    })
  } else if b.kind == "source" {
    align(right, text(size: 0.9em, b.text))
  } else {
    block(text(size: 0.8em, b.text))
  }
}
"##;

#[derive(Serialize)]
struct Data<'a> {
    title: &'a str,
    note: &'a str,
    paper: &'a str,
    size: f32,
    blocks: Vec<Block>,
}

fn pdf(resources: &Path, title: &str, note: &str, paper: &str, blocks: Vec<Block>) -> Result<Vec<u8>, String> {
    let work = std::env::temp_dir().join(format!("nool-pdf-{}-{:?}", std::process::id(), std::thread::current().id()));
    std::fs::create_dir_all(&work).map_err(|e| format!("cannot make the PDF: {e}"))?;
    let blocks = blocks.into_iter().map(|b| match b {
        Block::Para { lead, text } => Block::Para { lead, text: breakable(&text) },
        other => other,
    }).collect();
    let (paper, size) = if paper == "a4" { ("a4", 12.0) } else { ("a5", 10.0) };
    let data = serde_json::to_vec(&Data { title, note, paper, size, blocks }).map_err(|e| e.to_string())?;
    let result = (|| {
        std::fs::write(work.join("book.json"), data).map_err(|e| e.to_string())?;
        std::fs::write(work.join("book.typ"), TEMPLATE).map_err(|e| e.to_string())?;
        let mut command = std::process::Command::new(resources.join("typst/typst.exe"));
        command.arg("compile").arg("--root").arg(&work).arg("--font-path").arg(resources.join("fonts"))
            .arg(work.join("book.typ")).arg(work.join("book.pdf"));
        #[cfg(windows)]
        std::os::windows::process::CommandExt::creation_flags(&mut command, 0x0800_0000); // no console window
        let out = command.output().map_err(|e| format!("cannot start Typst: {e}"))?;
        if !out.status.success() {
            return Err(format!("cannot make the PDF: {}", String::from_utf8_lossy(&out.stderr).chars().take(300).collect::<String>()));
        }
        std::fs::read(work.join("book.pdf")).map_err(|e| e.to_string())
    })();
    let _ = std::fs::remove_dir_all(&work);
    result
}

/// Every reviewed line of the book, in order, and how many pages had text.
fn gather(dir: &Path, pages: u32) -> Result<(Vec<Line>, u32), String> {
    let (mut lines, mut read) = (Vec::new(), 0);
    for page in 1..=pages {
        if let Some(p) = review::read(dir, page)? {
            read += 1;
            lines.extend(p.lines);
        }
    }
    Ok((lines, read))
}

/// Write one finished file into exports/. An earlier export is never replaced.
#[allow(clippy::too_many_arguments)]
pub fn export(resources: &Path, dir: &Path, title: &str, pages: u32, checked: u32, format: &str, paper: &str, day: &str) -> Result<PathBuf, String> {
    let (lines, read) = gather(dir, pages)?;
    if read == 0 {
        return Err("no page has been read yet, so there is nothing to export".into());
    }
    // say plainly how far the copy can be trusted
    let note = if checked >= pages {
        String::new()
    } else {
        format!("வரைவு · Draft: {checked} of {pages} pages checked{}", if read < pages { format!(", {} not yet read", pages - read) } else { String::new() })
    };
    let blocks = blocks(&lines);
    let bytes = match format {
        "docx" => docx(title, &note, &blocks)?,
        "txt" => plain(title, &note, &blocks).into_bytes(),
        "pdf" => pdf(resources, title, &note, paper, blocks)?,
        _ => return Err("unknown kind of file".into()),
    };
    let folder = dir.join("exports");
    std::fs::create_dir_all(&folder).map_err(|e| format!("cannot save: {e}"))?;
    let stem = crate::project::folder_name(&format!("{title} {day}"))?;
    let file = (1..).map(|n| folder.join(if n == 1 { format!("{stem}.{format}") } else { format!("{stem} ({n}).{format}") }))
        .find(|f| !f.exists())
        .ok_or("too many exports")?;
    write_safely(&file, &bytes)?;
    Ok(file)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::checks::Word;

    fn line(role: &str, indent: u8, cont: bool, text: &str) -> Line {
        let words = text.split(' ').map(|t| Word { t: t.into(), ..Word::default() }).collect();
        Line { words, role: role.into(), indent, cont, ..Line::default() }
    }

    #[test]
    fn the_proofreader_can_regroup_lines() {
        let mut lines = vec![line("prose", 0, false, "ஒன்று"), line("prose", 1, false, "இரண்டு"), line("prose", 0, false, "மூன்று"),
            line("verse", 2, false, "நான்கு"), line("verse", 2, false, "ஐந்து")];
        assert_eq!(starts(&lines), [false, true, false, true, false]);
        lines[1].para = Some(false);
        lines[2].para = Some(true);
        lines[4].para = Some(true);
        assert_eq!(starts(&lines), [false, false, true, true, true]);
        assert_eq!(blocks(&lines).len(), 4);
        // prose told to join cannot join a verse
        lines.push(Line { para: Some(false), ..line("prose", 0, false, "ஆறு") });
        assert_eq!(starts(&lines)[5], true);
    }

    #[test]
    fn stanzas_keep_their_lines_and_stand_apart() {
        let dir = std::env::temp_dir().join(format!("nool-stanza-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let lines: Vec<Line> = (1..=9).map(|n| line("prose", 0, false, &format!("அடி {n}"))).collect();
        crate::review::create(&dir, 1, lines).unwrap();
        crate::review::edit(&dir, 1, &crate::review::Edit::Group { lines: (0..8).collect(), keep: true, size: 4 }).unwrap();
        let page = crate::review::read(&dir, 1).unwrap().unwrap();
        let made = blocks(&page.lines);
        let sizes: Vec<usize> = made.iter().map(|b| match b { Block::Lines { lines, .. } => lines.len(), _ => 0 }).collect();
        assert_eq!(sizes, [4, 4, 0], "{made:?}"); // the ninth line stays a paragraph of its own
        assert_eq!(plain("t", "", &made).matches("\n\n").count(), 3);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn lines_become_a_book_and_three_files() {
        let lines = vec![
            line("header", 0, false, "கந்தரலங்காரம் 95"),
            line("heading", 0, false, "99. பிரார்த்தனை"),
            line("verse", 2, false, "காவிக் கமலக்"),
            line("verse", 9, true, "கழலுடன்"),
            line("gloss", 2, false, "(பொ - உ) இறகுகளை உடைய சேர்த்துக்கொள்-"),
            line("footnote", 0, false, "1 தூவி"),
            line("gloss", 0, false, "வாயாக #panic(\"x\") <w:p> & $"),
            line("prose", 3, false, "புதிய பத்தி"),
        ];
        let blocks = blocks(&lines);
        assert_eq!(blocks[1], Block::Lines { quote: false, lines: vec![(0, "காவிக் கமலக் கழலுடன்".into())] });
        let Block::Para { lead, text } = &blocks[2] else { panic!("{blocks:?}") };
        assert!(lead == "(பொ - உ)" && text.contains("சேர்த்துக்கொள்வாயாக"), "{text}");
        assert!(matches!(&blocks[3], Block::Footnote { .. }), "the footnote waits for the paragraph: {blocks:?}");
        assert_eq!(blocks.len(), 5);

        let dir = std::env::temp_dir().join(format!("nool-export-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        review::create(&dir, 1, lines).unwrap();
        let resources = Path::new(env!("CARGO_MANIFEST_DIR")).join("resources");
        for format in ["docx", "txt", "pdf", "pdf"] {
            let file = export(&resources, &dir, "நூல்", 2, 0, format, "a5", "2026-01-01").unwrap();
            assert!(std::fs::metadata(&file).unwrap().len() > 100);
            // kept outside for looking at, when asked
            if let Some(keep) = std::env::var_os("NOOL_KEEP") {
                std::fs::copy(&file, Path::new(&keep).join(file.file_name().unwrap())).unwrap();
            }
        }
        assert_eq!(std::fs::read_dir(dir.join("exports")).unwrap().count(), 4, "nothing is replaced");
        let text = std::fs::read_to_string(dir.join("exports/நூல் 2026-01-01.txt")).unwrap();
        assert!(!text.contains("கந்தரலங்காரம்") && text.contains("Draft") && text.contains("#panic"));
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
