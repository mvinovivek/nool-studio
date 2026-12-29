//! What each line is (verse, commentary, running header, footnote ...), from line positions and Sarvam's markup.
//! Ported from murugavel-ocr/ocr/layout.py; the rules were fitted to one book, so the person can change any of them.
use crate::checks::{core, tidy, Line, Word};
use crate::difflib;
use crate::rules::Rules;
use regex::Regex;
use std::collections::{HashMap, HashSet};
use std::sync::LazyLock;

static TITLE: LazyLock<Regex> = LazyLock::new(|| Regex::new("^\\W{0,2}\\d{1,3}(?:\\s*\\.|-\\d{1,2}\\.?)\\s*[\u{b80}-\u{bff}]").expect("pattern"));
static OPENER: LazyLock<Regex> = LazyLock::new(|| Regex::new("^\\(\\s*((?:அந்|பொ|சு|கு|வி)(?:\\s+உ|\\s*[^\\s\u{b80}-\u{bff}]))").expect("pattern"));
static WORD: LazyLock<Regex> = LazyLock::new(|| Regex::new("[\u{b80}-\u{bff}]{3,}").expect("pattern"));
static BARE_NUMBER: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\W*\d{1,4}\W*$").expect("pattern"));
static ENDS_IN_NUMBER: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\d\W*$").expect("pattern"));
static DASH: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\s*[-–—]").expect("pattern"));
static QUOTE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"^\s*["'‘“]"#).expect("pattern"));
/// A song that has only its number for a title.
static BARE_TITLE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\d{2,4}\.?$").expect("pattern"));
/// A verse number closing a song: "பெருமாளே. (12)".
static CLOSES: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[\u{b80}-\u{bff}]\W*\(\s*\d{1,3}\s*\)\W*$").expect("pattern"));
/// One to four words and nothing else.
static NAME: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^[\u{b80}-\u{bff}]+( [\u{b80}-\u{bff}]+){0,3}$").expect("pattern"));
/// The printer's mark at the foot of every sixteenth page: short title, volume, sheet number.
static SHEET: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\S{2,8}?\s*\(?\s*தொ\W*\d{1,2}\)?\s*\d{1,3}\W*$").expect("pattern"));
static MARKED: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\s*([*+†‡※x]{1,3}|\d{1,2}|O)(\s|$|[^\d.\-])").expect("pattern"));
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
    pub rules: Rules,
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
        let rules = p.rules;
        if let Some(edge) = rules.header {
            for l in p.lines.iter_mut().filter(|l| rules.level(&l.rect) < edge) {
                l.role = if WORD.is_match(&text_of(l)) { "header" } else { "page_number" }.into();
            }
        }
        for l in p.lines.iter_mut().filter(|l| l.rect[1] > 0.6 * height && SHEET.is_match(&text_of(l))) {
            l.role = "noise".into();
        }
        let printed = rules.header.is_some();
        // the topmost line, short and with a page number at one end, is a header however badly it was read
        if let Some(first) = p.lines.first_mut().filter(|l| !printed && l.role.is_empty()).filter(|l| at_top(l, height) && (2..=6).contains(&l.words.len())) {
            let number = |w: Option<&Word>| w.is_some_and(|w| (1..=4).contains(&w.t.len()) && w.t.bytes().all(|b| b.is_ascii_digit()));
            if number(first.words.first()) || number(first.words.last()) {
                first.role = "header".into();
            }
        }
        for l in p.lines.iter_mut().filter(|l| at_top(l, height) && l.role.is_empty()) {
            let s = text_of(l);
            let middle = ((l.rect[0] + l.rect[2]) / 2.0 - width / 2.0).abs() < 0.2 * width;
            if printed && middle && BARE_TITLE.is_match(&s) {
                continue; // below the header line a number is not the page's: see BARE_TITLE
            }
            if !printed && is_header(&s) {
                l.role = "header".into();
            } else if BARE_NUMBER.is_match(&s) && l.rect[2] - l.rect[0] > 0.02 * width {
                l.role = "page_number".into();
            } else if !WORD.is_match(&s) {
                l.role = "noise".into();
            }
        }
    }
}

/// A line of running text: page, line, starts far to the right, ends short of the right margin.
type Placed = (usize, usize, bool, bool);

/// In prose, line after line begins and ends at the same margins. In verse the lines end short, or are set in
/// by turns, whatever the metre.
fn like_verse(pages: &[Page], lines: &[Placed]) -> bool {
    let indent = |l: &Placed| pages[l.0].lines[l.1].indent;
    let block = lines.windows(2).filter(|w| w[0].0 == w[1].0 && !w[0].3 && !w[1].3 && indent(&w[0]) == indent(&w[1])).count();
    lines.len() >= 3 && block * 5 < lines.len()
}

/// Lines of songs that are printed as a numbered title, the verse, and its number in brackets at the end.
/// The pages may begin or end inside a song, because a book is read in parts.
fn songs(pages: &[Page], body: &[Placed], texts: &[String]) -> Vec<bool> {
    let title = |n: usize| pages[body[n].0].lines[body[n].1].role == "heading" && (TITLE.is_match(&texts[n]) || BARE_TITLE.is_match(&texts[n]));
    let mut song = vec![false; body.len()];
    let starts = std::iter::once(0).filter(|_| !body.is_empty() && !title(0)).chain((0..body.len()).filter(|&n| title(n)).map(|n| n + 1));
    for from in starts.collect::<Vec<_>>() {
        // the longest song fits in this many lines; commentary has its own rule below
        let stop = body.len().min(from + 90);
        let to = (from..stop).find(|&m| title(m) || OPENER.is_match(&texts[m]));
        let end = match (from..to.unwrap_or(stop)).find(|&m| CLOSES.is_match(&texts[m])) {
            Some(end) => end + 1,
            None if to.is_none() && stop == body.len() && from > 0 => stop, // it goes on in the next part
            None => continue,
        };
        if like_verse(pages, &body[from..end]) {
            song[from..end].fill(true);
        }
    }
    song
}

/// Begin a new stanza of a song at each wider gap, and at the top of a page if the stanza before it was complete.
/// Where only the last line of a stanza has a refrain at the right margin, the refrain ends the stanza too.
fn stanzas(pages: &mut [Page], body: &[Placed], song: &[bool]) {
    let level = |pages: &[Page], n: usize| pages[body[n].0].rules.level(&pages[body[n].0].lines[body[n].1].rect);
    let mut n = 0;
    while n < body.len() {
        if !song[n] {
            n += 1;
            continue;
        }
        let end = (n..body.len()).find(|&m| !song[m]).unwrap_or(body.len());
        // a long opening line may reach the margin too, but the line after it is set further in
        let indent = |pages: &[Page], m: usize| pages[body[m].0].lines[body[m].1].indent;
        let refrains = body[n..end].iter().filter(|b| !b.3).count() * 5 <= (end - n) * 3;
        let gap = |pages: &[Page], m: usize| (body[m].0 == body[m - 1].0).then(|| level(pages, m) - level(pages, m - 1));
        let gaps: Vec<f32> = (n + 1..end).filter_map(|m| gap(pages, m)).filter(|&g| g > 1.0).collect();
        if !gaps.is_empty() {
            let usual = percentile(gaps, |k| k / 4);
            for m in n + 1..end {
                let ended = !body[m - 1].3; // its last line reached the right margin
                if gap(pages, m).map_or(ended, |g| g > 1.25 * usual) || (refrains && ended && !body[m].2 && indent(pages, m) <= indent(pages, m - 1)) {
                    let l = &mut pages[body[m].0].lines[body[m].1];
                    (l.para, l.cont) = (Some(true), false);
                }
            }
        }
        if n == 0 && song[0] {
            // the part begins inside a song: with a whole stanza, unless the first is shorter than the next
            let begins: Vec<usize> = (1..end).filter(|&m| pages[body[m].0].lines[body[m].1].para == Some(true)).chain([end]).collect();
            if begins.len() > 1 && begins[0] >= begins[1] - begins[0] {
                pages[body[0].0].lines[body[0].1].para = Some(true);
            }
        }
        n = end;
    }
}

/// Which lines below the footnote line begin a note, and which carry one on.
fn join_notes(p: &mut Page) {
    let rules = p.rules;
    let at: Vec<usize> = (0..p.lines.len()).filter(|&i| p.lines[i].role == "footnote").collect();
    if at.is_empty() || rules.notes.is_none() {
        return;
    }
    let edges = |l: &Line| (l.rect[0] - rules.drift(&l.rect), l.rect[2] - rules.drift(&l.rect), rules.height(&l.rect));
    let left = at.iter().map(|&i| edges(&p.lines[i]).0).fold(f32::MAX, f32::min);
    let right = at.iter().map(|&i| edges(&p.lines[i]).1).fold(f32::MIN, f32::max);
    let mut full = false; // the line above ran to the right margin, so it goes on
    for (n, &i) in at.iter().enumerate() {
        let (x0, x1, height) = edges(&p.lines[i]);
        // only a page with marks in the margin has lines set in from it
        p.lines[i].para = Some(!full || (n > 0 && x0 - left < 0.6 * height && MARKED.is_match(&text_of(&p.lines[i]))));
        full = x1 > right - 1.5 * height;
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
    let mut body: Vec<Placed> = Vec::new();
    for (pi, p) in pages.iter_mut().enumerate() {
        let free: Vec<usize> = (0..p.lines.len()).filter(|&i| p.lines[i].role.is_empty()).collect();
        if free.is_empty() {
            continue;
        }
        let heads: Vec<String> = HEADS.captures_iter(&p.markdown).map(|c| core(&tidy(&c[1]))).filter(|h| !h.is_empty()).collect();
        let notes: Vec<String> = NOTES.captures_iter(&p.markdown).map(|c| core(&tidy(&c[1]))).filter(|n| n.chars().count() >= 6).collect();
        let rules = p.rules;
        // margins and line height are those of the main text, unless the page is all footnotes
        let main: Vec<usize> = free.iter().copied().filter(|&i| !rules.in_notes(&p.lines[i].rect)).collect();
        let main = if main.is_empty() { &free } else { &main };
        let left = percentile(main.iter().map(|&i| p.lines[i].rect[0] - rules.drift(&p.lines[i].rect)).collect(), |n| n / 5);
        let right = percentile(main.iter().map(|&i| p.lines[i].rect[2] - rules.drift(&p.lines[i].rect)).collect(), |n| n * 4 / 5);
        let mut heights: Vec<f32> = main.iter().map(|&i| rules.height(&p.lines[i].rect)).collect();
        heights.sort_by(f32::total_cmp);
        let n = heights.len();
        let em = ((heights[n / 2] + heights[(n - 1) / 2]) / 2.0).max(1.0);
        let width = (right - left).max(1.0);
        let mut in_notes = false;
        for i in free {
            let l = &mut p.lines[i];
            let s = text_of(l);
            let k = core(&s);
            let (x0, x1) = (l.rect[0] - rules.drift(&l.rect), l.rect[2] - rules.drift(&l.rect));
            l.indent = ((x0 - left) / em).round_ties_even().clamp(0.0, 40.0) as u8;
            let far = x0 - left > 0.4 * width;
            let short = x1 < right - 1.5 * em;
            let centred = ((x0 + x1) / 2.0 - (left + right) / 2.0).abs() < 0.08 * width && x1 - x0 < 0.75 * width;
            if rules.in_notes(&l.rect) || l.rect[1] > 0.6 * p.height && notes.iter().any(|n| like(&head(&k, 25), &head(n, 25)) > 0.8) {
                in_notes = true;
            }
            if in_notes {
                l.role = "footnote".into();
                continue;
            }
            if !WORD.is_match(&s) && ((centred && ["", "0", "O", "o"].contains(&k.as_str())) || rules.height(&l.rect) < 0.25 * em) {
                l.role = "noise".into(); // the ornament that closes a song, or a speck
                continue;
            }
            // a bare number is a title only in a book whose pages are laid out this way, not in an index
            if centred && rules.header.is_some() && BARE_TITLE.is_match(&s) {
                l.role = "heading".into();
            }
            if heads.iter().any(|h| like(&k, h) > 0.8) || (TITLE.is_match(&s) && centred && !ENDS_IN_NUMBER.is_match(&s)) {
                l.role = "heading".into();
            }
            body.push((pi, i, far, short));
        }
        join_notes(p);
    }

    let texts: Vec<String> = body.iter().map(|&(p, i, ..)| text_of(&pages[p].lines[i])).collect();
    let song = songs(pages, &body, &texts);
    let (mut mode, mut verse_left) = ("prose", 0u32);
    for n in 0..body.len() {
        let (pi, li, far, short) = body[n];
        let s = &texts[n];
        if pages[pi].lines[li].role != "heading" && song[n] {
            let cont = far && n > 0 && song[n - 1];
            let l = &mut pages[pi].lines[li];
            (l.role, l.cont) = ("verse".into(), cont);
            mode = "prose";
            continue;
        }
        // the name of a temple: a short line on its own above "(where it is)", or below the end of a song
        let below = body.get(n + 1).is_some_and(|b| b.0 == pi) && texts[n + 1].starts_with('(');
        if (below || (n > 0 && CLOSES.is_match(&texts[n - 1]) && song[n - 1]))
            && pages[pi].lines[li].indent >= 3 && short && NAME.is_match(s)
        {
            pages[pi].lines[li].role = "heading".into();
            mode = "prose";
            continue;
        }
        let opener = OPENER.captures(s).map(|c| c[1].starts_with("அந்"));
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
            mode = if opener { "anvaya" } else { "prose" };
            if opener { "anvaya" } else { "gloss" }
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
    stanzas(pages, &body, &song);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_opens_a_commentary_and_what_is_a_printers_mark() {
        assert!(["(அந்) கூவி", "(அந்.) கூவி", "(பொ - உ) இறகு", "(சு உ) முருகன்"].iter().all(|s| OPENER.is_match(s)));
        assert!(!["(அந்தமும் இலாத) முடிவு", "(விரக அன்புடன்) காம", "(குதிகொண்டவே) உள்ளம்"].iter().any(|s| OPENER.is_match(s)));
        assert!(["திருப்.(தொ.4) 26", "திருப்.தொ.4) 17"].iter().all(|s| SHEET.is_match(s)));
        assert!(!SHEET.is_match("திருத்தொண்டர் புராணம் 26"));
    }

    /// A book is read a few pages at a time, and a song may cross from one part to the next.
    #[test]
    fn a_song_cut_by_the_end_of_a_part() {
        let at = |x0: f32, x1: f32, y: f32, text: &str| Line { rect: [x0, y, x1, y + 80.0], ..line(y, text) };
        let page = |lines| vec![Page { number: 1, width: 2400.0, height: 3800.0, markdown: String::new(),
            rules: Rules { header: Some(200.0), ..Rules::default() }, lines }];
        let stanzas = |y: f32, end: &str| (0..4).flat_map(|n| {
            let y = y + n as f32 * 220.0;
            [at(400.0, 1600.0, y, "இரத மாத தேனூற"), at(580.0, 2220.0, y + 90.0, if n == 3 { end } else { "லாத முலைமீதே-" })]
        }).collect::<Vec<_>>();
        let mut first = page([vec![at(900.0, 1700.0, 300.0, "769. மாயை கழல")], stanzas(450.0, "லாத கரையேற-")].concat());
        annotate(&mut first);
        assert!(first[0].lines[1..].iter().all(|l| l.role == "verse"), "{:?}", first[0].lines);
        let prose = |y: f32| (0..6).map(|n| at(220.0, 2160.0, y + n as f32 * 90.0, "சுவை நிரம்பிய தேன் போல ஊறும் வாயிதழ்")).collect::<Vec<_>>();
        let mut second = page([stanzas(300.0, "லாத பெருமாளே. (2)"), prose(1400.0)].concat());
        annotate(&mut second);
        let verse = second[0].lines.iter().filter(|l| l.role == "verse").count();
        assert_eq!((verse, second[0].lines[0].para), (8, Some(true)), "{:?}", second[0].lines);
        // a numbered chapter of prose is not a song, even if a paragraph ends in a number
        let mut chapter = page([vec![at(900.0, 1500.0, 300.0, "5. முன்னுரை")], prose(450.0), vec![at(220.0, 900.0, 1000.0, "என்பர். (3)")]].concat());
        annotate(&mut chapter);
        assert!(chapter[0].lines[1..].iter().all(|l| l.role == "prose"), "{:?}", chapter[0].lines);
    }

    /// Lines evenly spaced: only the refrains show where stanzas end. The title is a bare number.
    #[test]
    fn stanzas_without_wider_gaps() {
        let at = |x0: f32, x1: f32, y: f32, text: &str| Line { rect: [x0, y, x1, y + 80.0], ..line(y, text) };
        let mut lines = vec![at(1240.0, 1380.0, 300.0, "783")];
        for n in 0..4 {
            lines.push(at(400.0, 1600.0, 400.0 + n as f32 * 180.0, "இரத மாத தேனூற"));
            lines.push(at(580.0, 2220.0, 490.0 + n as f32 * 180.0, if n == 3 { "லாத பெருமாளே. (1)" } else { "லாத முலைமீதே-" }));
        }
        let mut pages = vec![Page { number: 1, width: 2400.0, height: 3800.0, markdown: String::new(),
            rules: Rules { header: Some(200.0), ..Rules::default() }, lines }];
        annotate(&mut pages);
        let made = crate::export::blocks(&pages[0].lines);
        assert!(matches!(&made[0], crate::export::Block::Heading { text } if text == "783"), "{made:?}");
        assert!(made.len() == 5 && made[1..].iter().all(|b| matches!(b, crate::export::Block::Lines { lines, .. } if lines.len() == 2)), "{made:?}");
    }

    /// A page as in the Thiruppugazh with commentary: temple, title, verse with refrains, footnotes, printer's mark.
    #[test]
    fn a_song_with_footnotes() {
        let at = |x0: f32, x1: f32, y: f32, text: &str| Line { rect: [x0, y, x1, y + 80.0], ..line(y, text) };
        let mut pages = vec![Page { number: 1, width: 2400.0, height: 3800.0, markdown: String::new(),
            rules: Rules { slope: 0.0, header: Some(200.0), notes: Some(3000.0) },
            lines: vec![
                at(800.0, 2150.0, 90.0, "திருப்புகழ் தொகுதி-4 401"),
                at(870.0, 1510.0, 300.0, "சிக்கல்"),
                at(370.0, 2160.0, 480.0, "(ரெயில்வே ஸ்டேஷன். நாகப்பட்டினத்துக்கு மேற்கு"),
                at(230.0, 800.0, 570.0, "3 மைல்.)"),
                at(800.0, 1580.0, 700.0, "830. அருள்பெற"),
                at(310.0, 1250.0, 830.0, "தன்ன தத்த தனத்த"),
                at(310.0, 2160.0, 920.0, "தன்ன தத்த தானன தனதான"),
                at(310.0, 1650.0, 1050.0, "கன்ன லொத்த மொழிச்சொல்"),
                at(490.0, 1580.0, 1140.0, "கண்வெ ருட்டி விழித்த"),
                at(1720.0, 2140.0, 1230.0, "இதமாகக்-"),
                at(400.0, 1600.0, 1360.0, "செம்ம னத்தர் மிகுத்த"),
                at(490.0, 2160.0, 1450.0, "செல்வ சிக்கல் பெருமாளே. (1)"),
                at(900.0, 1480.0, 1600.0, "சிக்கல்"),
                at(370.0, 2160.0, 1750.0, "(விரக அன்புடன்) காமத்தைக்"),
                at(230.0, 2160.0, 3100.0, "* இந்த்ர தந்த்ரம்"),
                at(310.0, 700.0, 3170.0, "தந்திரம்"),
                at(230.0, 1800.0, 3240.0, "+ பல மனதியர்"),
                at(230.0, 680.0, 3550.0, "திருப்.(தொ.4) 26"),
            ] }];
        annotate(&mut pages);
        let roles: Vec<&str> = pages[0].lines.iter().map(|l| l.role.as_str()).collect();
        assert_eq!(roles, ["header", "heading", "prose", "prose", "heading", "verse", "verse", "verse", "verse", "verse", "verse", "verse",
            "heading", "prose", "footnote", "footnote", "footnote", "noise"]);
        let made = crate::export::blocks(&pages[0].lines);
        let kinds: Vec<usize> = made.iter().filter_map(|b| match b { crate::export::Block::Lines { lines, .. } => Some(lines.len()), _ => None }).collect();
        assert_eq!(kinds, [2, 2, 2], "three stanzas, the refrain joined to its line: {made:?}");
        let notes: Vec<&String> = made.iter().filter_map(|b| match b { crate::export::Block::Footnote { text } => Some(text), _ => None }).collect();
        assert_eq!(notes, ["* இந்த்ர தந்த்ரம் தந்திரம்", "+ பல மனதியர்"]);
    }

    fn line(y: f32, text: &str) -> Line {
        let words = text.split(' ').map(|t| Word { t: t.into(), ..Word::default() }).collect();
        Line { rect: [100.0, y, 900.0, y + 30.0], words, ..Line::default() }
    }

    #[test]
    fn headers_in_a_short_part() {
        let page = |number, top: &str| Page { number, width: 1000.0, height: 1400.0, markdown: String::new(), rules: Rules::default(),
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
