//! Read a run of pages: PaddleOCR here, Sarvam with the person's key, then the checks.
//! Every result is kept as soon as it arrives, so stopping (or a crash) loses nothing and costs nothing twice.
use crate::checks::{self, Seen};
use crate::layout;
use crate::lexicon::Lexicon;
use crate::paddle::Paddle;
use crate::project::{self, write_safely};
use crate::review;
use crate::rules::{self, Rules};
use crate::sarvam::{Sarvam, RUPEES_PER_PAGE};
use crate::source;
use crate::tesseract::Tesseract;
use pdfium_render::prelude::Pdfium;
use serde::Serialize;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

#[derive(Serialize, Debug, PartialEq)]
pub struct Plan {
    /// Cost of those, before GST.
    pub rupees: f64,
    /// Pages with no text yet.
    pub to_read: u32,
    /// Of those, pages that must be bought from Sarvam.
    pub to_pay: u32,
}

#[derive(Serialize, Clone)]
pub struct Progress {
    pub done: u32,
    pub total: u32,
    pub page: u32,
    pub step: &'static str,
}

fn sarvam_file(dir: &Path, page: u32) -> PathBuf {
    dir.join("ocr/sarvam").join(format!("p{page:04}.md"))
}

pub fn plan(dir: &Path, first: u32, last: u32) -> Plan {
    // a project with its own text never buys anything
    let own_text = dir.join("source.txt").exists();
    let unread: Vec<u32> = (first..=last).filter(|&p| !review::page_file(dir, p).exists()).collect();
    // a page already sent (it has a job number) is not charged again
    let to_pay = unread.iter().filter(|&&p| {
        let md = sarvam_file(dir, p);
        !own_text && !md.exists() && !md.with_extension("job").exists()
    });
    let to_pay = to_pay.count() as u32;
    Plan { rupees: f64::from(to_pay) * RUPEES_PER_PAGE, to_pay, to_read: unread.len() as u32 }
}

/// The engines, loaded when first needed.
pub struct Engines {
    pub resources: PathBuf,
    paddle: Option<Paddle>,
    tesseract: Option<Tesseract>,
    lexicon: Option<Lexicon>,
}

impl Engines {
    pub fn new(resources: PathBuf) -> Engines {
        Engines { resources, paddle: None, tesseract: None, lexicon: None }
    }
}

/// Which program reads the page on this computer, beside Sarvam.
#[derive(serde::Deserialize, Clone, Copy, Default, Debug, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Reader {
    #[default]
    Paddle,
    Tesseract,
    Both,
}

/// One reader's lines for a page, kept on disk so a page is read only once by each.
fn local_reading(engines: &mut Engines, dir: &Path, page: u32, png: &[u8], reader: Reader) -> Result<Vec<Seen>, String> {
    let folder = dir.join("ocr").join(if reader == Reader::Tesseract { "tesseract" } else { "paddle" });
    let kept = folder.join(format!("p{page:04}.json"));
    if let Some(seen) = std::fs::read(&kept).ok().and_then(|b| serde_json::from_slice(&b).ok()) {
        return Ok(seen);
    }
    let seen = if reader == Reader::Tesseract {
        if engines.tesseract.is_none() {
            engines.tesseract = Some(Tesseract::load(engines.resources.join("tesseract"))?);
        }
        engines.tesseract.as_ref().ok_or("Tesseract not loaded")?.read(png)?
    } else {
        if engines.paddle.is_none() {
            engines.paddle = Some(Paddle::load(&engines.resources.join("models"))?);
        }
        engines.paddle.as_mut().ok_or("OCR engine not loaded")?.read(png)?
    };
    std::fs::create_dir_all(&folder).map_err(|e| format!("cannot save: {e}"))?;
    write_safely(&kept, &serde_json::to_vec(&seen).map_err(|e| e.to_string())?)?;
    Ok(seen)
}

/// A page of the book as a PDF of its own, so Sarvam gets the scan at full quality.
fn one_page_pdf(pdfium: &Pdfium, dir: &Path, page: u32) -> Result<Vec<u8>, String> {
    let fail = |e: pdfium_render::prelude::PdfiumError| format!("cannot take out page {page}: {e}");
    let book = pdfium.load_pdf_from_file(&dir.join("book.pdf"), None).map_err(fail)?;
    let mut single = pdfium.create_new_pdf().map_err(fail)?;
    single.pages_mut().copy_page_from_document(&book, (page - 1) as _, 0).map_err(fail)?;
    single.save_to_bytes().map_err(fail)
}

#[allow(clippy::too_many_arguments)]
pub fn run(
    pdfium: &Mutex<Pdfium>,
    engines: &mut Engines,
    sarvam: Option<&Sarvam>,
    dir: &Path,
    pages: u32,
    first: u32,
    last: u32,
    reader: Reader,
    cancel: &AtomicBool,
    progress: impl Fn(Progress),
) -> Result<u32, String> {
    let todo: Vec<u32> = (first.max(1)..=last.min(pages)).filter(|&p| !review::page_file(dir, p).exists()).collect();
    let total = todo.len() as u32;
    for sub in ["ocr/sarvam"] {
        std::fs::create_dir_all(dir.join(sub)).map_err(|e| format!("cannot save: {e}"))?;
    }
    if engines.lexicon.is_none() {
        engines.lexicon = Some(Lexicon::load(&engines.resources)?);
    }
    // Pages are turned into text for review only at the end of the run, so that headers and verses can be told
    // apart across pages. What OCR answered is already on disk, so nothing is lost or bought again if this stops.
    let own = match std::fs::read_to_string(dir.join("source.txt")) {
        Ok(text) if dir.join("book.pdf").exists() => Own::Scan(source::Index::new(&text)),
        Ok(text) => Own::Pages(source::cut(&text)),
        Err(_) => Own::None,
    };
    let mut fresh: Vec<layout::Page> = Vec::new();
    let mut outcome = Ok(total);
    for (done, &page) in (0..).zip(&todo) {
        if cancel.load(Ordering::Relaxed) {
            outcome = Ok(done);
            break;
        }
        let step = |step| progress(Progress { done, total, page, step });
        let read = match &own {
            Own::Pages(chunks) => text_page(engines, dir, chunks, page).map(Some),
            _ => read_page(pdfium, engines, sarvam, &own, dir, pages, page, reader, cancel, &step),
        };
        match read {
            Ok(Some(p)) => fresh.push(p),
            Ok(None) => {
                outcome = Ok(done);
                break;
            }
            Err(e) => {
                outcome = Err(e);
                break;
            }
        }
    }
    layout::annotate(&mut fresh);
    for p in fresh {
        review::create(dir, p.number, p.lines)?;
    }
    outcome
}

/// Where the person's own text is, if they brought any.
enum Own {
    None,
    /// Text and scan: look each page up.
    Scan(source::Index),
    /// Text only, already cut into pages.
    Pages(Vec<String>),
}

fn text_page(engines: &mut Engines, dir: &Path, chunks: &[String], page: u32) -> Result<layout::Page, String> {
    let lexicon = engines.lexicon.as_mut().ok_or("word list not loaded")?;
    lexicon.approved = review::accepted(dir).into_iter().collect();
    let chunk = chunks.get(page as usize - 1).ok_or("there is no such page")?;
    let lines = source::check_text(lexicon, chunk);
    Ok(layout::Page { number: page, width: 100.0, height: 100.0, markdown: String::new(), lines, rules: Rules::default() })
}

/// One page: both readings, then the checks. None if the person pressed stop while waiting.
#[allow(clippy::too_many_arguments)]
fn read_page(
    pdfium: &Mutex<Pdfium>,
    engines: &mut Engines,
    sarvam: Option<&Sarvam>,
    own: &Own,
    dir: &Path,
    pages: u32,
    page: u32,
    reader: Reader,
    cancel: &AtomicBool,
    step: &impl Fn(&'static str),
) -> Result<Option<layout::Page>, String> {
    let locked = || pdfium.lock().map_err(|_| "PDF engine stopped, restart the app".to_string());

    step("reading here");
    let png = project::page_png(&*locked()?, dir, pages, page)?;
    let first = if reader == Reader::Tesseract { Reader::Tesseract } else { Reader::Paddle };
    let mut seen = local_reading(engines, dir, page, &png, first)?;
    if seen.is_empty() && first == Reader::Tesseract {
        // Tesseract sometimes finds nothing on a page it cannot lay out: use the other reader for it
        seen = local_reading(engines, dir, page, &png, Reader::Paddle)?;
    }
    let third = if reader == Reader::Both { local_reading(engines, dir, page, &png, Reader::Tesseract)? } else { Vec::new() };

    let text = match own {
        Own::Scan(index) => {
            step("finding your text");
            index.find(&seen)
        }
        _ => {
            step("Sarvam");
            let md = sarvam_file(dir, page);
            Some(match std::fs::read_to_string(&md) {
                Ok(text) => text,
                Err(_) => {
                    let sarvam = sarvam.ok_or("enter your Sarvam key first")?;
                    let pdf = one_page_pdf(&*locked()?, dir, page)?;
                    match sarvam.read(&pdf, &md, cancel) {
                        Err(e) if e == "stopped" => return Ok(None),
                        other => other?,
                    }
                }
            })
        }
    };

    step("checking");
    let lexicon = engines.lexicon.as_mut().ok_or("word list not loaded")?;
    lexicon.approved = review::accepted(dir).into_iter().collect();
    let picture = image::load_from_memory(&png).map_err(|e| e.to_string())?.into_luma8();
    let (width, height) = picture.dimensions();
    let rules = rules::find(&picture);
    let mut lines = match &text {
        Some(text) => checks::check_page(lexicon, &seen, &third, text, &rules),
        None => source::own_reading(&seen),
    };
    rules::mark_notes(&mut lines, [&seen, &third], &rules);
    rules::mark_words(&mut lines, &rules);
    let text = text.unwrap_or_default();
    Ok(Some(layout::Page { number: page, width: width as f32, height: height as f32, markdown: text, lines, rules }))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A project from the person's own text: found page by page inside it when there is a scan.
    #[test]
    fn own_text_is_matched_to_its_pages() {
        let sample = std::env::var_os("NOOL_TEST_PDF").expect("set NOOL_TEST_PDF");
        let md = std::env::var_os("NOOL_TEST_MD").expect("set NOOL_TEST_MD");
        let resources = Path::new(env!("CARGO_MANIFEST_DIR")).join("resources");
        let pdfium = Mutex::new(crate::test_pdfium());
        let root = std::env::temp_dir().join(format!("nool-text-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        let each: Vec<String> = (101..=104).map(|n| std::fs::read_to_string(Path::new(&md).join(format!("p{n:04}.md"))).unwrap()).collect();
        let whole = each.join("\n\n");
        let go = AtomicBool::new(false);
        let mut engines = Engines::new(resources);

        let (dir, p) = project::build(&pdfium.lock().unwrap(), &root, "with scan", Some(Path::new(&sample)), Some(&whole), 10).unwrap();
        assert_eq!(plan(&dir, 1, 4).to_pay, 0);
        // out of order on purpose: finding a page must not depend on the pages before it
        assert_eq!(run(&pdfium, &mut engines, None, &dir, p.pages, 3, 3, Reader::default(), &go, |_| {}), Ok(1));
        assert_eq!(run(&pdfium, &mut engines, None, &dir, p.pages, 1, 4, Reader::default(), &go, |_| {}), Ok(3));
        for page in 1..=4u32 {
            let view = review::view(&dir, page).unwrap().unwrap();
            let got: Vec<String> = view.lines.iter().flat_map(|l| l.words.iter().map(|w| checks::core(&w.t))).filter(|w| !w.is_empty()).collect();
            let want: Vec<String> = checks::sarvam_words(&each[page as usize - 1]).iter().map(|w| checks::core(w)).filter(|w| !w.is_empty()).collect();
            let found = want.iter().filter(|w| got.contains(w)).count() as f64 / want.len() as f64;
            let extra = got.iter().filter(|w| !want.contains(w)).count() as f64 / got.len() as f64;
            println!("page {page}: {:.1}% of its words found, {:.1}% from elsewhere", found * 100.0, extra * 100.0);
            assert!(found > 0.97 && extra < 0.07);
            // the edges of a page are where text gets lost without anyone noticing
            let body: Vec<&String> = want.iter().skip(3).collect();
            for w in body.iter().take(3).chain(body.iter().rev().take(3)) {
                assert!(got.contains(w), "page {page} lost {w}");
            }
        }

        let (dir, p) = project::build(&pdfium.lock().unwrap(), &root, "text only", None, Some(&whole), 10).unwrap();
        assert!(p.pdf_sha256.is_empty() && p.pages > 1 && project::open(&dir).is_ok());
        assert_eq!(run(&pdfium, &mut engines, None, &dir, p.pages, 1, p.pages, Reader::default(), &go, |_| {}), Ok(p.pages));
        let view = review::view(&dir, 1).unwrap().unwrap();
        let words: Vec<_> = view.lines.iter().flat_map(|l| &l.words).collect();
        println!("text only, page 1: {} words, {} flagged", words.len(), words.iter().filter(|w| w.level > 0).count());
        assert!(words.iter().any(|w| w.level > 0));
        crate::remove_test_folder(&root);
    }

    /// Reads a scan with the person's own text into a kept project folder, to look at the result and compare versions.
    /// NOOL_SCAN=<pdf> NOOL_SCAN_TEXT=<docx> NOOL_OUT=<folder>, and NOOL_PAGES=<first-last> to read only some.
    #[test]
    #[ignore = "needs a scan and its text"]
    fn read_scan() {
        let var = |name| PathBuf::from(std::env::var_os(name).expect(name));
        let out = var("NOOL_OUT");
        let dir = out.join("scan");
        let resources = Path::new(env!("CARGO_MANIFEST_DIR")).join("resources");
        let pdfium = Mutex::new(crate::test_pdfium());
        if !dir.exists() {
            let text = source::read_file(&var("NOOL_SCAN_TEXT")).unwrap();
            project::build(&pdfium.lock().unwrap(), &out, "scan", Some(&var("NOOL_SCAN")), Some(&text), 10).unwrap();
        }
        let (p, _) = project::open(&dir).unwrap();
        let range = std::env::var("NOOL_PAGES").unwrap_or(format!("1-{}", p.pages));
        let (first, last) = range.split_once('-').unwrap();
        let mut engines = Engines::new(resources.clone());
        let started = std::time::Instant::now();
        let read = run(&pdfium, &mut engines, None, &dir, p.pages, first.parse().unwrap(), last.parse().unwrap(), Reader::Both, &AtomicBool::new(false), |_| {});
        println!("{read:?} pages in {:?}", started.elapsed());
        for format in ["txt", "docx", "pdf"] {
            crate::export::export(&resources, &dir, "scan", p.pages, 0, format, "a5", "out").unwrap();
        }
    }

    /// The whole chain on a real PDF, with Sarvam's text already in place so nothing is bought.
    /// NOOL_TEST_PDF (2+ pages) and NOOL_TEST_MD (folder of p0101.md ...).
    #[test]
    fn reads_pages_without_buying_what_is_already_there() {
        let (Some(sample), Some(md)) = (std::env::var_os("NOOL_TEST_PDF"), std::env::var_os("NOOL_TEST_MD")) else {
            panic!("set NOOL_TEST_PDF and NOOL_TEST_MD");
        };
        let resources = Path::new(env!("CARGO_MANIFEST_DIR")).join("resources");
        let pdfium = Mutex::new(crate::test_pdfium());
        let root = std::env::temp_dir().join(format!("nool-ocr-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        let (dir, project) = project::create(&pdfium.lock().unwrap(), &root, "t", Path::new(&sample), 2).unwrap();
        std::fs::create_dir_all(dir.join("ocr/sarvam")).unwrap();
        for (page, name) in [(1, "p0101.md"), (2, "p0102.md")] {
            std::fs::copy(Path::new(&md).join(name), sarvam_file(&dir, page)).unwrap();
        }
        assert_eq!(plan(&dir, 1, 2), Plan { rupees: 0.0, to_read: 2, to_pay: 0 });
        assert_eq!(plan(&dir, 3, 4), Plan { rupees: 1.0, to_read: 2, to_pay: 2 });

        let mut engines = Engines::new(resources);
        let go = AtomicBool::new(false);
        let started = std::time::Instant::now();
        assert_eq!(run(&pdfium, &mut engines, None, &dir, project.pages, 1, 2, Reader::default(), &go, |_| {}), Ok(2));
        let view = review::view(&dir, 1).unwrap().unwrap();
        let words: Vec<_> = view.lines.iter().flat_map(|l| &l.words).collect();
        let flagged = words.iter().filter(|w| w.level > 0).count();
        println!("2 pages in {:?}; page 1: {} lines, {} words, {flagged} flagged", started.elapsed(), view.lines.len(), words.len());
        assert!(words.len() > 150 && flagged < words.len() / 4);
        assert_eq!(plan(&dir, 1, 2), Plan { rupees: 0.0, to_read: 0, to_pay: 0 });
        // without a key, a page that needs buying is refused with a clear message
        assert!(run(&pdfium, &mut engines, None, &dir, project.pages, 3, 3, Reader::default(), &go, |_| {}).is_err());

        // the same pages again with each of the other choices, on a fresh copy of the project
        for (reader, label) in [(Reader::Tesseract, "Tesseract"), (Reader::Both, "both")] {
            let (dir, project) = project::create(&pdfium.lock().unwrap(), &root, label, Path::new(&sample), 2).unwrap();
            std::fs::create_dir_all(dir.join("ocr/sarvam")).unwrap();
            for (page, name) in [(1, "p0101.md"), (2, "p0102.md")] {
                std::fs::copy(Path::new(&md).join(name), sarvam_file(&dir, page)).unwrap();
            }
            assert_eq!(run(&pdfium, &mut engines, None, &dir, project.pages, 1, 2, reader, &go, |_| {}), Ok(2));
            let view = review::view(&dir, 1).unwrap().unwrap();
            let words: Vec<_> = view.lines.iter().flat_map(|l| &l.words).collect();
            let flagged = words.iter().filter(|w| w.level > 0).count();
            println!("{label}, page 1: {} words, {flagged} flagged", words.len());
            assert!(words.len() > 150 && flagged < words.len() / 4);
            assert!(dir.join("ocr/tesseract/p0001.json").exists());
            assert_eq!(dir.join("ocr/paddle/p0001.json").exists(), reader == Reader::Both);
        }
        crate::remove_test_folder(&root);
    }
}
