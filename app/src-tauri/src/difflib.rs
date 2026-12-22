//! The parts of Python's difflib.SequenceMatcher (no junk) that the checks rely on, so that
//! the Rust checks give the same answers as the Python ones they were measured with.
use std::collections::HashMap;
use std::hash::Hash;

/// (start in a, start in b, length), in order, adjacent blocks merged.
pub fn matching_blocks<T: Eq + Hash>(a: &[T], b: &[T]) -> Vec<(usize, usize, usize)> {
    let mut b2j: HashMap<&T, Vec<usize>> = HashMap::new();
    for (j, x) in b.iter().enumerate() {
        b2j.entry(x).or_default().push(j);
    }
    let mut queue = vec![(0, a.len(), 0, b.len())];
    let mut found = Vec::new();
    let mut run = vec![0usize; b.len() + 1]; // run[j + 1]: length of the match ending at b[j]
    let mut next = vec![0usize; b.len() + 1];
    while let Some((alo, ahi, blo, bhi)) = queue.pop() {
        let (mut bi, mut bj, mut size) = (alo, blo, 0);
        let mut touched: Vec<usize> = Vec::new();
        for i in alo..ahi {
            let mut fresh = Vec::new();
            for &j in b2j.get(&a[i]).map(Vec::as_slice).unwrap_or(&[]) {
                if j < blo {
                    continue;
                }
                if j >= bhi {
                    break;
                }
                let k = run[j] + 1;
                next[j + 1] = k;
                fresh.push(j + 1);
                if k > size {
                    (bi, bj, size) = (i + 1 - k, j + 1 - k, k);
                }
            }
            for &x in &touched {
                run[x] = 0;
            }
            for &x in &fresh {
                run[x] = next[x];
                next[x] = 0;
            }
            touched = fresh;
        }
        for &x in &touched {
            run[x] = 0;
        }
        if size > 0 {
            found.push((bi, bj, size));
            if alo < bi && blo < bj {
                queue.push((alo, bi, blo, bj));
            }
            if bi + size < ahi && bj + size < bhi {
                queue.push((bi + size, ahi, bj + size, bhi));
            }
        }
    }
    found.sort_unstable();
    let mut merged: Vec<(usize, usize, usize)> = Vec::new();
    for (i, j, n) in found {
        match merged.last_mut() {
            Some(last) if last.0 + last.2 == i && last.1 + last.2 == j => last.2 += n,
            _ => merged.push((i, j, n)),
        }
    }
    merged
}

pub fn ratio<T: Eq + Hash>(a: &[T], b: &[T]) -> f64 {
    if a.is_empty() && b.is_empty() {
        return 1.0;
    }
    let same: usize = matching_blocks(a, b).iter().map(|m| m.2).sum();
    2.0 * same as f64 / (a.len() + b.len()) as f64
}

#[derive(PartialEq, Debug, Clone, Copy)]
pub enum Tag {
    Equal,
    Replace,
    Delete,
    Insert,
}

/// (tag, i1, i2, j1, j2)
pub fn opcodes<T: Eq + Hash>(a: &[T], b: &[T]) -> Vec<(Tag, usize, usize, usize, usize)> {
    let (mut i, mut j, mut out) = (0, 0, Vec::new());
    for (ai, bj, n) in matching_blocks(a, b).into_iter().chain([(a.len(), b.len(), 0)]) {
        let tag = match (i < ai, j < bj) {
            (true, true) => Some(Tag::Replace),
            (true, false) => Some(Tag::Delete),
            (false, true) => Some(Tag::Insert),
            _ => None,
        };
        if let Some(tag) = tag {
            out.push((tag, i, ai, j, bj));
        }
        (i, j) = (ai + n, bj + n);
        if n > 0 {
            out.push((Tag::Equal, ai, i, bj, j));
        }
    }
    out
}
