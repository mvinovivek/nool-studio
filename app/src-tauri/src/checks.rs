//! Flag doubtful words: Sarvam's text is the base, PaddleOCR gives the line boxes and a second reading.
//! Ported from murugavel-ocr/ocr/hybrid.py and common.py (the variant with one second reading).
use crate::difflib::{self, Tag};
use crate::lexicon::{graphemes, is_tamil, norm, tamil_runs, Lexicon, OTTRU};
use crate::rules::Rules;
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::sync::LazyLock;

/// One line or fragment as PaddleOCR saw it. Boxes are [left, top, right, bottom] in page-image pixels.
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Seen {
    #[serde(rename = "box")]
    pub rect: [f32; 4],
    pub t: String,
    pub conf: f32,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct Word {
    pub t: String,
    /// 0 no doubt, up to 3 strongest.
    #[serde(default)]
    pub level: u8,
    #[serde(default)]
    pub why: Vec<String>,
    #[serde(default)]
    pub suggest: Vec<String>,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct Line {
    #[serde(rename = "box")]
    pub rect: [f32; 4],
    pub words: Vec<Word>,
    /// prose, verse, gloss, heading, header ... (see layout.rs). Empty means prose.
    #[serde(default)]
    pub role: String,
    /// How far in from the left margin, in line heights.
    #[serde(default)]
    pub indent: u8,
    /// The end of the line above, printed on a line of its own.
    #[serde(default)]
    pub cont: bool,
    /// The proofreader's choice: does a new paragraph or stanza start here? None leaves it to the layout rules.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub para: Option<bool>,
}

static BROKEN: LazyLock<Regex> = LazyLock::new(|| {
    // a vowel sign with no consonant before it, or two signs in a row
    Regex::new("(^|[^\u{b95}-\u{bb9}\u{bbe}-\u{bcd}\u{bd7}])[\u{bbe}-\u{bcd}\u{bd7}]|[\u{bbe}-\u{bc2}\u{bcd}][\u{bbe}-\u{bcd}\u{bd7}]")
        .expect("pattern")
});
static FOOTNOTE: LazyLock<fancy_regex::Regex> = LazyLock::new(|| {
    fancy_regex::Regex::new(r#"(?m)^\[\^(\d+)\]:(?!\s*['"‘“]?[\d¹²³⁴⁵⁶⁷⁸⁹])\s*"#).expect("pattern")
});
/// Bold text. A `**` that nothing closes is a footnote mark printed in the book.
static BOLD: LazyLock<fancy_regex::Regex> = LazyLock::new(|| {
    fancy_regex::Regex::new(r#"\*\*([^\s*](?:(?:[^*\n]|\n(?!\s*\n))*[^\s*(\['"‘“-])?)\*\*"#).expect("pattern")
});
static MARKUP: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?m)\[\^\d+\]:?|!\[[^\]]*\]\([^)]*\)|<[^>]+>|^\s*#+|^\s*>|\|[-: |]*\||\|").expect("pattern")
});
static TAG: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"</?[a-z][^>]*>").expect("pattern"));
static HEADING: LazyLock<Regex> = LazyLock::new(|| Regex::new("^\\d{1,3}\\s*\\.\\s*[\u{b80}-\u{bff}]").expect("pattern"));
static GLOSS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\(\s*பொ").expect("pattern"));

/// Same letters, one spelling: ெள typed for ௌ, and dashes read as symbols.
pub fn tidy(s: &str) -> String {
    let chars: Vec<char> = norm(s).chars().collect();
    let mut out = String::new();
    let mut i = 0;
    while i < chars.len() {
        if chars[i] == '\u{bc6}'
            && chars.get(i + 1) == Some(&'\u{bb3}')
            && !chars.get(i + 2).is_some_and(|c| ('\u{bbe}'..='\u{bcd}').contains(c))
        {
            out.push('\u{bcc}');
            i += 2;
            continue;
        }
        out.push(match chars[i] {
            '\u{1f5d5}' | '_' => '-',
            c => c,
        });
        i += 1;
    }
    out
}

/// Letters and digits only, for comparing engines without punctuation noise.
pub fn core(s: &str) -> String {
    norm(s).chars().filter(|&c| is_tamil(c) || c.is_ascii_alphanumeric()).collect()
}

fn chars(s: &str) -> Vec<char> {
    s.chars().collect()
}

/// The words of Sarvam's Markdown.
pub fn sarvam_words(markdown: &str) -> Vec<String> {
    let text = FOOTNOTE.replace_all(markdown, "$1 ");
    let text = BOLD.replace_all(&text, " $1 ");
    let text = MARKUP.replace_all(&text, " ");
    tidy(&text).split_whitespace().filter(|t| !core(t).is_empty() || "-=–".contains(*t)).map(String::from).collect()
}

struct PrintedLine {
    rect: [f32; 4],
    words: Vec<String>,
    /// The word after a wide gap: a refrain set apart at the right margin may begin here.
    gap: Option<usize>,
}

/// Join fragments cut out of one justified line, then order top to bottom.
fn merge_lines(seen: &[Seen], rules: &Rules) -> Vec<PrintedLine> {
    let mut order: Vec<&Seen> = seen.iter().collect();
    order.sort_by(|a, b| rules.level(&a.rect).total_cmp(&rules.level(&b.rect)));
    let mut rows: Vec<(f32, Vec<&Seen>)> = Vec::new();
    for l in order {
        let (mid, h) = (rules.level(&l.rect), rules.height(&l.rect));
        match rows.last_mut() {
            Some(row) if (mid - row.0).abs() < 0.45 * h => row.1.push(l),
            _ => rows.push((mid, vec![l])),
        }
    }
    rows.into_iter()
        .filter_map(|(_, mut parts)| {
            parts.sort_by(|a, b| a.rect[0].total_cmp(&b.rect[0]));
            let (mut words, mut gap): (Vec<String>, _) = (Vec::new(), None);
            for (n, p) in parts.iter().enumerate() {
                let more: Vec<String> = TAG.replace_all(&p.t, "").split_whitespace().map(tidy).collect();
                // a refrain, one word and perhaps a verse number, may stand close to a long line
                let wide = if n + 1 == parts.len() && more.len() <= 2 { 0.5 } else { 1.5 } * rules.height(&p.rect);
                if n > 0 && !words.is_empty() && !more.is_empty() && p.rect[0] - parts[n - 1].rect[2] > wide {
                    gap = Some(words.len());
                }
                words.extend(more);
            }
            let rect = parts.iter().fold([f32::MAX, f32::MAX, f32::MIN, f32::MIN], |a, p| {
                [a[0].min(p.rect[0]), a[1].min(p.rect[1]), a[2].max(p.rect[2]), a[3].max(p.rect[3])]
            });
            (!words.is_empty()).then_some(PrintedLine { rect, words, gap })
        })
        .collect()
}

/// For each word, the letters the other reading has in the same place, and whether they agree.
fn align(words: &[String], other: &str) -> Vec<(String, bool)> {
    let a: Vec<char> = words.iter().flat_map(|w| chars(&core(w))).collect();
    let b = chars(other);
    let ops = difflib::opcodes(&a, &b);
    let mut pos = 0;
    words.iter().map(|w| {
        let (start, end) = (pos, pos + core(w).chars().count());
        pos = end;
        let (mut alt, mut same) = (String::new(), true);
        for &(tag, i1, i2, j1, j2) in &ops {
            let (lo, hi) = (i1.max(start), i2.min(end));
            if tag == Tag::Equal {
                if lo < hi {
                    alt.extend(&b[j1 + lo - i1..j1 + hi - i1]);
                }
            } else if lo < hi || (tag == Tag::Insert && start < i1 && i1 < end) {
                alt.extend(&b[j1..j2]);
                same = false;
            }
        }
        (alt, same)
    }).collect()
}

fn one_edit(a: &str, b: &str) -> bool {
    let (x, y) = (graphemes(a), graphemes(b));
    if a == b || x.len().abs_diff(y.len()) > 1 {
        return false;
    }
    let ops: Vec<_> = difflib::opcodes(&x, &y).into_iter().filter(|o| o.0 != Tag::Equal).collect();
    ops.len() == 1 && (ops[0].2 - ops[0].1).max(ops[0].4 - ops[0].3) == 1
}

/// The unused run of Sarvam words that reads most like this printed line: (likeness, first, count).
fn best_window(line: &[String], cores: &[Vec<char>], free: &[bool]) -> (f64, usize, usize) {
    let target: Vec<char> = line.iter().flat_map(|w| chars(&core(w))).collect();
    let mut available = std::collections::HashMap::new();
    for &c in &target {
        *available.entry(c).or_insert(0i32) += 1;
    }
    let mut best = (0.0, 0, 0);
    for i in 0..cores.len() {
        for n in line.len().saturating_sub(4).max(1)..line.len() + 5 {
            if i + n > cores.len() || !free[i..i + n].iter().all(|&f| f) {
                continue;
            }
            let a: Vec<char> = cores[i..i + n].concat();
            // cheap upper bounds first, as difflib does
            let total = (a.len() + target.len()).max(1) as f64;
            if 2.0 * a.len().min(target.len()) as f64 / total <= best.0 {
                continue;
            }
            let mut left = available.clone();
            let shared = a.iter().filter(|c| left.get_mut(c).is_some_and(|n| {
                *n -= 1;
                *n >= 0
            })).count();
            if 2.0 * shared as f64 / total <= best.0 {
                continue;
            }
            let score = difflib::ratio(&a, &target);
            if score > best.0 {
                best = (score, i, n);
            }
        }
    }
    best
}

#[derive(Clone)]
enum Piece {
    /// Index of a Sarvam word.
    Sarvam(usize),
    /// Kept from PaddleOCR where Sarvam had nothing for half a line.
    Paddle(String),
}

/// A refrain is short, so a loose likeness means nothing.
const SURE: f64 = 0.75;

/// Sarvam's words for a line. A line that spans two columns is matched in halves.
fn place(line: &[String], gap: Option<usize>, cores: &[Vec<char>], free: &mut [bool]) -> Option<Vec<Piece>> {
    if line.iter().all(|w| core(w).is_empty()) {
        return None;
    }
    let (score, i, n) = best_window(line, cores, free);
    let raw = |w: &[String]| w.iter().map(|t| Piece::Paddle(t.clone())).collect::<Vec<_>>();
    if let Some(k) = gap.filter(|_| score < 0.99) {
        // the text may hold a refrain far from its line: take the two apart if each is found better alone
        let (left, right) = line.split_at(k);
        let size = |w: &[String]| w.iter().map(|w| core(w).chars().count()).sum::<usize>() as f64;
        let ((a, a_at, a_len), (b, b_at, _)) = (best_window(left, cores, free), best_window(right, cores, free));
        // close together in the text, it is one line in which the reader missed a word
        let one_line = (a_at + a_len..=a_at + a_len + 1).contains(&b_at);
        if b < SURE && a >= 0.8 && a > score + 0.01 && right.len() <= 2 && right.iter().any(|w| w.chars().any(is_tamil)) {
            // the text has lost the refrain: keep what was read here, in doubt
            return place(left, None, cores, free).map(|a| [a, raw(right)].concat());
        }
        if !one_line && a >= 0.6 && b >= SURE && (a * size(left) + b * size(right)) / size(line).max(1.0) > score + 0.01 {
            let a = place(left, None, cores, free).unwrap_or_else(|| raw(left));
            let mut b = place(right, None, cores, free).unwrap_or_else(|| raw(right));
            // a dash before the refrain in the text belongs to the one before it
            while let Some(Piece::Sarvam(i)) = b.first().cloned().filter(|_| b.len() > 1) {
                if !cores[i].is_empty() {
                    break;
                }
                free[i] = true;
                b.remove(0);
            }
            return Some([a, b].concat());
        }
    }
    if score < 0.85 && line.len() > 1 {
        let size: Vec<usize> = line.iter().map(|w| core(w).chars().count()).collect();
        let total = size.iter().sum::<usize>().max(1) as f64;
        let (together, k) = (1..line.len()).map(|k| {
            let left = best_window(&line[..k], cores, free).0 * size[..k].iter().sum::<usize>() as f64;
            let right = best_window(&line[k..], cores, free).0 * size[k..].iter().sum::<usize>() as f64;
            ((left + right) / total, k)
        })
        .max_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)))
        .expect("at least one cut");
        if together > (score + 0.08).max(0.75) {
            let a = place(&line[..k], None, cores, free);
            let b = place(&line[k..], None, cores, free);
            if a.is_some() || b.is_some() {
                let mut out = a.unwrap_or_else(|| raw(&line[..k]));
                out.extend(b.unwrap_or_else(|| raw(&line[k..])));
                return Some(out);
            }
        }
    }
    if score >= 0.6 {
        free[i..i + n].fill(false);
        return Some((i..i + n).map(Piece::Sarvam).collect());
    }
    None
}

pub fn flag(word: &mut Word, level: u8, why: &str, suggest: Option<&str>) {
    word.level = word.level.max(level);
    word.why.push(why.to_string());
    if let Some(s) = suggest {
        if !s.is_empty() && s != core(&word.t) && !word.suggest.iter().any(|x| x == s) {
            word.suggest.push(s.to_string());
        }
    }
}

fn longest(s: &str) -> &str {
    // the first of the longest runs, as Python's max() picks
    tamil_runs(s).into_iter().fold("", |a, b| if b.chars().count() > a.chars().count() { b } else { a })
}

fn text_of(line: &Line) -> String {
    line.words.iter().map(|w| w.t.as_str()).collect::<Vec<_>>().join(" ")
}

/// One page: an on-computer reader's lines and Sarvam's Markdown in, lines of Sarvam words with flags out.
/// `third` is the other reader's lines when both are used, otherwise empty. A word either of them reads as
/// Sarvam did is not doubted for disagreeing; a word both read the same way against Sarvam is.
pub fn check_page(lex: &Lexicon, seen: &[Seen], third: &[Seen], markdown: &str, rules: &Rules) -> Vec<Line> {
    // specks of dirt that were read as a letter or two
    let mut heights: Vec<f32> = seen.iter().map(|s| rules.height(&s.rect)).collect();
    heights.sort_by(f32::total_cmp);
    let usual = heights.get(heights.len() / 2).copied().unwrap_or(0.0);
    let speck = |s: &Seen| s.rect[3] - s.rect[1] < 0.25 * usual && s.rect[2] - s.rect[0] < 0.4 * usual
        && !s.t.chars().any(is_tamil) && !s.t.starts_with(['*', '+', 'x', 'X']);
    let seen: Vec<Seen> = seen.iter().filter(|s| !speck(s)).cloned().collect();
    let printed = merge_lines(&seen, rules);
    let tokens = sarvam_words(markdown);
    let cores: Vec<Vec<char>> = tokens.iter().map(|t| chars(&core(t))).collect();
    let mut free = vec![true; tokens.len()];
    let mut chosen: Vec<Option<Vec<Piece>>> = vec![None; printed.len()];
    let mut order: Vec<usize> = (0..printed.len()).collect();
    order.sort_by_key(|&k| std::cmp::Reverse(printed[k].words.len())); // long lines are unambiguous
    for k in order {
        chosen[k] = place(&printed[k].words, printed[k].gap, &cores, &mut free);
    }

    // a word or two left between placed lines belongs to whichever neighbour it fits
    let as_text = |p: &Piece| match p {
        Piece::Sarvam(i) => tokens[*i].clone(),
        Piece::Paddle(t) => t.clone(),
    };
    let likeness = |k: usize, pieces: &[Piece]| {
        let want: Vec<char> = printed[k].words.iter().flat_map(|w| chars(&core(w))).collect();
        let have: Vec<char> = pieces.iter().flat_map(|p| chars(&core(&as_text(p)))).collect();
        difflib::ratio(&want, &have)
    };
    let mut owner = std::collections::HashMap::new();
    for (k, pieces) in chosen.iter().enumerate() {
        for p in pieces.iter().flatten() {
            if let Piece::Sarvam(i) = p {
                owner.insert(*i, k);
            }
        }
    }
    let mut x = 0;
    while x < tokens.len() {
        if !free[x] {
            x += 1;
            continue;
        }
        let mut y = x;
        while y < tokens.len() && free[y] {
            y += 1;
        }
        if y - x <= 3 {
            let run: Vec<Piece> = (x..y).map(Piece::Sarvam).collect();
            let mut options = Vec::new();
            for (k, after) in [(x.checked_sub(1).and_then(|i| owner.get(&i)), true), (owner.get(&y), false)] {
                let Some(&k) = k else { continue };
                let Some(held) = &chosen[k] else { continue };
                let joined: Vec<Piece> = if after { [held.as_slice(), &run].concat() } else { [run.as_slice(), held].concat() };
                options.push((likeness(k, &joined) - likeness(k, held), k, joined));
            }
            if let Some((gain, k, joined)) = options.into_iter().max_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1))) {
                if gain > -0.02 {
                    chosen[k] = Some(joined);
                    free[x..y].fill(false);
                }
            }
        }
        x = y;
    }

    // a dash fits before one line as well as after another: give it to the refrain it closes
    let dash = |t: &str| t.starts_with(['-', '–', '—']);
    let mut last_of = std::collections::HashMap::new();
    for (k, pieces) in chosen.iter().enumerate() {
        if let Some(Piece::Sarvam(i)) = pieces.as_ref().and_then(|p| p.last()) {
            last_of.insert(*i, k);
        }
    }
    for k in 0..chosen.len() {
        let Some(Piece::Sarvam(i)) = chosen[k].as_ref().filter(|p| p.len() > 1).map(|p| p[0].clone()) else { continue };
        if !cores[i].is_empty() || !dash(&tokens[i]) || dash(&printed[k].words[0]) {
            continue;
        }
        let Some(&above) = i.checked_sub(1).and_then(|before| last_of.get(&before)) else { continue };
        let p = &printed[above];
        if above != k && (p.gap.is_some() || p.words.len() <= 2 || p.words.last().is_some_and(|w| w.ends_with('-'))) {
            let moved = chosen[k].as_mut().expect("has pieces").remove(0);
            chosen[above].as_mut().expect("has pieces").push(moved);
        }
    }

    // (word, what PaddleOCR read there, whether they agree)
    let mut lines: Vec<Line> = Vec::new();
    let mut second: Vec<(String, bool)> = Vec::new();
    let mut other_two: Vec<(String, bool)> = Vec::new(); // the same for the third reading
    for (k, printed) in printed.iter().enumerate() {
        let words: Vec<Word> = match &chosen[k] {
            None => {
                let mut words: Vec<Word> = printed.words.iter().map(|t| Word { t: t.clone(), ..Word::default() }).collect();
                if printed.words.iter().any(|w| w.chars().any(is_tamil)) {
                    flag(&mut words[0], 3, "only the second reader saw this line", None);
                }
                second.extend(words.iter().map(|_| (String::new(), false)));
                other_two.extend(words.iter().map(|_| (String::new(), false)));
                words
            }
            Some(pieces) => {
                let texts: Vec<String> = pieces.iter().map(as_text).collect();
                let other: String = printed.words.iter().map(|w| core(w)).collect();
                second.extend(align(&texts, &other));
                let mut level: Vec<&Seen> = third.iter()
                    .filter(|l| (rules.level(&l.rect) - rules.level(&printed.rect)).abs() <= rules.height(&printed.rect) / 2.0)
                    .collect();
                level.sort_by(|a, b| a.rect[0].total_cmp(&b.rect[0]));
                let beside: String = level.iter().map(|l| core(&tidy(&l.t))).collect();
                if beside.is_empty() {
                    other_two.extend(texts.iter().map(|_| (String::new(), false)));
                } else {
                    other_two.extend(align(&texts, &beside));
                }
                let mut words: Vec<Word> = texts.into_iter().map(|t| Word { t, ..Word::default() }).collect();
                for (word, piece) in words.iter_mut().zip(pieces) {
                    if matches!(piece, Piece::Paddle(t) if t.chars().any(is_tamil)) {
                        flag(word, 3, "only the second reader saw this line", None);
                    }
                }
                words
            }
        };
        lines.push(Line { rect: printed.rect, words, ..Line::default() });
    }
    let rest: Vec<&String> = tokens.iter().zip(&free).filter(|(t, &f)| f && !core(t).is_empty()).map(|(t, _)| t).collect();
    if rest.iter().any(|t| t.chars().any(is_tamil)) {
        let mut words: Vec<Word> = rest.iter().map(|t| Word { t: (*t).clone(), ..Word::default() }).collect();
        flag(&mut words[0], 3, "this text could not be placed on the page", None);
        let bottom = lines.iter().map(|l| l.rect[3]).fold(100.0, f32::max);
        let (left, right) = lines.first().map_or((0.0, 100.0), |l| (l.rect[0], l.rect[2]));
        second.extend(words.iter().map(|_| (String::new(), false)));
        other_two.extend(words.iter().map(|_| (String::new(), false)));
        lines.push(Line { rect: [left, bottom, right, bottom + 40.0], words, ..Line::default() });
    }

    let texts: Vec<String> = lines.iter().flat_map(|l| l.words.iter().map(|w| w.t.clone())).collect();
    let mut at = 0;
    for line in &mut lines {
        for word in &mut line.words {
            let (alt, agree) = &second[at];
            let (alt_two, confirmed) = &other_two[at];
            let next = texts.get(at + 1).map(String::as_str).unwrap_or("");
            at += 1;
            let s = longest(&word.t).to_string();
            let a = longest(alt).to_string();
            if BROKEN.is_match(&word.t) {
                flag(word, 3, "letters in an impossible order", None);
            }
            if word.t.chars().any(|c| c.is_alphabetic() && !is_tamil(c) && !c.is_ascii()) {
                flag(word, 3, "letters from another script", None);
            }
            if s.is_empty() || lex.approved.contains(&s) {
                continue;
            }
            let ok = tamil_runs(&word.t).iter().all(|t| lex.valid(t));
            // a lone dissent is only worth a look if it is a real word
            if !a.is_empty() && !agree && !confirmed && a != s && !core(&word.t).is_empty() {
                if longest(alt_two) == a {
                    flag(word, 3, "both readers on this computer read it differently from Sarvam", Some(&a));
                }
                let near = difflib::ratio(&chars(&s), &chars(&a)) >= 0.5;
                if near && lex.known(&a) && !ok {
                    flag(word, 3, "the two readers differ; only the second is a known word", Some(&a));
                } else if near && !ok {
                    flag(word, 2, "the two readers differ and neither is a known word", Some(&a));
                } else if near && lex.known(&a) && one_edit(&s, &a) {
                    flag(word, 1, "the two readers differ; both are words", Some(&a));
                }
            }
            if let Some(first) = next.chars().next().filter(|&c| is_tamil(c)) {
                if OTTRU.iter().any(|o| s.ends_with(o)) && word.t.ends_with(&s) {
                    let letter = s.chars().rev().nth(1).expect("two characters");
                    if first != letter {
                        flag(word, 2, "the joining consonant does not match the next word", None);
                    }
                }
            }
        }
    }
    rhyme(&mut lines);
    lines
}

/// எதுகை: in a four-line verse (between a numbered heading and its "(பொ - உ)" gloss) the second letters rhyme.
fn rhyme(lines: &mut [Line]) {
    let texts: Vec<String> = lines.iter().map(text_of).collect();
    for h in 0..texts.len() {
        if !HEADING.is_match(&texts[h]) {
            continue;
        }
        let Some(gloss) = (h + 1..texts.len().min(h + 14)).find(|&j| GLOSS.is_match(&texts[j])) else { continue };
        if gloss < h + 5 {
            continue;
        }
        let left = lines[h + 1..gloss].iter().map(|l| l.rect[0]).fold(f32::MAX, f32::min);
        let starts: Vec<usize> = (h + 1..gloss).filter(|&j| lines[j].rect[0] - left < 90.0 && !lines[j].words.is_empty()).collect();
        let second: Vec<char> = starts.iter()
            .filter_map(|&j| graphemes(&core(&lines[j].words[0].t)).get(1).and_then(|g| g.chars().next()))
            .collect();
        if starts.len() != 4 || second.len() != 4 {
            continue;
        }
        if let Some(&common) = second.iter().find(|&&c| second.iter().filter(|&&d| d == c).count() == 3) {
            let odd = starts[second.iter().position(|&c| c != common).expect("one differs")];
            flag(&mut lines[odd].words[0], 3, "this line does not rhyme with the other three", None);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bold_is_dropped_and_printed_marks_are_kept() {
        assert_eq!(sarvam_words("கனகிரி புய **முத் தார மேற்றருள்"), ["கனகிரி", "புய", "**முத்", "தார", "மேற்றருள்"]);
        assert_eq!(sarvam_words("**முத் தார **மேற் றருள்"), ["**முத்", "தார", "**மேற்", "றருள்"]);
        assert_eq!(sarvam_words("**முத் தார** மேற்\n**ஒன்று\nஇரண்டு** மூன்று"), ["முத்", "தார", "மேற்", "ஒன்று", "இரண்டு", "மூன்று"]);
    }

    #[test]
    fn matches_difflib() {
        let (a, b): (Vec<char>, Vec<char>) = (chars("abxcd"), chars("abcd"));
        assert_eq!(difflib::matching_blocks(&a, &b), vec![(0, 0, 2), (3, 2, 2)]);
        assert!((difflib::ratio(&chars("abcd"), &chars("bcde")) - 0.75).abs() < 1e-9);
        assert_eq!(tidy("ெளி"), "ெளி");
        assert_eq!(tidy("கெள "), "கௌ ");
    }

    /// Google Docs gives the refrains of a page together, after the lines they belong to.
    #[test]
    fn refrains_set_apart_find_their_lines() {
        let lex = Lexicon::load(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("resources")).expect("lexicon");
        let seen = |x: f32, y: f32, w: f32, t: &str| Seen { rect: [x, y, x + w, y + 90.0], t: t.into(), conf: 1.0 };
        let page = [
            seen(570.0, 450.0, 1010.0, "னருட்டி ருப்புக ழோதுக வேல்மயி"), seen(1790.0, 460.0, 450.0, "லருள்வோனே;"),
            seen(580.0, 750.0, 950.0, "சிறக்க முத்தமி ழாலொரு பாவக"), seen(1870.0, 760.0, 370.0, "மருள்பாலா -"),
            seen(577.0, 1050.0, 1086.0, "திருத் துருத்தியில் வாழ்முரு கா சுரர்"), seen(1755.0, 1054.0, 488.0, "பெருமாளே. (1)"),
        ];
        let text = "னருட்டி ருப்புக ழோதுக வேல்மயி\nசிறக்க முத்தமி ழாலொரு பாவக\nதிருத் துருத்தியில் வாழ்முரு காசுரர்\nலருள்வோனே;\nமருள்பாலா -\nபெருமாளே.(1)";
        let got: Vec<String> = check_page(&lex, &page, &[], text, &Rules::default()).iter().map(text_of).collect();
        assert_eq!(got, ["னருட்டி ருப்புக ழோதுக வேல்மயி லருள்வோனே;", "சிறக்க முத்தமி ழாலொரு பாவக மருள்பாலா -", "திருத் துருத்தியில் வாழ்முரு காசுரர் பெருமாளே.(1)"]);

        // a refrain the text lost is kept, and marked for checking
        let text = "னருட்டி ருப்புக ழோதுக வேல்மயி\nசிறக்க முத்தமி ழாலொரு பாவக\nமருள்பாலா -\nதிருத் துருத்தியில் வாழ்முரு காசுரர்\nபெருமாளே.(1)";
        let got = check_page(&lex, &page, &[], text, &Rules::default());
        let last = got[0].words.last().unwrap();
        assert!(last.t == "லருள்வோனே;" && last.level == 3, "{:?}", got[0]);

        // a word missed in the middle of a line is not a refrain
        let page = [seen(200.0, 100.0, 900.0, "பொல்லா அரசர், யமன், புலி,"), seen(1400.0, 100.0, 700.0, "யானை இவைகளுக்குப்")];
        let got = check_page(&lex, &page, &[], "பொல்லா அரசர், யமன், புலி, கரடி, யானை இவைகளுக்குப்", &Rules::default());
        assert_eq!(got.iter().map(text_of).collect::<Vec<_>>(), ["பொல்லா அரசர், யமன், புலி, கரடி, யானை இவைகளுக்குப்"]);
    }

    /// Writes what these checks say for cached OCR results, to be compared with the Python checks.
    /// NOOL_PARITY=<folder with paddle/*.json and sarvam/*.md>
    #[test]
    #[ignore = "needs cached OCR results"]
    fn parity_dump() {
        let dir = std::path::PathBuf::from(std::env::var_os("NOOL_PARITY").expect("NOOL_PARITY"));
        let mut lex = Lexicon::load(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("resources")).expect("lexicon");
        if let Some(file) = std::env::var_os("NOOL_APPROVED") {
            lex.approved = crate::lexicon::norm(&std::fs::read_to_string(file).unwrap()).split_whitespace().map(String::from).collect();
        }
        let mut out = std::collections::BTreeMap::new();
        for entry in std::fs::read_dir(dir.join("paddle")).unwrap() {
            let path = entry.unwrap().path();
            let name = path.file_stem().unwrap().to_string_lossy().into_owned();
            let value: serde_json::Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
            let seen: Vec<Seen> = serde_json::from_value(value["lines"].clone()).unwrap();
            let md = std::fs::read_to_string(dir.join("sarvam").join(format!("{name}.md"))).unwrap();
            let third: Vec<Seen> = if std::env::var_os("NOOL_BOTH").is_some() {
                let kept = std::fs::read(dir.join("tesseract").join(format!("{name}.json"))).unwrap();
                serde_json::from_slice(&kept).unwrap()
            } else {
                Vec::new()
            };
            out.insert(name, check_page(&lex, &seen, &third, &md, &Rules::default()));
        }
        // the roles too, pages in book order
        let mut pages: Vec<crate::layout::Page> = out.iter().map(|(name, lines)| {
            let bytes = std::fs::read(dir.join(format!("{name}.size"))).unwrap();
            let size: [f32; 2] = serde_json::from_slice(&bytes).unwrap();
            let markdown = std::fs::read_to_string(dir.join("sarvam").join(format!("{name}.md"))).unwrap();
            crate::layout::Page { number: name[1..].parse().unwrap(), width: size[0], height: size[1], markdown, lines: lines.clone(), rules: Rules::default() }
        }).collect();
        crate::layout::annotate(&mut pages);
        for p in pages {
            out.insert(format!("p{:04}", p.number), p.lines);
        }
        std::fs::write(dir.join("rust.json"), serde_json::to_string(&out).unwrap()).unwrap();
    }
}
