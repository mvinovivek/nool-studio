//! Which word did someone mean, typing Tamil by sound? "amma" spells அம்ம, but அம்மா is meant far more often.
//! Words that sound alike share a key; the word list ranks them.
use crate::lexicon::unzip;
use std::collections::HashMap;
use std::path::Path;

/// Letters that English typing cannot tell apart are written one way.
fn key(word: &str) -> String {
    word.chars().filter_map(|c| match c {
        'ா' => None,
        'ீ' => Some('ி'),
        'ூ' => Some('ு'),
        'ே' => Some('ெ'),
        'ோ' => Some('ொ'),
        'ஆ' => Some('அ'),
        'ஈ' => Some('இ'),
        'ஊ' => Some('உ'),
        'ஏ' => Some('எ'),
        'ஓ' => Some('ஒ'),
        'ண' | 'ந' => Some('ன'),
        'ள' | 'ழ' => Some('ல'),
        'ற' => Some('ர'),
        'த' => Some('ட'),
        'ஸ' => Some('ச'),
        other => Some(other),
    }).collect()
}

pub struct Index(HashMap<String, Vec<(u64, String)>>);

impl Index {
    pub fn load(resources: &Path) -> Result<Index, String> {
        Ok(Index::from(&unzip(&resources.join("words.tsv.gz"))?))
    }

    fn from(table: &str) -> Index {
        let mut map: HashMap<String, Vec<(u64, String)>> = HashMap::new();
        for line in table.lines() {
            let mut f = line.split('\t');
            let (Some(word), Some(times), Some(dictionary)) = (f.next(), f.next(), f.next()) else { continue };
            let times: u64 = times.parse().unwrap_or(0);
            if times >= 5 || dictionary == "1" {
                map.entry(key(word)).or_default().push((times, word.to_string()));
            }
        }
        for words in map.values_mut() {
            words.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
        }
        Index(map)
    }

    /// Up to six words that sound like `spelled`, the likeliest first. What was spelled stays first when it is
    /// a word that is not far rarer than the others.
    pub fn like(&self, spelled: &str) -> Vec<String> {
        let Some(words) = self.0.get(&key(spelled)) else { return Vec::new() };
        let mut out: Vec<&(u64, String)> = words.iter().take(6).collect();
        if let Some(own) = words.iter().find(|w| w.1 == spelled) {
            if own.0 * 10 >= out[0].0 {
                out.retain(|w| w.1 != spelled);
                out.insert(0, own);
                out.truncate(6);
            }
        }
        out.into_iter().map(|w| w.1.clone()).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn picks_the_likely_word() {
        let index = Index::from("அம்ம\t10\t0\nஅம்மா\t900\t0\nகல்\t300\t0\nகால்\t500\t0\nகள்\t700\t0\nவணக்கம்\t50\t0\nரரர\t1\t0\n");
        assert_eq!(index.like("அம்ம"), ["அம்மா", "அம்ம"]);
        assert_eq!(index.like("கல்")[0], "கல்"); // a common word as typed is left alone
        assert_eq!(index.like("வனக்கம்"), ["வணக்கம்"]);
        assert!(index.like("ரரர").is_empty());
    }

    /// The shipped list: what a person types should come out as they mean it.
    #[test]
    fn shipped_list_reads_everyday_words() {
        let index = Index::load(&Path::new(env!("CARGO_MANIFEST_DIR")).join("resources")).unwrap();
        for (spelled, meant) in [("அம்ம", "அம்மா"), ("வனக்கம்", "வணக்கம்"), ("தமிழ்", "தமிழ்"), ("முருகன்", "முருகன்"), ("பழனி", "பழனி")] {
            let got = index.like(spelled);
            println!("{spelled}: {got:?}");
            assert_eq!(got.first().map(String::as_str), Some(meant), "{spelled}");
        }
    }
}
