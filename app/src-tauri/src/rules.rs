//! The straight lines printed on a page: the one under the running header and the short one above the footnotes.
//! They say where the page's parts are more surely than the words do, and how far the scan is tilted.
use crate::checks::{Line, Seen, Word};
use image::GrayImage;
use regex::Regex;
use std::sync::LazyLock;

/// Widest tilt looked for: 4 in 100, a little over 2 degrees.
const MAX_TILT: i32 = 20;
const STEP: f32 = 0.002;

/// Heights are where the line would meet the left edge of the page, in page-image pixels.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rules {
    /// How far the page's lines fall for each pixel to the right.
    pub slope: f32,
    pub header: Option<f32>,
    pub notes: Option<f32>,
}

impl Rules {
    /// The middle of a box, as if the page were straight; compare with `header` and `notes`.
    pub fn level(&self, r: &[f32; 4]) -> f32 {
        (r[1] + r[3]) / 2.0 - self.slope * (r[0] + r[2]) / 2.0
    }

    /// The height of the letters: an upright box around a tilted line is taller than the line.
    pub fn height(&self, r: &[f32; 4]) -> f32 {
        let full = r[3] - r[1];
        (full - self.slope.abs() * (r[2] - r[0])).max(full * 0.3)
    }

    /// How far to the right the left margin has wandered at this height, on a tilted page.
    pub fn drift(&self, r: &[f32; 4]) -> f32 {
        -self.slope * (r[1] + r[3]) / 2.0
    }

    pub fn in_notes(&self, r: &[f32; 4]) -> bool {
        self.notes.is_some_and(|y| self.level(r) > y)
    }
}

struct Run {
    slope: f32,
    y: f32,
    from: f32,
    to: f32,
}

pub fn find(page: &GrayImage) -> Rules {
    // a small copy where a cell is dark if anything in it is
    let cell = (page.width() / 800).max(1);
    let (w, h) = ((page.width() / cell) as i32, (page.height() / cell) as i32);
    if w < 100 || h < 100 {
        return Rules::default();
    }
    let mut ink = vec![false; (w * h) as usize];
    for (x, y, p) in page.enumerate_pixels() {
        let (cx, cy) = ((x / cell) as i32, (y / cell) as i32);
        if p.0[0] < 140 && cx < w && cy < h {
            ink[(cy * w + cx) as usize] = true;
        }
    }
    let dark = |x: i32, y: i32| y >= 0 && y < h && ink[(y * w + x) as usize];
    let mut runs: Vec<Run> = Vec::new();
    for t in -MAX_TILT..=MAX_TILT {
        let slope = t as f32 * STEP;
        let fall: Vec<i32> = (0..w).map(|x| (slope * x as f32).round() as i32).collect();
        for y in -h / 25..h + h / 25 {
            let (mut from, mut last) = (-1, -10);
            let mut best = (0, 0);
            for x in 0..w {
                let row = y + fall[x as usize];
                if dark(x, row) || dark(x, row + 1) {
                    if x - last > 3 {
                        from = x;
                    }
                    last = x;
                    if last - from > best.1 - best.0 {
                        best = (from, last);
                    }
                }
            }
            if best.1 - best.0 < w * 3 / 10 {
                continue;
            }
            // a printed line has white beside it; a row of letters or a dark edge has not
            let beside = |off: i32| (best.0..best.1).filter(|&x| dark(x, y + fall[x as usize] + off)).count() as f32 / (best.1 - best.0) as f32;
            let (above, below) = (beside(-4), beside(5));
            if above.min(below) < 0.15 && above.max(below) < 0.5 {
                runs.push(Run { slope, y: y as f32, from: best.0 as f32, to: best.1 as f32 });
            }
        }
    }
    let long = |r: &Run| r.to - r.from;
    let (w, h, scale) = (w as f32, h as f32, cell as f32);
    // where it is halfway along, which hardly depends on the tilt tried
    let middle = |r: &Run| r.y + r.slope * (r.from + r.to) / 2.0;
    let header = runs.iter().filter(|r| middle(r) < 0.12 * h && long(r) > 0.45 * w).max_by(|a, b| long(a).total_cmp(&long(b)));
    let full = header.map_or(0.8 * w, |r| long(r));
    let floor = header.map_or(0.0, |r| r.y + 0.03 * h);
    // the footnote line is short and starts at the left margin
    let mut short: Vec<&Run> = runs.iter()
        .filter(|r| r.y > floor && long(r) < 0.8 * full && r.from < 0.2 * w && middle(r) < 0.97 * h)
        .filter(|r| header.is_none_or(|top| (r.slope - top.slope).abs() < 0.008))
        .collect();
    short.sort_by(|a, b| middle(a).total_cmp(&middle(b)));
    // of the many traces of the topmost one, keep the longest
    let notes = short.first().map(|top| middle(top)).and_then(|y| {
        short.iter().filter(|r| middle(r) < y + 6.0).max_by(|a, b| long(a).total_cmp(&long(b)))
    });
    let slope = header.or(notes.copied()).map_or(0.0, |r| r.slope);
    let at_edge = |r: &Run| (middle(r) - slope * (r.from + r.to) / 2.0) * scale;
    Rules { slope, header: header.map(at_edge), notes: notes.map(|r| at_edge(r)) }
}

static MARK: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^([*+†‡※xX×]{1,3}|[Oo0○](?:\s|$))(?:\s|$|[^\sa-zA-Z*+])?").expect("pattern"));
static NUMBER: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\d{1,2}$").expect("pattern"));

fn mark_of(text: &str) -> Option<String> {
    MARK.captures(text.trim_start()).map(|c| c[1].trim_end().replace(['X', '×'], "x").replace(['o', '0', '○'], "O"))
}

/// Put back the *, + or x that opens a footnote where the text lost it or made it a number.
/// The readers on this computer see it, standing alone at the left margin.
pub fn mark_notes(lines: &mut [Line], readings: [&[Seen]; 2], rules: &Rules) {
    let noted = readings.iter().flat_map(|r| r.iter()).filter(|s| rules.in_notes(&s.rect));
    let Some(left) = noted.map(|s| s.rect[0] - rules.drift(&s.rect)).min_by(f32::total_cmp) else {
        return;
    };
    for line in lines.iter_mut().filter(|l| rules.in_notes(&l.rect)) {
        let (level, height) = (rules.level(&line.rect), rules.height(&line.rect));
        if line.words.is_empty() {
            continue;
        }
        let seen = readings.iter().find_map(|r| {
            r.iter()
                .filter(|s| (rules.level(&s.rect) - level).abs() < 0.5 * height && s.rect[0] - rules.drift(&s.rect) - left < height)
                .find_map(|s| mark_of(&s.t).map(|m| (m, s.rect[0])))
        });
        let Some((mark, x)) = seen else { continue };
        line.rect[0] = line.rect[0].min(x);
        let first = &mut line.words[0];
        if NUMBER.is_match(&first.t) || mark_of(&first.t).is_some_and(|m| m == mark && first.t != mark && first.t.chars().count() == mark.chars().count()) {
            *first = Word { t: mark, ..Word::default() };
        } else if first.t.starts_with(&mark) && first.t != mark {
            first.t.drain(..mark.len()); // set apart from the first word, as printed
            line.words.insert(0, Word { t: mark, ..Word::default() });
        } else if mark_of(&first.t).is_none() {
            line.words.insert(0, Word { t: mark, ..Word::default() });
        }
    }
}

/// A small raised `+` or `++` is easily read as `†` or `**`. The footnotes on the same page print it larger:
/// if a word has a mark that no footnote has, and one footnote mark of that length has no word, it is that one.
pub fn mark_words(lines: &mut [Line], rules: &Rules) {
    static RAISED: LazyLock<Regex> = LazyLock::new(|| Regex::new("^([*+†‡]{1,3})[\u{b80}-\u{bff}]").expect("pattern"));
    let raised = |t: &str| RAISED.captures(t).map(|c| c[1].to_string());
    let length = |m: &str| m.chars().map(|c| if c == '‡' { 2 } else { 1 }).sum::<usize>();
    let notes: Vec<String> = lines.iter().filter(|l| rules.in_notes(&l.rect)).filter_map(|l| mark_of(&l.words.first()?.t)).collect();
    let used: Vec<String> = lines.iter().filter(|l| !rules.in_notes(&l.rect)).flat_map(|l| &l.words).filter_map(|w| raised(&w.t)).collect();
    for line in lines.iter_mut().filter(|l| !rules.in_notes(&l.rect)) {
        for word in &mut line.words {
            // a single * or + is read well in the text, and less well in the notes
            let Some(mark) = raised(&word.t).filter(|m| !notes.contains(m) && m != "*" && m != "+") else { continue };
            let mut fits: Vec<&String> = notes.iter().filter(|n| n.chars().all(|c| "*+".contains(c)) && length(n) == length(&mark) && !used.contains(n)).collect();
            fits.dedup();
            if let [only] = fits[..] {
                word.t = word.t.replacen(&mark, only, 1);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::Luma;

    /// A page with a header line, a footnote line and rows of short strokes for words, tilted by `slope`.
    fn page(slope: f32, notes: bool) -> GrayImage {
        let mut p = GrayImage::from_pixel(2400, 3800, Luma([255]));
        let mut draw = |x0: u32, x1: u32, y: u32, thick: u32| {
            for x in x0..x1 {
                for t in 0..thick {
                    p.put_pixel(x, (y as f32 + slope * x as f32) as u32 + t, Luma([0]));
                }
            }
        };
        draw(240, 1900, 250, 5);
        if notes {
            draw(240, 1340, 3000, 4);
        }
        for row in 0..25 {
            for word in 0..12 {
                draw(240 + word * 160, 350 + word * 160, 400 + row * 100, 40);
            }
        }
        p
    }

    #[test]
    fn finds_the_printed_lines_on_straight_and_tilted_pages() {
        for slope in [0.0, 0.012, -0.034] {
            let r = find(&page(slope, true));
            assert!((r.slope - slope).abs() < 0.004, "{slope}: {r:?}");
            assert!((r.header.unwrap() - 250.0).abs() < 15.0 && (r.notes.unwrap() - 3000.0).abs() < 15.0, "{slope}: {r:?}");
            assert_eq!(find(&page(slope, false)).notes, None);
        }
        assert_eq!(find(&GrayImage::from_pixel(2400, 3800, Luma([255]))), Rules::default());
    }

    #[test]
    fn a_lost_footnote_mark_comes_back() {
        let rules = Rules { notes: Some(3000.0), ..Rules::default() };
        let line = |x: f32, y: f32, t: &str| Line { rect: [x, y, 2100.0, y + 80.0], words: t.split(' ').map(|t| Word { t: t.into(), ..Word::default() }).collect(), ..Line::default() };
        let seen = |x: f32, y: f32, t: &str| Seen { rect: [x, y, x + 40.0, y + 60.0], t: t.into(), conf: 1.0 };
        let mut lines = vec![line(200.0, 2000.0, "பாடல் வரி"), line(200.0, 3100.0, "1 இந்த்ர தந்த்ரம்"), line(300.0, 3200.0, "சொற்கள்"), line(200.0, 3300.0, "பல மனதியர்")];
        mark_notes(&mut lines, [&[seen(200.0, 2010.0, "*"), seen(200.0, 3110.0, "*")], &[seen(200.0, 3310.0, "++ பல")]], &rules);
        let first: Vec<&str> = lines.iter().map(|l| l.words[0].t.as_str()).collect();
        assert_eq!(first, ["பாடல்", "*", "சொற்கள்", "++"]);
    }

    #[test]
    fn marks_in_the_text_follow_the_footnotes() {
        let rules = Rules { notes: Some(3000.0), ..Rules::default() };
        let line = |y: f32, t: &str| Line {
            rect: [200.0, y, 900.0, y + 80.0],
            words: t.split(' ').map(|t| Word { t: t.into(), ..Word::default() }).collect(),
            ..Line::default()
        };
        let read = |notes: &[&str]| {
            let mut lines = vec![line(500.0, "*குருதியில் முழுகிப்"), line(600.0, "†நிணமது பருகிப்"), line(700.0, "புய **முத் தார")];
            lines.extend(notes.iter().enumerate().map(|(n, t)| line(3100.0 + 90.0 * n as f32, t)));
            mark_words(&mut lines, &rules);
            [lines[0].words[0].t.clone(), lines[1].words[0].t.clone(), lines[2].words[1].t.clone()]
        };
        assert_eq!(read(&["* பேய்கள்", "+ மாமிசத்தை", "++ முருகனும்"]), ["*குருதியில்", "+நிணமது", "++முத்"]);
        assert_eq!(read(&["* பேய்கள்", "** முருகனும்", "++ வேறு"]), ["*குருதியில்", "†நிணமது", "**முத்"]);
        assert_eq!(read(&[]), ["*குருதியில்", "†நிணமது", "**முத்"]);
    }
}
