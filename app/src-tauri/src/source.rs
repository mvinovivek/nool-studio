//! A project made from text the person already has (Google Docs OCR, a Word file, typed text).
//! With the scan as well, each page's text is found inside theirs; without it the text is cut into pages.
use crate::checks::{self, core, sarvam_words, Line, Seen, Word};
use crate::difflib;
use crate::lexicon::{is_tamil, tamil_runs, Lexicon, OTTRU};
use std::collections::HashMap;
use std::io::Read;
use std::path::Path;

/// Lines in one "page" when there is no scan to say where pages fall.
const LINES_A_PAGE: usize = 35;
const GRAM: usize = 8;

/// The paragraphs of a .docx, one per line; page breaks become form feeds.
fn docx_text(path: &Path) -> Result<String, String> {
    let fail = |e: &dyn std::fmt::Display| format!("cannot read the Word file: {e}");
    let mut zip = zip::ZipArchive::new(std::fs::File::open(path).map_err(|e| fail(&e))?).map_err(|e| fail(&e))?;
    let mut xml = String::new();
    zip.by_name("word/document.xml").map_err(|e| fail(&e))?.take(50_000_000).read_to_string(&mut xml).map_err(|e| fail(&e))?;
    Ok(xml_text(&xml))
}

fn xml_text(xml: &str) -> String {
    let mut out = String::new();
    let mut inside = false; // within <w:t>
    for (i, part) in xml.split('<').enumerate() {
        let (tag, after) = if i == 0 { ("", part) } else { part.split_once('>').unwrap_or((part, "")) };
        let name = tag.split([' ', '/']).find(|s| !s.is_empty()).unwrap_or("");
        match name {
            "w:t" => inside = !tag.starts_with('/') && !tag.ends_with('/'),
            "w:p" if tag.starts_with('/') || tag.ends_with('/') => out.push('\n'),
            "w:tab" => out.push(' '),
            "w:br" if tag.contains("w:type=\"page\"") => out.push('\u{c}'),
            "w:br" => out.push('\n'),
            _ => {}
        }
        if inside {
            out.push_str(&after.replace("&lt;", "<").replace("&gt;", ">").replace("&quot;", "\"").replace("&apos;", "'").replace("&amp;", "&"));
        }
    }
    out
}

/// Text from a .docx or a plain text file.
pub fn read_file(path: &Path) -> Result<String, String> {
    if path.extension().is_some_and(|x| x.eq_ignore_ascii_case("docx")) {
        return docx_text(path);
    }
    let bytes = std::fs::read(path).map_err(|e| format!("cannot read the text file: {e}"))?;
    String::from_utf8(bytes).map_err(|_| "this text file is not in UTF-8; save it again as UTF-8".into())
}

pub fn has_tamil(text: &str) -> bool {
    text.chars().any(is_tamil)
}

/// Cut text into pages: at page breaks, and every few dozen lines.
pub fn cut(text: &str) -> Vec<String> {
    let mut pages = Vec::new();
    for block in text.replace("\r\n", "\n").split('\u{c}') {
        let lines: Vec<&str> = block.trim_matches('\n').split('\n').collect();
        for chunk in lines.chunks(LINES_A_PAGE) {
            if chunk.iter().any(|l| !l.trim().is_empty()) {
                pages.push(chunk.join("\n"));
            }
        }
    }
    pages
}

/// Without a scan there is one reading only: flag what the dictionaries do not accept, and sandhi.
pub fn check_text(lex: &Lexicon, page: &str) -> Vec<Line> {
    let mut lines: Vec<Line> = Vec::new();
    let mut blank = false;
    for raw in page.lines() {
        let words: Vec<String> = checks::tidy(raw).split_whitespace().map(String::from).collect();
        if words.is_empty() {
            blank = true;
            continue;
        }
        let y = lines.len() as f32 * 10.0;
        lines.push(Line {
            rect: [0.0, y, 100.0, y + 9.0],
            words: words.into_iter().map(|t| Word { t, ..Word::default() }).collect(),
            role: String::new(),
            indent: if blank { 2 } else { 0 }, // a blank line starts a new paragraph
            cont: false,
            para: None,
        });
        blank = false;
    }
    let texts: Vec<String> = lines.iter().flat_map(|l| l.words.iter().map(|w| w.t.clone())).collect();
    let mut at = 0;
    for word in lines.iter_mut().flat_map(|l| l.words.iter_mut()) {
        let next = texts.get(at + 1).and_then(|t| t.chars().next());
        at += 1;
        if word.t.chars().any(|c| c.is_alphabetic() && !is_tamil(c) && !c.is_ascii()) {
            checks::flag(word, 3, "letters from another script", None);
        }
        let printed = word.t.clone();
        let runs = tamil_runs(&printed);
        if runs.iter().any(|t| !lex.valid(t)) {
            checks::flag(word, 2, "not a word the app knows", None);
        }
        if let (Some(last), Some(first)) = (runs.last(), next.filter(|&c| is_tamil(c))) {
            if OTTRU.iter().any(|o| last.ends_with(o)) && word.t.ends_with(last) && last.chars().rev().nth(1) != Some(first) {
                checks::flag(word, 2, "the joining consonant does not match the next word", None);
            }
        }
    }
    lines
}

/// The whole text as words, with an index to find a page in it quickly.
pub struct Index {
    words: Vec<String>,
    /// Letters of all words run together, and which word each belongs to.
    letters: Vec<char>,
    owner: Vec<usize>,
    /// Places in `letters` where a line of the text starts, and the end.
    breaks: Vec<usize>,
    grams: HashMap<Vec<char>, Vec<usize>>,
}

impl Index {
    pub fn new(text: &str) -> Index {
        let (mut words, mut letters, mut owner, mut breaks) = (Vec::new(), Vec::new(), Vec::new(), vec![0]);
        for line in text.lines() {
            for w in sarvam_words(line) {
                for c in core(&w).chars() {
                    letters.push(c);
                    owner.push(words.len());
                }
                words.push(w);
            }
            if breaks.last() != Some(&letters.len()) {
                breaks.push(letters.len());
            }
        }
        let mut grams: HashMap<Vec<char>, Vec<usize>> = HashMap::new();
        for (at, gram) in letters.windows(GRAM).enumerate() {
            grams.entry(gram.to_vec()).or_default().push(at);
        }
        Index { words, letters, owner, breaks, grams }
    }

    /// The part of the text that a page, as PaddleOCR read it, corresponds to.
    pub fn find(&self, seen: &[Seen]) -> Option<String> {
        let mut order: Vec<&Seen> = seen.iter().collect();
        order.sort_by(|a, b| a.rect[1].total_cmp(&b.rect[1]));
        let page: Vec<char> = order.iter().flat_map(|l| core(&l.t).chars().collect::<Vec<_>>()).collect();
        // (offset in page, place in text) of passages the two share and that are not common phrases
        let hits: Vec<(usize, usize)> = page.windows(GRAM).enumerate()
            .filter_map(|(o, g)| self.grams.get(g).filter(|p| p.len() <= 3).map(|p| (o, p)))
            .flat_map(|(o, p)| p.iter().map(move |&at| (o, at)))
            .collect();
        let mut starts: Vec<i64> = hits.iter().map(|&(o, at)| at as i64 - o as i64).collect();
        starts.sort_unstable();
        let middle = *starts.get(starts.len() / 2)?;
        let reach = (page.len() as i64 / 4).max(100);
        let near: Vec<(usize, usize)> = hits.into_iter().filter(|&(o, at)| (at as i64 - o as i64 - middle).abs() <= reach).collect();
        if near.len() < 10 {
            return None;
        }
        // line the page up, letter by letter, with the stretch of text around where it seems to be
        let lo = (middle - reach).max(0) as usize;
        let hi = ((middle + page.len() as i64 + reach).max(0) as usize).min(self.letters.len());
        if hi <= lo {
            return None;
        }
        let blocks: Vec<_> = difflib::matching_blocks(&page, &self.letters[lo..hi]).into_iter().filter(|b| b.2 >= 6).collect();
        let (first, last) = (blocks.first()?, blocks.last()?);
        let from = (lo + first.1).saturating_sub(first.0);
        let to = (lo + last.1 + page.len() - last.0).min(self.letters.len());
        // a page begins and ends where a line does
        let nearest = |at: usize| self.breaks.iter().copied().min_by_key(|&b| b.abs_diff(at)).unwrap_or(at);
        let (from, to) = (nearest(from), nearest(to));
        if to <= from {
            return None;
        }
        let (a, b) = (self.owner[from], self.owner[to - 1]);
        Some(self.words[a..=b].join(" "))
    }
}

/// Nothing of the person's text fits this page: show what the app itself read, all of it in doubt.
pub fn own_reading(seen: &[Seen]) -> Vec<Line> {
    seen.iter().map(|s| {
        let mut words: Vec<Word> = s.t.split_whitespace().map(|t| Word { t: checks::tidy(t), ..Word::default() }).collect();
        for w in &mut words {
            checks::flag(w, 3, "this page was not found in your text; this is the app's own weaker reading", None);
        }
        Line { rect: s.rect, words, ..Line::default() }
    }).filter(|l| !l.words.is_empty()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_from_word_and_pages() {
        let xml = "<w:body><w:p><w:r><w:t>அ &amp;</w:t></w:r><w:r><w:tab/><w:t xml:space=\"preserve\"> ஆ</w:t></w:r></w:p><w:p/><w:p><w:br w:type=\"page\"/><w:r><w:t>இ</w:t></w:r></w:p></w:body>";
        assert_eq!(xml_text(xml), "அ &  ஆ\n\n\u{c}இ\n");
        assert_eq!(cut(&xml_text(xml)).len(), 2);
        assert_eq!(cut(&"அ\n".repeat(80)).len(), 3);
        assert!(cut("\n\n").is_empty());
    }
}
