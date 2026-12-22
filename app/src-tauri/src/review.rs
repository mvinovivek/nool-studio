//! The text being proofread: review/pNNNN.json, one file a page, and review/accepted.json.
//! Before a page changes, its old version goes to history/review/, which is what Undo brings back.
//! A page that exists is never made again from OCR, so corrections cannot be overwritten.
use crate::checks::{Line, Word};
use crate::project::write_safely;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

const UNDO_KEPT: usize = 50;
pub const ROLES: [&str; 11] =
    ["prose", "verse", "anvaya", "gloss", "quote", "source", "heading", "footnote", "header", "page_number", "noise"];

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct PageText {
    pub format: u32,
    pub lines: Vec<Line>,
}

#[derive(Serialize, Debug)]
pub struct View {
    pub lines: Vec<Line>,
    /// Whether a new paragraph or stanza begins at each line.
    pub starts: Vec<bool>,
    pub accepted: Vec<String>,
    pub can_undo: bool,
}

#[derive(Deserialize, Debug)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Edit {
    /// Replace one word (empty removes it). Either way the doubt about it is settled.
    Word { line: usize, word: usize, text: String },
    /// Type a whole line again (empty removes the line).
    Line { line: usize, text: String },
    /// Add a line that OCR missed, below `after`.
    Add { after: usize, text: String },
    /// Say what a line is (verse, header ...).
    Role { line: usize, role: String },
    /// Change how lines sit in the book: their kind, whether a paragraph starts there, how far in they are.
    Format { lines: Vec<usize>, role: Option<String>, para: Option<bool>, indent: Option<i8> },
    /// Swap a line with the one above or below.
    Move { line: usize, up: bool },
    /// Make the chosen lines stanzas that keep their line endings (of `size` lines each, 0 for one stanza),
    /// or one paragraph that flows.
    Group { lines: Vec<usize>, keep: bool, size: usize },
    /// Cut the chosen lines into stanzas where the page shows it: after a verse number, or else at wider gaps.
    Find { lines: Vec<usize> },
    /// Start a new line at this word; it and the rest move down, in the same stanza.
    Split { line: usize, word: usize },
    /// Take lines out.
    Remove { lines: Vec<usize> },
}

type Result<T> = std::result::Result<T, String>;

fn text<E: std::fmt::Display>(what: &str) -> impl Fn(E) -> String + '_ {
    move |e| format!("{what}: {e}")
}

pub fn page_file(dir: &Path, page: u32) -> PathBuf {
    dir.join("review").join(format!("p{page:04}.json"))
}

fn load(dir: &Path, page: u32) -> Result<Option<PageText>> {
    let file = page_file(dir, page);
    if !file.exists() {
        return Ok(None);
    }
    if let Ok(p) = serde_json::from_slice(&fs::read(&file).map_err(text("cannot read the page"))?) {
        return Ok(Some(p));
    }
    // damaged: keep it aside and bring back the last good version
    let earlier = snapshots(dir, page).pop().ok_or("this page's saved text is damaged and there is no earlier copy")?;
    let good: PageText = serde_json::from_slice(&fs::read(earlier).map_err(text("cannot read the page"))?)
        .map_err(text("this page's saved text is damaged"))?;
    let _ = fs::copy(&file, file.with_extension("damaged"));
    store(&file, &good)?;
    Ok(Some(good))
}

fn store(file: &Path, page: &PageText) -> Result<()> {
    fs::create_dir_all(file.parent().ok_or("bad path")?).map_err(text("cannot save"))?;
    write_safely(file, &serde_json::to_vec_pretty(page).map_err(text("cannot save"))?)
}

/// Save a freshly read page. Does nothing if the page already has text.
pub fn create(dir: &Path, page: u32, lines: Vec<Line>) -> Result<()> {
    let file = page_file(dir, page);
    if file.exists() {
        return Ok(());
    }
    store(&file, &PageText { format: 1, lines })
}

/// Earlier versions of a page, oldest first.
fn snapshots(dir: &Path, page: u32) -> Vec<PathBuf> {
    let prefix = format!("p{page:04}-");
    let mut files: Vec<PathBuf> = fs::read_dir(dir.join("history/review")).into_iter().flatten().flatten()
        .map(|e| e.path())
        .filter(|p| p.file_name().is_some_and(|n| n.to_string_lossy().starts_with(&prefix)))
        .collect();
    files.sort();
    files
}

fn accepted_file(dir: &Path) -> PathBuf {
    dir.join("review/accepted.json")
}

pub fn accepted(dir: &Path) -> Vec<String> {
    fs::read(accepted_file(dir)).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
}

/// Accept a spelling everywhere in this project, or take that back.
pub fn set_accepted(dir: &Path, word: &str, on: bool) -> Result<()> {
    let mut words = accepted(dir);
    words.retain(|w| w != word);
    if on && !word.is_empty() {
        words.push(word.to_string());
    }
    fs::create_dir_all(dir.join("review")).map_err(text("cannot save"))?;
    write_safely(&accepted_file(dir), &serde_json::to_vec_pretty(&words).map_err(text("cannot save"))?)
}

pub fn read(dir: &Path, page: u32) -> Result<Option<PageText>> {
    load(dir, page)
}

pub fn view(dir: &Path, page: u32) -> Result<Option<View>> {
    Ok(load(dir, page)?.map(|p| View { starts: crate::export::starts(&p.lines), lines: p.lines, accepted: accepted(dir), can_undo: !snapshots(dir, page).is_empty() }))
}

fn plain(typed: &str) -> Vec<Word> {
    crate::checks::tidy(typed).split_whitespace().map(|t| Word { t: t.to_string(), ..Word::default() }).collect()
}

/// The chosen lines that belong to the book's text, in order, and the line after the last chosen one.
fn body(page: &PageText, lines: &[usize]) -> Option<(Vec<usize>, usize)> {
    let mut at = lines.to_vec();
    at.sort_unstable();
    at.dedup();
    let after = at.last().map_or(0, |&l| l + 1);
    if after > page.lines.len() {
        return None;
    }
    at.retain(|&l| !crate::layout::FURNITURE.contains(&page.lines[l].role.as_str()) && page.lines[l].role != "footnote");
    Some((at, after))
}

fn arrange(page: &mut PageText, at: &[usize], after: usize, keep: bool, starts: &[bool]) {
    for (&l, &start) in at.iter().zip(starts) {
        let line = &mut page.lines[l];
        line.cont = false;
        line.para = Some(start);
        if !keep {
            line.role = "prose".into();
        } else if line.role != "quote" {
            line.role = "verse".into();
            line.indent = line.indent.max(2);
        }
    }
    // what follows does not slip into the last group
    if let Some(next) = page.lines.get_mut(after).filter(|_| !at.is_empty()) {
        next.para = Some(true);
        next.cont = false;
    }
}

/// A verse number closing a line: "... (௩)", "... (க)", "... 12", or the number alone.
static VERSE_NUMBER: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| {
    regex::Regex::new(r"(\([0-9\u{b80}-\u{bff}]{1,4}\)|(^|\s)[0-9]{1,4})\s*\.?$").expect("pattern")
});

/// Where stanzas begin among the lines `at`. Verse numbers decide when there are any. Otherwise a line that
/// sits clearly further from the one above than lines usually do begins a stanza. None if neither shows.
fn find_stanzas(lines: &[Line], at: &[usize], after: usize) -> Option<Vec<bool>> {
    let numbered = |l: &Line| VERSE_NUMBER.is_match(&l.words.iter().map(|w| w.t.as_str()).collect::<Vec<_>>().join(" "));
    // a number may sit on a line of its own, set aside as not being text
    let ends: Vec<bool> = at.iter().enumerate()
        .map(|(n, &l)| {
            let next = at.get(n + 1).copied().unwrap_or(after);
            numbered(&lines[l]) || lines[l + 1..next].iter().any(numbered)
        })
        .collect();
    if ends.contains(&true) {
        return Some((0..at.len()).map(|n| n == 0 || ends[n - 1]).collect());
    }
    let middle = |l: usize| (lines[l].rect[1] + lines[l].rect[3]) / 2.0;
    let apart: Vec<f32> = at.windows(2).map(|w| middle(w[1]) - middle(w[0])).collect();
    let mut sorted: Vec<f32> = apart.iter().copied().filter(|&d| d > 1.0).collect();
    sorted.sort_by(f32::total_cmp);
    // the usual distance inside a stanza: short stanzas make wide gaps common, so look low
    let usual = *sorted.get(sorted.len() / 4)?;
    let starts: Vec<bool> = std::iter::once(true).chain(apart.iter().map(|&d| usual > 0.0 && d > usual * 1.35)).collect();
    starts[1..].contains(&true).then_some(starts)
}

fn apply(page: &mut PageText, edit: &Edit) -> Result<()> {
    let gone = "that line is no longer there";
    match edit {
        Edit::Word { line, word, text } => {
            let words = &mut page.lines.get_mut(*line).ok_or(gone)?.words;
            if *word >= words.len() {
                return Err(gone.into());
            }
            words.splice(*word..=*word, plain(text));
            if words.is_empty() {
                page.lines.remove(*line);
            }
        }
        Edit::Line { line, text } => {
            let held = page.lines.get_mut(*line).ok_or(gone)?;
            let words = plain(text);
            if words.is_empty() {
                page.lines.remove(*line);
            } else if words.iter().map(|w| &w.t).ne(held.words.iter().map(|w| &w.t)) {
                held.words = words;
            }
        }
        Edit::Add { after, text } => {
            let below = page.lines.get(*after).ok_or(gone)?.rect;
            let words = plain(text);
            if !words.is_empty() {
                let height = below[3] - below[1];
                let role = page.lines[*after].role.clone();
                page.lines.insert(after + 1, Line { rect: [below[0], below[3], below[2], below[3] + height], words, role, ..Line::default() });
            }
        }
        Edit::Role { line, role } => {
            if !ROLES.contains(&role.as_str()) {
                return Err("unknown kind of line".into());
            }
            page.lines.get_mut(*line).ok_or(gone)?.role = role.clone();
        }
        Edit::Format { lines, role, para, indent } => {
            if role.as_ref().is_some_and(|r| !ROLES.contains(&r.as_str())) {
                return Err("unknown kind of line".into());
            }
            for (n, &at) in lines.iter().enumerate() {
                let line = page.lines.get_mut(at).ok_or(gone)?;
                if let Some(role) = role {
                    line.role = role.clone();
                }
                // "a paragraph starts here" is about the first chosen line; "join" is about all of them
                if para.is_some_and(|p| !p || n == 0) {
                    line.para = *para;
                }
                if let Some(by) = indent {
                    // poems are printed from two steps in; see export.rs
                    line.indent = (line.indent.max(2) as i16 + i16::from(*by)).clamp(2, 40) as u8;
                }
            }
        }
        Edit::Group { lines, keep, size } => {
            let (at, after) = body(page, lines).ok_or(gone)?;
            let starts = (0..at.len()).map(|n| n == 0 || (*keep && *size > 0 && n % size == 0)).collect::<Vec<_>>();
            arrange(page, &at, after, *keep, &starts);
        }
        Edit::Find { lines } => {
            let (at, after) = body(page, lines).ok_or(gone)?;
            let starts = find_stanzas(&page.lines, &at, after)
                .ok_or("No verse numbers or wider gaps in these lines. Select one verse at a time and press Stanza.")?;
            arrange(page, &at, after, true, &starts);
        }
        Edit::Split { line, word } => {
            let held = page.lines.get_mut(*line).ok_or(gone)?;
            if *word == 0 || *word >= held.words.len() {
                return Err("choose a word after the first one".into());
            }
            let mut rest = held.clone();
            rest.words = held.words.split_off(*word);
            (rest.cont, rest.para) = (false, Some(false));
            // both halves are on the same printed line: share its width by their length
            let letters = |words: &[Word]| words.iter().map(|w| w.t.chars().count() + 1).sum::<usize>() as f32;
            let share = letters(&held.words) / (letters(&held.words) + letters(&rest.words));
            let cut = held.rect[0] + (held.rect[2] - held.rect[0]) * share;
            (held.rect[2], rest.rect[0]) = (cut, cut);
            page.lines.insert(line + 1, rest);
        }
        Edit::Move { line, up } => {
            let other = if *up { line.checked_sub(1) } else { line.checked_add(1) };
            match other {
                Some(other) if other < page.lines.len() && *line < page.lines.len() => page.lines.swap(*line, other),
                _ => return Err("the line cannot move further".into()),
            }
        }
        Edit::Remove { lines } => {
            let mut at: Vec<usize> = lines.clone();
            at.sort_unstable();
            at.dedup();
            if at.last().is_some_and(|&l| l >= page.lines.len()) {
                return Err(gone.into());
            }
            for l in at.into_iter().rev() {
                page.lines.remove(l);
            }
        }
    }
    Ok(())
}

pub fn edit(dir: &Path, page: u32, change: &Edit) -> Result<()> {
    let held = load(dir, page)?.ok_or("this page has not been read yet")?;
    let mut next = held.clone();
    apply(&mut next, change)?;
    replace_page(dir, page, held, next)
}

/// The spelling a doubt is about: the longest run of Tamil letters in the word.
fn spelling(word: &str) -> &str {
    crate::lexicon::tamil_runs(word).into_iter().fold("", |a, b| if b.chars().count() > a.chars().count() { b } else { a })
}

#[derive(Serialize, Debug, PartialEq)]
pub struct Doubt {
    pub word: String,
    pub count: u32,
    pub first_page: u32,
    pub suggest: Vec<String>,
}

fn doubtful(line: &Line, word: &Word) -> bool {
    word.level > 0 && !crate::layout::FURNITURE.contains(&line.role.as_str()) && !spelling(&word.t).is_empty()
}

/// Every doubtful spelling in the pages read so far, the most repeated first.
pub fn doubts(dir: &Path, pages: u32) -> Result<Vec<Doubt>> {
    let accepted = accepted(dir);
    let mut found: std::collections::BTreeMap<String, Doubt> = Default::default();
    for page in 1..=pages {
        let Some(p) = load(dir, page)? else { continue };
        for (line, word) in p.lines.iter().flat_map(|l| l.words.iter().map(move |w| (l, w))) {
            let key = spelling(&word.t);
            if !doubtful(line, word) || accepted.iter().any(|a| a == key) {
                continue;
            }
            let d = found.entry(key.to_string()).or_insert_with(|| Doubt { word: key.to_string(), count: 0, first_page: page, suggest: Vec::new() });
            d.count += 1;
            for s in &word.suggest {
                if !d.suggest.contains(s) {
                    d.suggest.push(s.clone());
                }
            }
        }
    }
    let mut list: Vec<Doubt> = found.into_values().collect();
    list.sort_by(|a, b| b.count.cmp(&a.count).then_with(|| a.word.cmp(&b.word)));
    Ok(list)
}

/// Change a doubtful spelling wherever it is doubted. Each changed page can be undone on its own.
pub fn replace_everywhere(dir: &Path, pages: u32, from: &str, to: &str) -> Result<u32> {
    let to = crate::checks::tidy(to.trim());
    if from.is_empty() || to.is_empty() || to.contains(char::is_whitespace) {
        return Err("type one word to put in its place".into());
    }
    let mut changed = 0;
    for page in 1..=pages {
        let Some(held) = load(dir, page)? else { continue };
        let mut next = held.clone();
        for line in &mut next.lines {
            for i in 0..line.words.len() {
                if doubtful(line, &line.words[i]) && spelling(&line.words[i].t) == from {
                    let t = line.words[i].t.replacen(from, &to, 1);
                    line.words[i] = Word { t, ..Word::default() };
                    changed += 1;
                }
            }
        }
        replace_page(dir, page, held, next)?;
    }
    Ok(changed)
}

/// Save a new version of a page, keeping the old one for Undo.
fn replace_page(dir: &Path, page: u32, held: PageText, next: PageText) -> Result<()> {
    if next == held {
        return Ok(());
    }
    let folder = dir.join("history/review");
    fs::create_dir_all(&folder).map_err(text("cannot save"))?;
    let mut stamp = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis()).unwrap_or(0);
    // never older than one already there, even if the clock was turned back
    if let Some(newest) = snapshots(dir, page).last() {
        let last = newest.file_stem().and_then(|s| s.to_string_lossy().rsplit('-').next().and_then(|n| n.parse().ok()));
        stamp = stamp.max(last.map_or(0, |n: u128| n + 1));
    }
    store(&folder.join(format!("p{page:04}-{stamp:015}.json")), &held)?;
    store(&page_file(dir, page), &next)?;
    let old = snapshots(dir, page);
    for f in old.iter().take(old.len().saturating_sub(UNDO_KEPT)) {
        let _ = fs::remove_file(f);
    }
    Ok(())
}

pub fn undo(dir: &Path, page: u32) -> Result<()> {
    let last = snapshots(dir, page).pop().ok_or("there is nothing to undo on this page")?;
    let bytes = fs::read(&last).map_err(text("cannot undo"))?;
    let earlier: PageText = serde_json::from_slice(&bytes).map_err(text("cannot undo"))?;
    store(&page_file(dir, page), &earlier)?;
    fs::remove_file(last).map_err(text("cannot undo"))
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_line_splits_at_a_word() {
        use super::*;
        let mut page = PageText { format: 1, lines: vec![Line { rect: [0.0, 0.0, 100.0, 10.0], words: plain("ஒன்று இரண்டு மூன்று"), role: "verse".into(), ..Line::default() }] };
        assert!(apply(&mut page, &Edit::Split { line: 0, word: 0 }).is_err());
        apply(&mut page, &Edit::Split { line: 0, word: 2 }).unwrap();
        let text: Vec<String> = page.lines.iter().map(|l| l.words.iter().map(|w| w.t.as_str()).collect::<Vec<_>>().join(" ")).collect();
        assert_eq!(text, ["ஒன்று இரண்டு", "மூன்று"]);
        assert_eq!((page.lines[1].role.as_str(), page.lines[1].para), ("verse", Some(false)));
        assert_eq!(crate::export::starts(&page.lines), [true, false]);
        assert!(page.lines[0].rect[2] == page.lines[1].rect[0]);
    }

    #[test]
    fn stanzas_are_found_by_gaps_and_numbers() {
        use super::*;
        let page = |rows: &[(f32, &str)]| -> Vec<Line> {
            rows.iter().map(|&(y, t)| Line { rect: [0.0, y, 100.0, y + 60.0], words: plain(t), ..Line::default() }).collect()
        };
        let all = |lines: &[Line]| (0..lines.len()).collect::<Vec<_>>();
        // a three-line verse, then a four-line one, told apart by the gap alone
        let gaps = page(&[(0.0, "அ"), (80.0, "ஆ"), (162.0, "இ"), (300.0, "ஈ"), (378.0, "உ"), (460.0, "ஊ"), (541.0, "எ")]);
        assert_eq!(find_stanzas(&gaps, &all(&gaps), 7), Some(vec![true, false, false, true, false, false, false]));
        // verse numbers outrank gaps, however the lines are spaced
        let numbers = page(&[(0.0, "அ"), (140.0, "ஆ (க)"), (220.0, "இ"), (360.0, "ஈ"), (440.0, "உ 12")]);
        assert_eq!(find_stanzas(&numbers, &all(&numbers), 5), Some(vec![true, false, true, false, false]));
        let even = page(&[(0.0, "அ"), (80.0, "ஆ"), (160.0, "இ")]);
        assert_eq!(find_stanzas(&even, &all(&even), 3), None);
    }

    /// NOOL_PAGES=<a project's review folder> NOOL_FROM, NOOL_TO: say what would be found, changing nothing.
    #[test]
    #[ignore]
    fn find_in_pages() {
        use super::*;
        let (from, to): (usize, usize) = (std::env::var("NOOL_FROM").unwrap().parse().unwrap(), std::env::var("NOOL_TO").unwrap().parse().unwrap());
        let file = std::env::var("NOOL_PAGES").unwrap();
        let page: PageText = serde_json::from_slice(&std::fs::read(file).unwrap()).unwrap();
        let (at, after) = body(&page, &(from..=to).collect::<Vec<_>>()).unwrap();
        let found = find_stanzas(&page.lines, &at, after);
        println!("{} lines", at.len());
        for (n, &l) in at.iter().enumerate() {
            let gap = if found.as_ref().is_some_and(|f| f[n]) { "\n" } else { "" };
            println!("{gap}{}", page.lines[l].words.iter().map(|w| w.t.as_str()).collect::<Vec<_>>().join(" "));
        }
    }
    use super::*;

    #[test]
    fn corrections_can_be_undone_and_are_never_overwritten() {
        let dir = std::env::temp_dir().join(format!("nool-review-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let line = |t: &str| Line { rect: [0.0, 0.0, 10.0, 10.0], words: plain(t), ..Line::default() };
        create(&dir, 1, vec![line("அ ஆ"), line("இ")]).unwrap();
        let first = load(&dir, 1).unwrap().unwrap();

        edit(&dir, 1, &Edit::Word { line: 0, word: 1, text: "ஈ".into() }).unwrap();
        edit(&dir, 1, &Edit::Line { line: 1, text: "".into() }).unwrap();
        edit(&dir, 1, &Edit::Add { after: 0, text: "உ".into() }).unwrap();
        assert_eq!(load(&dir, 1).unwrap().unwrap().lines.len(), 2);
        assert!(edit(&dir, 1, &Edit::Word { line: 9, word: 0, text: "x".into() }).is_err());

        // reading the page again must not replace the corrections
        create(&dir, 1, vec![line("புதிது")]).unwrap();
        assert_eq!(load(&dir, 1).unwrap().unwrap().lines[0].words[1].t, "ஈ");

        // a damaged page comes back from the last good version
        fs::write(page_file(&dir, 1), "{").unwrap();
        assert!(load(&dir, 1).unwrap().is_some());

        for _ in 0..3 {
            undo(&dir, 1).unwrap();
        }
        assert_eq!(load(&dir, 1).unwrap().unwrap(), first);
        assert!(undo(&dir, 1).is_err());

        // the same doubtful word on two pages is settled in one go, and each page can be undone
        let doubted = |t: &str| Line { words: vec![Word { t: t.into(), level: 2, ..Word::default() }], ..Line::default() };
        create(&dir, 2, vec![doubted("பிழை,"), doubted("பிழை")]).unwrap();
        create(&dir, 3, vec![doubted("(பிழை)"), Line { role: "header".into(), ..doubted("பிழை") }]).unwrap();
        assert_eq!(doubts(&dir, 3).unwrap()[0].count, 3);
        assert_eq!(replace_everywhere(&dir, 3, "பிழை", "சரி").unwrap(), 3);
        assert_eq!(load(&dir, 2).unwrap().unwrap().lines[0].words[0].t, "சரி,");
        assert!(doubts(&dir, 3).unwrap().is_empty());
        undo(&dir, 3).unwrap();
        assert_eq!(doubts(&dir, 3).unwrap()[0].count, 1);

        set_accepted(&dir, "ஈ", true).unwrap();
        assert_eq!(view(&dir, 1).unwrap().unwrap().accepted, ["ஈ"]);
        set_accepted(&dir, "ஈ", false).unwrap();
        assert!(accepted(&dir).is_empty());
        fs::remove_dir_all(&dir).unwrap();
    }
}
