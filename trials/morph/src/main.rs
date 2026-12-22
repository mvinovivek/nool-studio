//! Trial: accept/reject Tamil words with ThamizhiMorph's foma files, without Python.
//! usage: morph <FST-Models folder> <words.txt>   prints "word<TAB>0|1"
use std::collections::{HashMap, HashSet};
use std::io::Read;

struct Fst {
    symbols: HashMap<String, i32>,
    longest: usize,
    arcs: Vec<Vec<(i32, i32, usize)>>, // state -> (upper, lower, target)
    finals: Vec<bool>,
}

const EPSILON: i32 = 0;
const UNKNOWN: i32 = 1;
const IDENTITY: i32 = 2;

fn parse(text: &str) -> Vec<Fst> {
    let mut out = Vec::new();
    let mut section = "";
    let mut fst = Fst { symbols: HashMap::new(), longest: 1, arcs: Vec::new(), finals: Vec::new() };
    let mut state = 0usize;
    for line in text.split('\n') {
        if let Some(name) = line.strip_prefix("##") {
            if name.starts_with("end") {
                let empty = Fst { symbols: HashMap::new(), longest: 1, arcs: Vec::new(), finals: Vec::new() };
                out.push(std::mem::replace(&mut fst, empty));
            }
            section = name;
            continue;
        }
        if section.starts_with("sigma") {
            if let Some((n, s)) = line.split_once(' ') {
                let n: i32 = n.parse().expect("symbol number");
                if n > IDENTITY {
                    fst.longest = fst.longest.max(s.chars().count());
                    fst.symbols.insert(s.to_string(), n);
                }
            }
        } else if section.starts_with("states") {
            let v: Vec<i64> = line.split(' ').map(|x| x.parse().expect("state field")).collect();
            if v[0] == -1 && v.len() == 5 {
                continue;
            }
            // foma omits repeated fields: (in target) (in out target) (state in target final) (state in out target final)
            let (arc, fin) = match v.len() {
                2 => ((v[0], v[0], v[1]), None),
                3 => ((v[0], v[1], v[2]), None),
                4 => { state = v[0] as usize; ((v[1], v[1], v[2]), Some(v[3])) }
                5 => { state = v[0] as usize; ((v[1], v[2], v[3]), Some(v[4])) }
                n => panic!("unexpected state line with {n} fields"),
            };
            let need = (state.max(arc.2.max(0) as usize)) + 1;
            if fst.arcs.len() < need {
                fst.arcs.resize(need, Vec::new());
                fst.finals.resize(need, false);
            }
            if fin == Some(1) {
                fst.finals[state] = true;
            }
            if arc.2 >= 0 {
                fst.arcs[state].push((arc.0 as i32, arc.1 as i32, arc.2 as usize));
            }
        }
    }
    out
}

impl Fst {
    /// Longest symbol first; a character outside the alphabet becomes IDENTITY.
    fn tokens(&self, word: &str) -> Vec<i32> {
        let chars: Vec<char> = word.chars().collect();
        let mut out = Vec::new();
        let mut i = 0;
        while i < chars.len() {
            let (mut id, mut len) = (IDENTITY, 1);
            for n in (1..=self.longest.min(chars.len() - i)).rev() {
                let piece: String = chars[i..i + n].iter().collect();
                if let Some(&s) = self.symbols.get(&piece) {
                    (id, len) = (s, n);
                    break;
                }
            }
            out.push(id);
            i += len;
        }
        out
    }

    /// Is the word on the lower side of some path?
    fn accepts(&self, word: &str) -> bool {
        let t = self.tokens(word);
        let mut stack = vec![(0usize, 0usize)];
        let mut seen = HashSet::new();
        while let Some((s, i)) = stack.pop() {
            if !seen.insert((s, i)) {
                continue;
            }
            if i == t.len() && self.finals[s] {
                return true;
            }
            for &(_, low, to) in &self.arcs[s] {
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

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let mut paths: Vec<_> = std::fs::read_dir(&args[1]).expect("model folder")
        .map(|e| e.expect("entry").path())
        .filter(|p| p.extension().is_some_and(|x| x == "fst") && !p.to_string_lossy().contains("guess"))
        .collect();
    paths.sort();
    let started = std::time::Instant::now();
    let mut models = Vec::new();
    for p in &paths {
        let mut text = String::new();
        flate2::read::GzDecoder::new(std::fs::File::open(p).expect("open"))
            .read_to_string(&mut text).expect("gzip");
        models.extend(parse(&text));
    }
    eprintln!("{} models loaded in {:?}", models.len(), started.elapsed());
    let words = std::fs::read_to_string(&args[2]).expect("word file");
    let started = std::time::Instant::now();
    for w in words.lines() {
        println!("{w}\t{}", models.iter().any(|m| m.accepts(w)) as u8);
    }
    eprintln!("{} words in {:?}", words.lines().count(), started.elapsed());
}
