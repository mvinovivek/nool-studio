//! The second on-computer reader: the Tesseract program, shipped beside the app and run once per page.
use crate::checks::Seen;
use std::collections::BTreeMap;
use std::io::Write;
use std::os::windows::process::CommandExt;
use std::path::PathBuf;
use std::process::{Command, Stdio};

const NO_WINDOW: u32 = 0x0800_0000;

pub struct Tesseract {
    /// Holds tesseract.exe, its libraries and tessdata/.
    dir: PathBuf,
}

impl Tesseract {
    pub fn load(dir: PathBuf) -> Result<Tesseract, String> {
        if dir.join("tesseract.exe").exists() {
            Ok(Tesseract { dir })
        } else {
            Err("Tesseract is missing from this copy of the app, choose PaddleOCR".into())
        }
    }

    /// The lines of a page image, with their boxes.
    pub fn read(&self, png: &[u8]) -> Result<Vec<Seen>, String> {
        let fail = |e: std::io::Error| format!("cannot run Tesseract: {e}");
        // relative paths from its own folder: Tesseract cannot take every folder name as an argument
        let mut child = Command::new(self.dir.join("tesseract.exe"))
            .current_dir(&self.dir)
            .args(["-", "stdout", "-l", "tam+eng", "--tessdata-dir", "tessdata", "-c", "tessedit_create_tsv=1"])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .creation_flags(NO_WINDOW)
            .spawn()
            .map_err(fail)?;
        child.stdin.take().ok_or("Tesseract has no input")?.write_all(png).map_err(fail)?;
        let done = child.wait_with_output().map_err(fail)?;
        if !done.status.success() {
            return Err("Tesseract could not read this page".into());
        }
        Ok(lines(&String::from_utf8_lossy(&done.stdout)))
    }
}

/// Tesseract's table of words, gathered back into its lines.
fn lines(tsv: &str) -> Vec<Seen> {
    let mut found: BTreeMap<[u32; 4], (Seen, f32)> = BTreeMap::new();
    for row in tsv.lines().skip(1) {
        let c: Vec<&str> = row.split('\t').collect();
        if c.len() != 12 || c[0] != "5" || c[11].trim().is_empty() {
            continue;
        }
        let n = |i: usize| c[i].parse::<u32>().unwrap_or(0);
        let [x, y, w, h] = [n(6), n(7), n(8), n(9)].map(|v| v as f32);
        let conf = c[10].parse::<f32>().unwrap_or(0.0).max(0.0) / 100.0;
        let (line, words) = found
            .entry([n(1), n(2), n(3), n(4)])
            .or_insert_with(|| (Seen { rect: [x, y, x + w, y + h], t: String::new(), conf: 0.0 }, 0.0));
        line.rect = [line.rect[0].min(x), line.rect[1].min(y), line.rect[2].max(x + w), line.rect[3].max(y + h)];
        if !line.t.is_empty() {
            line.t.push(' ');
        }
        line.t.push_str(c[11].trim());
        line.conf += conf;
        *words += 1.0;
    }
    found.into_values().map(|(mut line, words)| {
        line.conf /= words;
        line
    }).collect()
}

#[cfg(test)]
mod tests {
    #[test]
    fn gathers_words_into_lines() {
        let tsv = "level\tpage\tblock\tpar\tline\tword\tleft\ttop\twidth\theight\tconf\ttext\r\n\
                   4\t1\t1\t1\t1\t0\t10\t10\t90\t20\t-1\t\r\n\
                   5\t1\t1\t1\t1\t1\t10\t10\t40\t20\t90\tமுருகன்\r\n\
                   5\t1\t1\t1\t1\t2\t60\t12\t40\t20\t70\tதுணை\r\n\
                   5\t1\t1\t1\t2\t1\t10\t40\t40\t20\t80\tவேல்\r\n";
        let got = super::lines(tsv);
        assert_eq!(got.len(), 2);
        assert_eq!((got[0].t.as_str(), got[0].rect), ("முருகன் துணை", [10.0, 10.0, 100.0, 32.0]));
        assert!((got[0].conf - 0.8).abs() < 1e-6);
    }

    /// Reads a folder of page images with the shipped program, for comparing readers.
    /// NOOL_PNG=<folder of page PNGs> NOOL_OUT=<folder for the JSON>
    #[test]
    #[ignore = "needs page images"]
    fn read_folder() {
        let dir = |name| std::path::PathBuf::from(std::env::var_os(name).expect(name));
        let (png, out) = (dir("NOOL_PNG"), dir("NOOL_OUT"));
        std::fs::create_dir_all(&out).unwrap();
        let program = super::Tesseract::load(dir("CARGO_MANIFEST_DIR").join("resources/tesseract")).unwrap();
        for entry in std::fs::read_dir(png).unwrap() {
            let path = entry.unwrap().path();
            if path.extension().is_some_and(|x| x == "png") {
                let seen = program.read(&std::fs::read(&path).unwrap()).unwrap();
                let name = path.file_stem().unwrap().to_string_lossy().into_owned();
                std::fs::write(out.join(format!("{name}.json")), serde_json::to_vec(&serde_json::json!({"lines": seen})).unwrap()).unwrap();
            }
        }
    }
}
