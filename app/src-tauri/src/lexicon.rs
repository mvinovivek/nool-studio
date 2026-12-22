//! Is this a Tamil word? A word list, plus ThamizhiMorph's models for inflected forms,
//! plus sandhi and two-word compounds. Ported from murugavel-ocr/ocr/lexicon.py.
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::io::Read;
use std::path::Path;
use unicode_normalization::UnicodeNormalization;

pub const OTTRU: [&str; 4] = ["க்", "ச்", "த்", "ப்"];

pub fn is_tamil(c: char) -> bool {
    ('\u{b80}'..='\u{bff}').contains(&c)
}

pub fn norm(s: &str) -> String {
    s.chars().filter(|&c| c != '\u{200c}' && c != '\u{200d}').nfc().collect()
}

pub fn tamil_runs(s: &str) -> Vec<&str> {
    s.split(|c| !is_tamil(c)).filter(|x| !x.is_empty()).collect()
}

/// A consonant with its signs counts as one letter.
pub fn graphemes(w: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for c in w.chars() {
        let mark = ('\u{bbe}'..='\u{bcd}').contains(&c) || c == '\u{bd7}' || c == '\u{b82}';
        match out.last_mut() {
            Some(last) if mark && last.starts_with(is_tamil) => last.push(c),
            _ => out.push(c.to_string()),
        }
    }
    out
}

const EPSILON: i32 = 0;
const UNKNOWN: i32 = 1;
const IDENTITY: i32 = 2;

#[derive(Default)]
struct Fst {
    symbols: HashMap<String, i32>,
    longest: usize,
    arcs: Vec<Vec<(i32, usize)>>, // state -> (lower symbol, target)
    finals: Vec<bool>,
}

/// foma's text format. Returns None for anything unexpected.
fn parse(text: &str, out: &mut Vec<Fst>) -> Option<()> {
    let mut section = "";
    let mut fst = Fst::default();
    let mut state = 0usize;
    for line in text.lines() {
        if let Some(name) = line.strip_prefix("##") {
            if name.starts_with("end") {
                out.push(std::mem::take(&mut fst));
            }
            section = name;
        } else if section.starts_with("sigma") {
            if let Some((n, s)) = line.split_once(' ') {
                let n: i32 = n.parse().ok()?;
                if n > IDENTITY {
                    fst.longest = fst.longest.max(s.chars().count());
                    fst.symbols.insert(s.to_string(), n);
                }
            }
        } else if section.starts_with("states") {
            let v: Vec<i64> = line.split(' ').map(|x| x.parse().ok()).collect::<Option<_>>()?;
            if v.first() == Some(&-1) && v.len() == 5 {
                continue;
            }
            // repeated fields are left out: (in target) (in out target) (state in target final) (state in out target final)
            let (lower, target, fin) = match v[..] {
                [a, to] => (a, to, 0),
                [_, b, to] => (b, to, 0),
                [s, a, to, f] => {
                    state = s as usize;
                    (a, to, f)
                }
                [s, _, b, to, f] => {
                    state = s as usize;
                    (b, to, f)
                }
                _ => return None,
            };
            let need = state.max(target.max(0) as usize) + 1;
            if fst.arcs.len() < need {
                fst.arcs.resize(need, Vec::new());
                fst.finals.resize(need, false);
            }
            fst.finals[state] |= fin == 1;
            if target >= 0 {
                fst.arcs[state].push((lower as i32, target as usize));
            }
        }
    }
    Some(())
}

impl Fst {
    fn accepts(&self, word: &[char]) -> bool {
        // longest symbol first; a character outside the alphabet becomes IDENTITY
        let mut t = Vec::new();
        let mut i = 0;
        while i < word.len() {
            let (mut id, mut len) = (IDENTITY, 1);
            for n in (1..=self.longest.clamp(1, word.len() - i)).rev() {
                let piece: String = word[i..i + n].iter().collect();
                if let Some(&s) = self.symbols.get(&piece) {
                    (id, len) = (s, n);
                    break;
                }
            }
            t.push(id);
            i += len;
        }
        let mut stack = vec![(0usize, 0usize)];
        let mut seen = HashSet::new();
        while let Some((s, i)) = stack.pop() {
            if !seen.insert((s, i)) || s >= self.arcs.len() {
                continue;
            }
            if i == t.len() && self.finals[s] {
                return true;
            }
            for &(low, to) in &self.arcs[s] {
                if low == EPSILON {
                    stack.push((to, i));
                } else if i < t.len() && (low == t[i] || (t[i] == IDENTITY && low == UNKNOWN)) {
                    stack.push((to, i + 1));
                }
            }
        }
        false
    }
}

#[derive(Default)]
pub struct Lexicon {
    /// word -> (times seen, in a dictionary)
    words: HashMap<String, (u64, bool)>,
    fsts: Vec<Fst>,
    morph_seen: RefCell<HashMap<String, bool>>,
    /// Words the person has accepted in this project.
    pub approved: HashSet<String>,
}

pub(crate) fn unzip(path: &Path) -> Result<String, String> {
    let mut text = String::new();
    flate2::read::GzDecoder::new(std::fs::File::open(path).map_err(|e| format!("{}: {e}", path.display()))?)
        .read_to_string(&mut text)
        .map_err(|e| format!("{}: {e}", path.display()))?;
    Ok(text)
}

impl Lexicon {
    /// `dir` holds words.tsv.gz and morph/*.fst.
    pub fn load(dir: &Path) -> Result<Lexicon, String> {
        let mut lex = Lexicon::default();
        for line in unzip(&dir.join("words.tsv.gz"))?.lines() {
            let mut f = line.split('\t');
            if let (Some(w), Some(n), Some(d)) = (f.next(), f.next(), f.next()) {
                lex.words.insert(w.to_string(), (n.parse().unwrap_or(0), d == "1"));
            }
        }
        for entry in std::fs::read_dir(dir.join("morph")).map_err(|e| e.to_string())? {
            let path = entry.map_err(|e| e.to_string())?.path();
            if path.extension().is_some_and(|x| x == "fst") {
                parse(&unzip(&path)?, &mut lex.fsts).ok_or_else(|| format!("damaged model {}", path.display()))?;
            }
        }
        Ok(lex)
    }

    fn times(&self, w: &str) -> u64 {
        self.words.get(w).map_or(0, |x| x.0)
    }

    fn morph(&self, w: &str) -> bool {
        if let Some(&known) = self.morph_seen.borrow().get(w) {
            return known;
        }
        let chars: Vec<char> = w.chars().collect();
        let known = self.fsts.iter().any(|f| f.accepts(&chars));
        self.morph_seen.borrow_mut().insert(w.to_string(), known);
        known
    }

    /// A whole word attested by a list, a dictionary or the analyser.
    pub fn known(&self, w: &str) -> bool {
        self.approved.contains(w)
            || self.words.get(w).is_some_and(|&(n, dictionary)| n >= 5 || dictionary)
            || self.morph(w)
    }

    /// known(), allowing a sandhi consonant or a two-word compound.
    pub fn valid(&self, w: &str) -> bool {
        let trim = |s: &str| -> Option<String> {
            OTTRU.iter().find_map(|o| s.strip_suffix(o)).map(str::to_string)
        };
        if self.known(w) || trim(w).is_some_and(|s| self.known(&s)) {
            return true;
        }
        let g = graphemes(w);
        (2..g.len().saturating_sub(1)).any(|i| {
            let a = g[..i].concat();
            let a = trim(&a).unwrap_or(a);
            let b = g[i..].concat();
            // Tamil words do not begin with these letters, so such a second half is not a word
            !b.starts_with(|c| "\u{b9f}\u{ba3}\u{ba9}\u{bb0}\u{bb1}\u{bb2}\u{bb3}\u{bb4}".contains(c))
                && self.times(&a) >= 100
                && self.times(&b) >= 100
        })
    }
}
