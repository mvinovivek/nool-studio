mod checks;
mod difflib;
mod export;
mod layout;
mod lexicon;
mod ocr;
mod paddle;
mod project;
mod review;
mod rules;
mod sarvam;
mod source;
mod tesseract;
mod typing;

use pdfium_render::prelude::Pdfium;
use project::Project;
use serde::Serialize;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tauri::{ipc::Response, path::BaseDirectory, AppHandle, Emitter, Manager, State};

type Result<T> = std::result::Result<T, String>;

#[cfg(test)]
fn test_pdfium() -> Pdfium {
    use pdfium_render::prelude::PdfiumError;
    let dll = Path::new(env!("CARGO_MANIFEST_DIR")).join("resources/pdfium.dll");
    match Pdfium::bind_to_library(dll) {
        Ok(bindings) => Pdfium::new(bindings),
        Err(PdfiumError::PdfiumLibraryBindingsAlreadyInitialized) => Pdfium::default(), // another test bound it
        Err(e) => panic!("pdfium: {e}"),
    }
}

/// book.pdf is read-only, which stops Windows deleting it.
#[cfg(test)]
fn remove_test_folder(root: &Path) {
    for entry in std::fs::read_dir(root).into_iter().flatten().flatten() {
        let pdf = entry.path().join("book.pdf");
        if let Ok(meta) = std::fs::metadata(&pdf) {
            let mut p = meta.permissions();
            #[allow(clippy::permissions_set_readonly_false)]
            p.set_readonly(false);
            let _ = std::fs::set_permissions(&pdf, p);
        }
    }
    let _ = std::fs::remove_dir_all(root);
}

/// PDFium is not safe to call from two threads at once, hence the lock.
struct Pdf(Arc<Mutex<Pdfium>>);

/// The one open project. The web view never names a folder for page work, only this one is used.
#[derive(Default)]
struct Current(Mutex<Option<(PathBuf, Project)>>);

#[derive(Serialize)]
struct Opened {
    path: PathBuf,
    project: Project,
    note: Option<String>,
}

#[derive(Serialize)]
struct Recent {
    path: PathBuf,
    name: String,
    pages: u32,
    checked: usize,
    missing: bool,
}

fn recent_file(app: &AppHandle) -> Result<PathBuf> {
    let dir = app.path().app_local_data_dir().map_err(|e| e.to_string())?;
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    Ok(dir.join("recent.json"))
}

fn recent_paths(app: &AppHandle) -> Vec<PathBuf> {
    recent_file(app).ok().and_then(|f| std::fs::read(f).ok())
        .and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
}

fn set_recent(app: &AppHandle, paths: &[PathBuf]) -> Result<()> {
    project::write_safely(&recent_file(app)?, &serde_json::to_vec_pretty(paths).map_err(|e| e.to_string())?)
}

fn remember(app: &AppHandle, path: &Path) -> Result<()> {
    let mut paths = recent_paths(app);
    paths.retain(|p| p != path);
    paths.insert(0, path.to_path_buf());
    set_recent(app, &paths)
}

fn make_current(app: &AppHandle, current: &Current, path: PathBuf, project: Project, note: Option<String>) -> Result<Opened> {
    remember(app, &path)?;
    *current.0.lock().map_err(|e| e.to_string())? = Some((path.clone(), project.clone()));
    Ok(Opened { path, project, note })
}

/// Change the open project and save it. The change is kept in memory only if the save worked.
fn change(current: &Current, keep_old: bool, edit: impl FnOnce(&mut Project)) -> Result<Project> {
    let mut slot = current.0.lock().map_err(|e| e.to_string())?;
    let (dir, held) = slot.as_mut().ok_or("no project is open")?;
    let mut next = held.clone();
    edit(&mut next);
    if next != *held {
        project::save(dir, &next, keep_old)?;
        *held = next;
    }
    Ok(held.clone())
}

fn open_dir(current: &Current) -> Result<(PathBuf, Project)> {
    current.0.lock().map_err(|e| e.to_string())?.clone().ok_or_else(|| "no project is open".into())
}

/// Run slow work off the window's thread.
async fn blocking<T: Send + 'static>(work: impl FnOnce() -> Result<T> + Send + 'static) -> Result<T> {
    tauri::async_runtime::spawn_blocking(work).await.map_err(|e| e.to_string())?
}

async fn with_pdf<T: Send + 'static>(pdf: &Pdf, work: impl FnOnce(&Pdfium) -> Result<T> + Send + 'static) -> Result<T> {
    let pdfium = pdf.0.clone();
    blocking(move || {
        let guard = pdfium.lock().map_err(|_| "PDF engine stopped, restart the app")?;
        work(&guard)
    })
    .await
}

#[tauri::command]
fn default_location(app: AppHandle) -> Result<PathBuf> {
    Ok(app.path().document_dir().map_err(|e| e.to_string())?.join("Nool Studio"))
}

#[tauri::command]
fn recent_projects(app: AppHandle) -> Vec<Recent> {
    recent_paths(&app).into_iter().map(|path| {
        // only project.json is read here, so the list stays quick
        let found: Option<Project> = std::fs::read(path.join("project.json")).ok().and_then(|b| serde_json::from_slice(&b).ok());
        let folder = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        match found {
            Some(p) => Recent { name: p.name, pages: p.pages, checked: p.checked.len(), missing: false, path },
            None => Recent { name: folder, pages: 0, checked: 0, missing: !path.join("history").is_dir(), path },
        }
    }).collect()
}

/// Takes a project off the list. Its files are not touched.
#[tauri::command]
fn forget_project(app: AppHandle, path: PathBuf) -> Result<()> {
    let mut paths = recent_paths(&app);
    paths.retain(|p| p != &path);
    set_recent(&app, &paths)
}

#[tauri::command]
async fn create_project(
    app: AppHandle,
    pdf: State<'_, Pdf>,
    current: State<'_, Current>,
    parent: PathBuf,
    name: String,
    source: Option<PathBuf>,
    part_size: u32,
    text: Option<String>,
    text_file: Option<PathBuf>,
) -> Result<Opened> {
    std::fs::create_dir_all(&parent).map_err(|e| format!("cannot use that location: {e}"))?;
    let (path, project) = with_pdf(&pdf, move |p| {
        let text = match text_file {
            Some(f) => Some(source::read_file(&f)?),
            None => text,
        };
        project::build(p, &parent, &name, source.as_deref(), text.as_deref(), part_size)
    })
    .await?;
    make_current(&app, &current, path, project, None)
}

#[tauri::command]
async fn open_project(app: AppHandle, current: State<'_, Current>, path: PathBuf) -> Result<Opened> {
    let dir = path.clone();
    let (project, note) = blocking(move || project::open(&dir)).await?;
    make_current(&app, &current, path, project, note)
}

#[tauri::command]
async fn page_image(pdf: State<'_, Pdf>, current: State<'_, Current>, page: u32) -> Result<Response> {
    let (dir, project) = open_dir(&current)?;
    with_pdf(&pdf, move |p| project::page_png(p, &dir, project.pages, page)).await.map(Response::new)
}

#[tauri::command]
fn set_current_page(current: State<'_, Current>, page: u32) -> Result<Project> {
    change(&current, false, |p| p.current = page.clamp(1, p.pages))
}

#[tauri::command]
fn set_checked(current: State<'_, Current>, page: u32, checked: bool) -> Result<Project> {
    change(&current, true, |p| {
        if checked && (1..=p.pages).contains(&page) {
            p.checked.insert(page);
        } else {
            p.checked.remove(&page);
        }
    })
}

#[tauri::command]
fn set_part_size(current: State<'_, Current>, size: u32) -> Result<Project> {
    change(&current, true, |p| p.part_size = size.clamp(1, 500))
}

#[tauri::command]
async fn back_up(current: State<'_, Current>, to: PathBuf) -> Result<Project> {
    let (dir, _) = open_dir(&current)?;
    blocking(move || project::backup(&dir, &to)).await?;
    change(&current, false, |p| p.backed_up = p.checked.len() as u32)
}

#[tauri::command]
async fn restore_backup(app: AppHandle, current: State<'_, Current>, zip: PathBuf, parent: PathBuf) -> Result<Opened> {
    std::fs::create_dir_all(&parent).map_err(|e| format!("cannot use that location: {e}"))?;
    let (path, project, note) = blocking(move || {
        let path = project::restore(&zip, &parent)?;
        let (project, note) = project::open(&path)?;
        Ok((path, project, note))
    })
    .await?;
    make_current(&app, &current, path, project, note)
}

#[tauri::command]
fn list_doubts(current: State<'_, Current>) -> Result<Vec<review::Doubt>> {
    let (dir, project) = open_dir(&current)?;
    review::doubts(&dir, project.pages)
}

#[tauri::command]
fn settle_word(current: State<'_, Current>, word: String, to: Option<String>) -> Result<u32> {
    let slot = current.0.lock().map_err(|e| e.to_string())?;
    let (dir, project) = slot.as_ref().ok_or("no project is open")?;
    match to {
        Some(to) => review::replace_everywhere(dir, project.pages, &word, &to),
        None => review::set_accepted(dir, &word, true).map(|()| 0),
    }
}

#[tauri::command]
async fn show_folder(current: State<'_, Current>, file: Option<PathBuf>) -> Result<()> {
    let (dir, _) = open_dir(&current)?;
    // a file the app has just made, or else the project file, is shown selected in its folder
    let show = file.filter(|f| f.starts_with(&dir) && f.is_file()).unwrap_or_else(|| dir.join("project.json"));
    // asks the running Explorer to open the folder, rather than starting another explorer.exe
    blocking(move || tauri_plugin_opener::reveal_item_in_dir(&show).map_err(|e| e.to_string())).await
}

/// The OCR engines, and the switch that stops a run.
struct Ocr {
    engines: Arc<Mutex<ocr::Engines>>,
    stop: Arc<AtomicBool>,
}

/// The words for typing by sound, loaded when a box is first used.
struct Typing {
    resources: PathBuf,
    index: Arc<std::sync::OnceLock<typing::Index>>,
}

#[tauri::command]
async fn tamil_words(state: State<'_, Typing>, word: String) -> Result<Vec<String>> {
    let (resources, index) = (state.resources.clone(), state.index.clone());
    blocking(move || {
        if index.get().is_none() {
            let loaded = typing::Index::load(&resources)?;
            let _ = index.set(loaded);
        }
        Ok(index.get().map(|i| i.like(&word)).unwrap_or_default())
    })
    .await
}

/// The Sarvam key lives in Windows' own password store, never in a project folder or backup.
fn key_entry() -> Result<keyring::Entry> {
    keyring::Entry::new("nool-studio", "sarvam").map_err(|e| e.to_string())
}

fn saved_key() -> Option<String> {
    key_entry().ok()?.get_password().ok()
}

#[tauri::command]
fn has_key() -> bool {
    saved_key().is_some()
}

#[tauri::command]
fn save_key(key: String) -> Result<()> {
    let key = key.trim();
    let entry = key_entry()?;
    if key.is_empty() {
        entry.delete_credential().map_err(|e| e.to_string())
    } else {
        entry.set_password(key).map_err(|e| e.to_string())
    }
}

#[tauri::command]
fn ocr_plan(current: State<'_, Current>, first: u32, last: u32) -> Result<ocr::Plan> {
    let (dir, project) = open_dir(&current)?;
    Ok(ocr::plan(&dir, first.max(1), last.min(project.pages)))
}

#[tauri::command]
async fn ocr_run(
    app: AppHandle,
    pdf: State<'_, Pdf>,
    current: State<'_, Current>,
    state: State<'_, Ocr>,
    first: u32,
    last: u32,
    reader: Option<ocr::Reader>,
) -> Result<u32> {
    let (dir, project) = open_dir(&current)?;
    let (pdfium, engines, stop) = (pdf.0.clone(), state.engines.clone(), state.stop.clone());
    blocking(move || {
        // only one run at a time, so nothing is bought twice
        let mut engines = engines.try_lock().map_err(|_| "pages are already being read")?;
        stop.store(false, Ordering::Relaxed);
        let sarvam = saved_key().map(|k| sarvam::Sarvam::new(k, sarvam::BASE, Duration::from_secs(3))).transpose()?;
        ocr::run(&pdfium, &mut engines, sarvam.as_ref(), &dir, project.pages, first, last, reader.unwrap_or_default(), &stop, |p| {
            let _ = app.emit("ocr-progress", p);
        })
    })
    .await
}

#[tauri::command]
fn ocr_stop(state: State<'_, Ocr>) {
    state.stop.store(true, Ordering::Relaxed);
}

#[tauri::command]
fn page_text(current: State<'_, Current>, page: u32) -> Result<Option<review::View>> {
    review::view(&open_dir(&current)?.0, page)
}

/// Apply a change and return the page as it now is. Holding the project lock keeps changes in order.
fn with_page(current: &Current, page: u32, change: impl FnOnce(&Path) -> Result<()>) -> Result<Option<review::View>> {
    let slot = current.0.lock().map_err(|e| e.to_string())?;
    let (dir, _) = slot.as_ref().ok_or("no project is open")?;
    change(dir)?;
    review::view(dir, page)
}

#[tauri::command]
fn edit_text(current: State<'_, Current>, page: u32, edit: review::Edit) -> Result<Option<review::View>> {
    with_page(&current, page, |dir| review::edit(dir, page, &edit))
}

#[tauri::command]
fn undo_text(current: State<'_, Current>, page: u32) -> Result<Option<review::View>> {
    with_page(&current, page, |dir| review::undo(dir, page))
}

#[tauri::command]
fn accept_word(current: State<'_, Current>, page: u32, word: String, accept: bool) -> Result<Option<review::View>> {
    with_page(&current, page, |dir| review::set_accepted(dir, &word, accept))
}

#[tauri::command]
async fn export_book(app: AppHandle, current: State<'_, Current>, format: String, paper: String, day: String) -> Result<PathBuf> {
    let (dir, project) = open_dir(&current)?;
    let resources = app.path().resource_dir().map_err(|e| e.to_string())?;
    let checked = project.checked.len() as u32;
    blocking(move || export::export(&resources, &dir, &project.name, project.pages, checked, &format, &paper, &day)).await
}

pub fn run() {
    tauri::Builder::default()
        // a second copy of the app could save over the first one's work, so show the first instead
        .plugin(tauri_plugin_single_instance::init(|app, _, _| {
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.unminimize();
                let _ = window.set_focus();
            }
        }))
        .plugin(tauri_plugin_dialog::init())
        .manage(Current::default())
        .setup(|app| {
            let dll = app.path().resolve("pdfium.dll", BaseDirectory::Resource)?;
            app.manage(Pdf(Arc::new(Mutex::new(Pdfium::new(Pdfium::bind_to_library(dll)?)))));
            let resources = app.path().resource_dir()?;
            app.manage(Typing { resources: resources.clone(), index: Arc::default() });
            app.manage(Ocr { engines: Arc::new(Mutex::new(ocr::Engines::new(resources))), stop: Arc::default() });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            default_location, recent_projects, forget_project, create_project, open_project,
            page_image, tamil_words, set_current_page, set_checked, set_part_size, back_up, show_folder,
            has_key, save_key, ocr_plan, ocr_run, ocr_stop, page_text, edit_text, undo_text, accept_word, export_book,
            restore_backup, list_doubts, settle_word
        ])
        .run(tauri::generate_context!())
        .expect("the app could not start");
}
