//! What each line is (verse, commentary, running header, footnote ...), from line positions and Sarvam's markup.
//! Ported from murugavel-ocr/ocr/layout.py; the rules were fitted to one book, so the person can change any of them.
use crate::checks::{core, tidy, Line, Word};
use crate::difflib;
use regex::Regex;
use std::collections::{HashMap, HashSet};
use std::sync::LazyLock;

static TITLE: LazyLock<Regex> = LazyLock::new(|| Regex::new("^\\W{0,2}\\d{1,3}\\s*\\.\\s*[\u{b80}-\u{bff}]").expect("pattern"));
static OPENER: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\(\s*(அந்|பொ|சு|கு|வி)").expect("pattern"));
static WORD: LazyLock<Regex> = LazyLock::new(|| Regex::new("[\u{b80}-\u{bff}]{3,}").expect("pattern"));
static BARE_NUMBER: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\W*\d{1,4}\W*$").expect("pattern"));
static ENDS_IN_NUMBER: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\d\W*$").expect("pattern"));
static DASH: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\s*[-–—]").expect("pattern"));
static QUOTE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"^\s*["'‘“]"#).expect("pattern"));
static HEADS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?m)^#+\s*(.+)$").expect("pattern"));
static NOTES: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?m)^\[\^\d+\]:\s*(.+)$").expect("pattern"));

/// Running headers, page numbers and specks: left out of the finished book.
pub const FURNITURE: [&str; 3] = ["header", "page_number", "noise"];

pub struct Page {
    pub number: u32,
    pub width: f32,
    pub height: f32,
    pub markdown: String,
    pub lines: Vec<Line>,
}

fn text_of(l: &Line) -> String {
    l.words.iter().map(|w| w.t.as_str()).collect::<Vec<_>>().join(" ")
}

fn like(a: &str, b: &str) -> f64 {
    difflib::ratio(&a.chars().collect::<Vec<_>>(), &b.chars().collect::<Vec<_>>())
}

fn head(s: &str, n: usize) -> String {
    s.chars().take(n).collect()
}

/// Running headers and page numbers. Headers are words that recur at the top of several pages.
fn furniture(pages: &mut [Page]) {
    let at_top = |l: &Line, height: f32| l.rect[3] < 0.13 * height;
    let mut seen: HashMap<String, usize> = HashMap::new();
    for p in pages.iter() {
        let words: HashSet<String> = p.lines.iter().filter(|l| at_top(l, p.height))
            .flat_map(|l| WORD.find_iter(&text_of(l)).map(|m| m.as_str().to_string()).collect::<Vec<_>>())
            .collect();
        for w in words {
            *seen.entry(w).or_default() += 1;
        }
    }
    // left and right pages have different headers, so in a short run each shows only about half the time
    let need = if pages.len() < 8 { 2 } else { 3 };
    let vocab: Vec<String> = if pages.len() > 1 { seen.into_iter().filter(|x| x.1 >= need).map(|x| x.0).collect() } else { Vec::new() };
    let is_header = |s: &str| {
        let words: Vec<&str> = WORD.find_iter(s).map(|m| m.as_str()).collect();
        !words.is_empty() && words.iter().filter(|t| vocab.iter().any(|v| like(t, v) >= 0.8)).count() * 2 >= words.len()
    };
    for p in pages.iter_mut() {
        let (width, height) = (p.width, p.height);
        // the topmost line, short and with a page number at one end, is a header however badly it was read
        if let Some(first) = p.lines.first_mut().filter(|l| at_top(l, height) && (2..=6).contains(&l.words.len())) {
            let number = |w: Option<&Word>| w.is_some_and(|w| (1..=4).contains(&w.t.len()) && w.t.bytes().all(|b| b.is_ascii_digit()));
            if number(first.words.first()) || number(first.words.last()) {
                first.role = "header".into();
            }
        }
        for l in p.lines.iter_mut().filter(|l| at_top(l, height) && l.role.is_empty()) {
            let s = text_of(l);
            if is_header(&s) {
                l.role = "header".into();
            } else if BARE_NUMBER.is_match(&s) && l.rect[2] - l.rect[0] > 0.02 * width {
                l.role = "page_number".into();
            } else if !WORD.is_match(&s) {
                l.role = "noise".into();
            }
        }
    }
}

fn percentile(mut values: Vec<f32>, index: impl Fn(usize) -> usize) -> f32 {
    values.sort_by(f32::total_cmp);
    values[index(values.len()).min(values.len() - 1)]
}

/// Set role, indent and "continues the line above" on every line. Give the pages in book order.
pub fn annotate(pages: &mut [Page]) {
    for p in pages.iter_mut() {
        for l in &mut p.lines {
            l.role.clear();
            l.indent = 0;
            l.cont = false;
        }
    }
    furniture(pages);

    // (page, line) of every line of running text, with whether it starts far right and whether it ends short
    let mut body: Vec<(usize, usize, bool, bool)> = Vec::new();
    for (pi, p) in pages.iter_mut().enumerate() {
        let free: Vec<usize> = (0..p.lines.len()).filter(|&i| p.lines[i].role.is_empty()).collect();
        if free.is_empty() {
            continue;
        }
        let heads: Vec<String> = HEADS.captures_iter(&p.markdown).map(|c| core(&tidy(&c[1]))).filter(|h| !h.is_empty()).collect();
        let notes: Vec<String> = NOTES.captures_iter(&p.markdown).map(|c| core(&tidy(&c[1]))).filter(|n| n.chars().count() >= 6).collect();
        let left = percentile(free.iter().map(|&i| p.lines[i].rect[0]).collect(), |n| n / 5);
        let right = percentile(free.iter().map(|&i| p.lines[i].rect[2]).collect(), |n| n * 4 / 5);
        let mut heights: Vec<f32> = free.iter().map(|&i| p.lines[i].rect[3] - p.lines[i].rect[1]).collect();
        heights.sort_by(f32::total_cmp);
        let n = heights.len();
        let em = ((heights[n / 2] + heights[(n - 1) / 2]) / 2.0).max(1.0);
        let width = (right - left).max(1.0);
        let mut in_notes = false;
        for i in free {
            let l = &mut p.lines[i];
            let s = text_of(l);
            let k = core(&s);
            let (x0, x1) = (l.rect[0], l.rect[2]);
            l.indent = ((x0 - left) / em).round_ties_even().clamp(0.0, 40.0) as u8;
            let far = x0 - left > 0.4 * width;
            let short = x1 < right - 1.5 * em;
            let centred = ((x0 + x1) / 2.0 - (left + right) / 2.0).abs() < 0.08 * width && x1 - x0 < 0.75 * width;
            if l.rect[1] > 0.6 * p.height && notes.iter().any(|n| like(&head(&k, 25), &head(n, 25)) > 0.8) {
                in_notes = true;
            }
            if in_notes {
                l.role = "footnote".into();
                continue;
            }
            if heads.iter().any(|h| like(&k, h) > 0.8) || (TITLE.is_match(&s) && centred && !ENDS_IN_NUMBER.is_match(&s)) {
                l.role = "heading".into();
            }
            body.push((pi, i, far, short));
        }
    }

    let texts: Vec<String> = body.iter().map(|&(p, i, ..)| text_of(&pages[p].lines[i])).collect();
    let (mut mode, mut verse_left) = ("prose", 0u32);
    for n in 0..body.len() {
        let (pi, li, far, short) = body[n];
        let s = &texts[n];
        let opener = OPENER.captures(s).map(|c| c[1].to_string());
        if pages[pi].lines[li].role == "heading" {
            mode = "prose";
            if TITLE.is_match(s) {
                // a numbered title is a stanza only if a commentary section follows
                for (later, &(p, i, ..)) in body.iter().enumerate().skip(n + 1).take(16) {
                    if OPENER.is_match(&texts[later]) {
                        (mode, verse_left) = ("verse", 16);
                        break;
                    }
                    if pages[p].lines[i].role == "heading" {
                        break;
                    }
                }
            }
            continue;
        }
        let indent = pages[pi].lines[li].indent;
        let role = if let Some(opener) = opener {
            mode = if opener == "அந்" { "anvaya" } else { "prose" };
            if opener == "அந்" { "anvaya" } else { "gloss" }
        } else if far && !short && DASH.is_match(s) {
            mode = "prose";
            "source"
        } else if mode == "verse" && verse_left > 0 {
            verse_left -= 1;
            "verse"
        } else if mode == "anvaya" {
            "anvaya"
        } else if indent >= 2
            && (mode == "quote"
                || (QUOTE.is_match(s) && n + 1 < body.len() && pages[body[n + 1].0].lines[body[n + 1].1].indent >= 2))
        {
            mode = "quote";
            "quote"
        } else {
            mode = "prose";
            "prose"
        };
        let cont = matches!(role, "verse" | "quote") && far && n > 0 && pages[body[n - 1].0].lines[body[n - 1].1].role == role;
        let l = &mut pages[pi].lines[li];
        l.role = role.into();
        l.cont = cont;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(y: f32, text: &str) -> Line {
        let words = text.split(' ').map(|t| Word { t: t.into(), ..Word::default() }).collect();
        Line { rect: [100.0, y, 900.0, y + 30.0], words, ..Line::default() }
    }

    #[test]
    fn headers_in_a_short_part() {
        let page = |number, top: &str| Page { number, width: 1000.0, height: 1400.0, markdown: String::new(),
            lines: vec![line(50.0, top), line(300.0, "பள்ளி கொண்டிருந்த திருமாலும்")] };
        let mut pages = vec![page(1, "கந்த லண்ம் 95"), page(2, "96 முருகவேள் திருமுறை"), page(3, "கந்தரலங்காரம்"), page(4, "99. பிரார்த்தனை")];
        pages.push(page(5, "கந்தரலங்காரம்"));
        annotate(&mut pages);
        let roles: Vec<&str> = pages.iter().map(|p| p.lines[0].role.as_str()).collect();
        assert_eq!(&roles[..3], ["header", "header", "header"]);
        assert_ne!(roles[3], "header", "a numbered title is not a header");
        assert!(pages.iter().all(|p| p.lines[1].role == "prose"));
    }
}
