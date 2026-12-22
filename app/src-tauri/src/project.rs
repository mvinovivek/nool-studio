//! A project is one ordinary folder, so it can be copied, moved or backed up as a whole.
//!
//! ```text
//! <name>/
//!   project.json   what the project is and how far the work has got
//!   book.pdf       a copy of the scan, never changed
//!   pages/         page pictures, made again from book.pdf whenever needed
//!   ocr/           text read by the OCR engines (to come)
//!   review/        the person's corrections (to come)
//!   history/       earlier versions of project.json
//!   exports/       finished Word and PDF files (to come)
//!   README.txt
//! ```
//! The work is recorded per page. Parts are only a way of looking at it, so their size can change at any time.
use pdfium_render::prelude::*;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::BTreeSet;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

const FORMAT: u32 = 1;
/// Width of a page image in pixels: about 300 dpi for a book page, the size the OCR trials used.
const PAGE_WIDTH: i32 = 2400;
const HISTORY_KEPT: usize = 100;
const BACKED_UP: [&str; 4] = ["ocr", "review", "history", "exports"];
const README: &str = "Nool Studio project / நூல் ஸ்டுடியோ திட்டம்\r\n\r\n\
This folder holds your work on one book. Open it from Nool Studio.\r\n\
Please do not rename, edit or delete the files inside.\r\n\
இந்தக் கோப்புறையில் உங்கள் வேலை உள்ளது. உள்ளே உள்ள கோப்புகளை மாற்றவோ நீக்கவோ வேண்டாம்.\r\n";

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Project {
    pub format: u32,
    pub name: String,
    /// Seconds since 1970.
    pub created: u64,
    pub pages: u32,
    pub part_size: u32,
    /// Page last looked at, from 1.
    pub current: u32,
    /// Pages the person has marked as checked.
    pub checked: BTreeSet<u32>,
    /// Empty for a project made from text without a scan.
    pub pdf_sha256: String,
    /// "scan": the app reads the PDF. "text": the person brought their own text.
    #[serde(default = "scan")]
    pub kind: String,
    /// Pages checked when the last backup was made.
    #[serde(default)]
    pub backed_up: u32,
}

fn scan() -> String {
    "scan".into()
}

type Result<T> = std::result::Result<T, String>;

fn text<E: std::fmt::Display>(what: &str) -> impl Fn(E) -> String + '_ {
    move |e| format!("{what}: {e}")
}

fn now_millis() -> u128 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis()).unwrap_or(0)
}

/// Write beside, flush to disk, then rename: a crash or power cut leaves the old file or the new one, never half.
pub fn write_safely(path: &Path, bytes: &[u8]) -> Result<()> {
    let part = path.with_extension("saving");
    let save = || -> std::io::Result<()> {
        let mut file = fs::File::create(&part)?;
        file.write_all(bytes)?;
        file.sync_all()?;
        fs::rename(&part, path)
    };
    save().map_err(text("cannot save"))
}

fn hash(bytes: &[u8]) -> String {
    Sha256::digest(bytes).iter().map(|b| format!("{b:02x}")).collect()
}

/// A name Windows accepts as a folder. Tamil stays as it is.
pub fn folder_name(name: &str) -> Result<String> {
    let cleaned: String = name.chars().filter(|c| !c.is_control() && !"<>:\"/\\|?*".contains(*c)).take(80).collect();
    let cleaned = cleaned.trim().trim_end_matches(['.', ' ']).to_string();
    let stem = cleaned.split('.').next().unwrap_or("").to_ascii_uppercase();
    let reserved = ["CON", "PRN", "AUX", "NUL"].contains(&stem.as_str())
        || (stem.len() == 4 && (stem.starts_with("COM") || stem.starts_with("LPT")) && stem.ends_with(|c: char| c.is_ascii_digit()));
    if cleaned.is_empty() || reserved {
        Err("please choose another project name".into())
    } else {
        Ok(cleaned)
    }
}

/// Make `parent/name` from a PDF. It is built under a temporary name, so a failure leaves nothing half made.
#[cfg(test)]
pub fn create(pdfium: &Pdfium, parent: &Path, name: &str, pdf: &Path, part_size: u32) -> Result<(PathBuf, Project)> {
    build(pdfium, parent, name, Some(pdf), None, part_size)
}

/// Make a project from the PDF, from text the person has, or both.
pub fn build(pdfium: &Pdfium, parent: &Path, name: &str, pdf: Option<&Path>, text_in: Option<&str>, part_size: u32) -> Result<(PathBuf, Project)> {
    let name = folder_name(name)?;
    let dir = parent.join(&name);
    if dir.exists() {
        return Err(format!("there is already a folder called \"{name}\" here; choose another name, or open that project"));
    }
    if text_in.is_some_and(|t| !crate::source::has_tamil(t)) {
        return Err("there is no Tamil in that text".into());
    }
    let bytes = pdf.map(|p| fs::read(p).map_err(text("cannot read the PDF"))).transpose()?;
    let pages = match (&bytes, text_in) {
        (Some(b), _) => pdfium.load_pdf_from_byte_slice(b, None).map_err(text("this PDF cannot be opened"))?.pages().len() as u32,
        (None, Some(t)) => crate::source::cut(t).len() as u32,
        (None, None) => return Err("choose a PDF or give some text".into()),
    };
    if pages == 0 {
        return Err("this PDF has no pages".into());
    }
    let project = Project {
        format: FORMAT,
        name: name.clone(),
        created: (now_millis() / 1000) as u64,
        pages,
        part_size: part_size.clamp(1, 500),
        current: 1,
        checked: BTreeSet::new(),
        pdf_sha256: bytes.as_deref().map(hash).unwrap_or_default(),
        kind: if text_in.is_some() { "text".into() } else { scan() },
        backed_up: 0,
    };
    let building = parent.join(format!("{name}.creating-{}", now_millis()));
    let build = || -> Result<()> {
        for sub in ["pages"].iter().chain(BACKED_UP.iter()) {
            fs::create_dir_all(building.join(sub)).map_err(text("cannot make the project folder"))?;
        }
        if let Some(bytes) = &bytes {
            write_safely(&building.join("book.pdf"), bytes)?;
        }
        if let Some(t) = text_in {
            write_safely(&building.join("source.txt"), t.as_bytes())?;
        }
        write_safely(&building.join("README.txt"), README.as_bytes())?;
        save(&building, &project, true)?;
        fs::rename(&building, &dir).map_err(text("cannot make the project folder"))
    };
    if let Err(e) = build() {
        let _ = fs::remove_dir_all(&building); // only ever the folder made a moment ago
        return Err(e);
    }
    // read-only, so the original scan is not saved over by accident
    if let Ok(meta) = fs::metadata(dir.join("book.pdf")) {
        let mut p = meta.permissions();
        p.set_readonly(true);
        let _ = fs::set_permissions(dir.join("book.pdf"), p);
    }
    Ok((dir, project))
}

fn to_json(project: &Project) -> Result<Vec<u8>> {
    serde_json::to_vec_pretty(project).map_err(text("cannot save"))
}

fn parse(path: &Path) -> Option<Project> {
    serde_json::from_slice(&fs::read(path).ok()?).ok()
}

/// Earlier versions, oldest first.
fn history(dir: &Path) -> Vec<PathBuf> {
    let mut files: Vec<PathBuf> = fs::read_dir(dir.join("history")).into_iter().flatten().flatten()
        .map(|e| e.path())
        .filter(|p| p.file_name().is_some_and(|n| n.to_string_lossy().starts_with("project-")))
        .collect();
    files.sort();
    files
}

/// Open a project folder. The second value is a message for the person when something had to be repaired.
pub fn open(dir: &Path) -> Result<(Project, Option<String>)> {
    let file = dir.join("project.json");
    let (project, note) = match parse(&file) {
        Some(p) => (p, None),
        None => {
            let earlier = history(dir).iter().rev().find_map(|f| parse(f));
            let Some(p) = earlier else {
                return Err("this folder is not a Nool Studio project (no readable project.json)".into());
            };
            // keep the damaged file for whoever wants to look, then put the good one back
            let _ = fs::copy(&file, dir.join("history").join(format!("damaged-{}.json", now_millis())));
            write_safely(&file, &to_json(&p)?)?;
            (p, Some("The project file was damaged. The last good copy has been restored.".to_string()))
        }
    };
    if project.format > FORMAT {
        return Err("this project was made by a newer Nool Studio; please update the app".into());
    }
    if !project.pdf_sha256.is_empty() {
        let pdf = fs::read(dir.join("book.pdf")).map_err(text("the book's PDF is missing from the project folder"))?;
        if hash(&pdf) != project.pdf_sha256 {
            return Err("book.pdf in this folder has been changed; restore it from a backup".into());
        }
    }
    Ok((project, note))
}

/// Save. When `record` is set (the work changed, not just the page in view) a copy also goes to history,
/// so the newest entry there always matches the latest work.
pub fn save(dir: &Path, project: &Project, record: bool) -> Result<()> {
    let json = to_json(project)?;
    write_safely(&dir.join("project.json"), &json)?;
    if record {
        fs::create_dir_all(dir.join("history")).map_err(text("cannot save"))?;
        let mut stamp = now_millis();
        while dir.join(format!("history/project-{stamp:015}.json")).exists() {
            stamp += 1;
        }
        write_safely(&dir.join(format!("history/project-{stamp:015}.json")), &json)?;
        let old = history(dir);
        for f in old.iter().take(old.len().saturating_sub(HISTORY_KEPT)) {
            let _ = fs::remove_file(f);
        }
    }
    Ok(())
}

/// PNG of one page, made on first use and kept.
pub fn page_png(pdfium: &Pdfium, dir: &Path, pages: u32, page: u32) -> Result<Vec<u8>> {
    if page < 1 || page > pages {
        return Err(format!("there is no page {page}"));
    }
    let file = dir.join("pages").join(format!("p{page:04}.png"));
    if let Ok(bytes) = fs::read(&file) {
        return Ok(bytes);
    }
    let pdf = pdfium.load_pdf_from_file(&dir.join("book.pdf"), None).map_err(text("cannot open the book's PDF"))?;
    let rendered = pdf.pages().get((page - 1) as _).map_err(text("cannot read the page"))?
        .render_with_config(&PdfRenderConfig::new().set_target_width(PAGE_WIDTH))
        .map_err(text("cannot draw the page"))?
        .as_image()
        .map_err(text("cannot draw the page"))?;
    let mut png = std::io::Cursor::new(Vec::new());
    rendered.into_luma8().write_to(&mut png, image::ImageFormat::Png).map_err(text("cannot draw the page"))?;
    fs::create_dir_all(dir.join("pages")).map_err(text("cannot save"))?;
    write_safely(&file, png.get_ref())?;
    Ok(png.into_inner())
}

fn add_to_zip(zip: &mut zip::ZipWriter<fs::File>, dir: &Path, relative: &str) -> Result<()> {
    let path = dir.join(relative);
    if path.is_dir() {
        for entry in fs::read_dir(&path).map_err(text("cannot back up"))? {
            let name = entry.map_err(text("cannot back up"))?.file_name().to_string_lossy().into_owned();
            add_to_zip(zip, dir, &format!("{relative}/{name}"))?;
        }
    } else if path.is_file() {
        let options = zip::write::SimpleFileOptions::default();
        zip.start_file(relative, options).map_err(text("cannot back up"))?;
        std::io::copy(&mut fs::File::open(&path).map_err(text("cannot back up"))?, zip).map_err(text("cannot back up"))?;
    }
    Ok(())
}

/// One zip with everything that cannot be made again. Unzip it and open the folder to get the project back.
pub fn backup(dir: &Path, to: &Path) -> Result<()> {
    let inside = to.parent().and_then(|p| p.canonicalize().ok())
        .zip(dir.canonicalize().ok())
        .is_some_and(|(p, d)| p.starts_with(d));
    if inside {
        return Err("save the backup outside the project folder, ideally on another drive".into());
    }
    let part = to.with_extension("saving");
    let mut zip = zip::ZipWriter::new(fs::File::create(&part).map_err(text("cannot back up"))?);
    for name in ["project.json", "book.pdf", "source.txt", "README.txt"].iter().chain(BACKED_UP.iter()) {
        add_to_zip(&mut zip, dir, name)?;
    }
    zip.finish().map_err(text("cannot back up"))?.sync_all().map_err(text("cannot back up"))?;
    fs::rename(&part, to).map_err(text("cannot back up"))
}

/// Unpack a backup into a new folder under `parent`. Nothing existing is replaced.
pub fn restore(zip_file: &Path, parent: &Path) -> Result<PathBuf> {
    let fail = |e: &dyn std::fmt::Display| format!("cannot restore this backup: {e}");
    let mut zip = zip::ZipArchive::new(fs::File::open(zip_file).map_err(|e| fail(&e))?).map_err(|e| fail(&e))?;
    let project: Project = serde_json::from_reader(zip.by_name("project.json").map_err(|_| "this zip is not a Nool Studio backup")?)
        .map_err(|e| fail(&e))?;
    let name = folder_name(&project.name)?;
    let dir = (1..100)
        .map(|n| parent.join(if n == 1 { name.clone() } else { format!("{name} ({n})") }))
        .find(|d| !d.exists())
        .ok_or("too many copies of this project here")?;
    let building = parent.join(format!("{name}.restoring-{}", now_millis()));
    // extract() refuses paths that would leave the folder
    let done = zip.extract(&building).map_err(|e| fail(&e))
        .and_then(|()| open(&building).map(|_| ()))
        .and_then(|()| fs::rename(&building, &dir).map_err(|e| fail(&e)));
    if let Err(e) = done {
        let _ = fs::remove_dir_all(&building);
        return Err(e);
    }
    Ok(dir)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn folder_names() {
        assert_eq!(folder_name("  திருமுறை 4: பாடல்.  ").unwrap(), "திருமுறை 4 பாடல்");
        assert_eq!(folder_name("..\\..\\x").unwrap(), "....x");
        for bad in ["", "  ", "..", "CON", "com1.txt", "???"] {
            assert!(folder_name(bad).is_err(), "{bad:?} was accepted");
        }
    }

    /// Needs a PDF: set NOOL_TEST_PDF. Uses the PDFium library in resources/.
    #[test]
    fn work_survives_mistakes() {
        let sample = PathBuf::from(std::env::var_os("NOOL_TEST_PDF").expect("set NOOL_TEST_PDF to a PDF with 2+ pages"));
        let pdfium = crate::test_pdfium();
        let root = std::env::temp_dir().join(format!("nool-test-{}", now_millis()));
        fs::create_dir_all(&root).unwrap();

        let (dir, mut project) = create(&pdfium, &root, "என் நூல்", &sample, 10).expect("create");
        assert!(create(&pdfium, &root, "என் நூல்", &sample, 10).is_err(), "must not overwrite a project");
        let png = page_png(&pdfium, &dir, project.pages, 2).expect("render");
        assert_eq!(image::load_from_memory(&png).unwrap().width(), PAGE_WIDTH as u32);
        assert!(page_png(&pdfium, &dir, project.pages, project.pages + 1).is_err());

        project.checked.insert(1);
        save(&dir, &project, true).unwrap();
        project.part_size = 20;
        save(&dir, &project, true).unwrap();
        assert_eq!(open(&dir).unwrap(), (project.clone(), None));

        // a damaged project file comes back from history
        fs::write(dir.join("project.json"), "{ half a fi").unwrap();
        let (restored, note) = open(&dir).expect("recover");
        assert!(restored == project && note.is_some(), "nothing may be lost");

        // the folder can be moved
        let moved = root.join("moved");
        fs::rename(&dir, &moved).unwrap();
        assert!(open(&moved).is_ok());

        // backups refuse to sit inside the project, and hold the work but not the page pictures
        assert!(backup(&moved, &moved.join("b.zip")).is_err());
        backup(&moved, &root.join("b.zip")).unwrap();
        let mut zip = zip::ZipArchive::new(fs::File::open(root.join("b.zip")).unwrap()).unwrap();
        let names: Vec<String> = zip.file_names().map(String::from).collect();
        assert!(names.contains(&"book.pdf".to_string()) && names.contains(&"project.json".to_string()));
        assert!(!names.iter().any(|n| n.starts_with("pages/")));
        let unzipped = root.join("unzipped");
        zip.extract(&unzipped).unwrap();
        assert!(open(&unzipped).unwrap().0.checked.contains(&1), "a backup must open again");

        // restoring makes a new folder and leaves the others alone
        let first = restore(&root.join("b.zip"), &root).unwrap();
        let second = restore(&root.join("b.zip"), &root).unwrap();
        assert!(first != second && open(&second).unwrap().0.checked.contains(&1));
        assert!(restore(&dir.join("nothing.zip"), &root).is_err());

        crate::remove_test_folder(&root);
    }
}
