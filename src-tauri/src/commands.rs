use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};

use serde::Serialize;
use tauri::{Emitter, State};
use tauri_plugin_dialog::DialogExt;
use tauri_plugin_opener::OpenerExt;
use tracker_store::{
    Added, Application, BackupState, ChangePreview, ChangeReport, Connected, Fields, FolderPreview, Found, How, JobFolder, SameNamed,
    Opened, Outside, Overview, Places, Query, Sidebar, Store, TemplatePick, Templates, LIMITS, SORTS, STATUSES,
};

pub struct Session {
    places: Places,
    /// Open once a working folder is in place.
    store: Option<Store>,
    /// Where to look when the database could not be read.
    damaged: Option<(PathBuf, PathBuf)>,
}

impl Session {
    pub fn new(places: Places) -> Self {
        Session { places, store: None, damaged: None }
    }
}

type Shared<'a> = State<'a, Mutex<Session>>;

fn lock<'a>(state: &'a Shared) -> Result<MutexGuard<'a, Session>, String> {
    state.lock().map_err(|_| "Restart the app and try again".to_string())
}

/// The real clock and the real Recycle Bin.
fn outside() -> Outside {
    Outside {
        clock: Box::new(chrono::Utc::now),
        // Only ever recycles: a file that cannot go to the Recycle Bin is left alone.
        recycle: Box::new(|file| trash::delete(file).map_err(std::io::Error::other)),
    }
}

/// Runs one store operation and turns its error into a message for the screen.
fn with<T>(state: &Shared, f: impl FnOnce(&mut Store) -> tracker_store::Result<T>) -> Result<T, String> {
    let mut session = lock(state)?;
    let store = session.store.as_mut().ok_or("Choose a working folder first")?;
    f(store).map_err(|e| e.to_string())
}

/// What the screen should show when the app starts.
#[derive(Serialize)]
#[serde(tag = "screen", rename_all = "snake_case")]
pub enum Startup {
    ChooseFolder { suggested: PathBuf },
    Missing { folder: PathBuf, suggested: PathBuf },
    Damaged { folder: PathBuf, last_backup: Option<String> },
    Ready,
}

#[tauri::command]
pub fn startup(state: Shared) -> Result<Startup, String> {
    let mut session = lock(&state)?;
    session.store = None;
    let suggested = session.places.suggested.clone();
    Ok(match session.places.open(outside()).map_err(|e| e.to_string())? {
        Opened::ChooseFolder => Startup::ChooseFolder { suggested },
        Opened::Missing(folder) => Startup::Missing { folder, suggested },
        Opened::Ready(store) => {
            session.store = Some(store);
            Startup::Ready
        }
        Opened::Damaged { folder, backups, last_backup } => {
            session.damaged = Some((folder.clone(), backups));
            Startup::Damaged { folder, last_backup }
        }
    })
}

#[tauri::command]
pub fn preview_folder(state: Shared, picked: PathBuf) -> Result<FolderPreview, String> {
    lock(&state)?.places.preview(&picked).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn choose_folder(state: Shared, picked: PathBuf) -> Result<(), String> {
    let mut session = lock(&state)?;
    let store = session.places.choose(&picked, outside()).map_err(|e| e.to_string())?;
    session.store = Some(store);
    Ok(())
}

#[tauri::command]
pub fn theme(state: Shared) -> Result<&'static str, String> {
    Ok(lock(&state)?.places.theme())
}

#[tauri::command]
pub fn set_theme(state: Shared, window: tauri::WebviewWindow, theme: String) -> Result<(), String> {
    lock(&state)?.places.set_theme(&theme).map_err(|e| e.to_string())?;
    dress(&window, &theme);
    Ok(())
}

#[tauri::command]
pub fn sidebar(state: Shared) -> Result<Sidebar, String> {
    Ok(lock(&state)?.places.sidebar())
}

#[tauri::command]
pub fn set_sidebar(state: Shared, sidebar: Sidebar) -> Result<(), String> {
    lock(&state)?.places.set_sidebar(sidebar).map_err(|e| e.to_string())
}

/// Gives the window's own frame the chosen look; `system` hands it back to Windows.
pub fn dress(window: &tauri::WebviewWindow, theme: &str) {
    let _ = window.set_theme(match theme {
        "light" => Some(tauri::Theme::Light),
        "dark" => Some(tauri::Theme::Dark),
        _ => None,
    });
}

/// The Windows folder picker. `async` so it does not block the window's own thread.
#[tauri::command]
pub async fn pick_folder(window: tauri::Window) -> Option<PathBuf> {
    window.dialog().file().set_parent(&window).blocking_pick_folder()?.into_path().ok()
}

/// Any files chosen in the Windows file picker.
#[tauri::command]
pub async fn pick_files(window: tauri::Window) -> Vec<PathBuf> {
    let picked = window.dialog().file().set_parent(&window).blocking_pick_files().unwrap_or_default();
    picked.into_iter().filter_map(|file| file.into_path().ok()).collect()
}

/// Copies files, picked or dropped, into a job's folder.
#[tauri::command]
pub fn add_files(state: Shared, id: String, paths: Vec<PathBuf>) -> Result<Added, String> {
    with(&state, |s| s.add_files(&id, &paths))
}

/// The app's own folder for printed postings, outside the working folder.
pub fn postings_dir(app: &tauri::AppHandle) -> Option<PathBuf> {
    use tauri::Manager;
    // A debug build pointed at a throwaway folder keeps them there too.
    #[cfg(debug_assertions)]
    if let Some(root) = std::env::var_os("TRACKER_APP_ROOT") {
        return Some(PathBuf::from(root).join("postings"));
    }
    Some(app.path().app_local_data_dir().ok()?.join("postings"))
}

fn printed(app: &tauri::AppHandle, form: u32) -> Result<PathBuf, String> {
    postings_dir(app).map(|dir| dir.join(format!("form-{form}.pdf"))).ok_or_else(|| "The app has no folder for the posting".into())
}

/// Prints the posting at `link` to the form's PDF, off the window's thread.
#[tauri::command]
pub async fn print_posting(app: tauri::AppHandle, form: u32, link: String) -> Result<(), String> {
    let to = printed(&app, form)?;
    let print = tauri::async_runtime::spawn_blocking(move || {
        std::fs::create_dir_all(to.parent().unwrap_or(&to)).map_err(|e| e.to_string())?;
        let _ = std::fs::remove_file(&to);
        crate::hidden::print(&app, &link, &to).map_err(|failure| {
            let _ = std::fs::remove_file(&to);
            failure.to_string()
        })
    });
    print.await.map_err(|e| e.to_string())?
}

/// Removes the form's printed posting: the form was closed, or the link read again.
#[tauri::command]
pub fn discard_posting(app: tauri::AppHandle, form: u32) {
    if let Ok(path) = printed(&app, form) {
        let _ = std::fs::remove_file(path);
    }
}

/// Puts the form's printed posting into the saved job's folder.
#[tauri::command]
pub fn place_posting(app: tauri::AppHandle, state: Shared, id: String, form: u32) -> Result<tracker_store::Posting, String> {
    let from = printed(&app, form)?;
    with(&state, |s| s.place_posting(&id, &from))
}

/// The templates by category.
#[tauri::command]
pub fn templates(state: Shared) -> Result<Templates, String> {
    with(&state, |s| s.templates())
}

/// Copies files, picked or dropped, into a template category.
#[tauri::command]
pub fn add_templates(state: Shared, category: String, paths: Vec<PathBuf>) -> Result<Added, String> {
    with(&state, |s| s.add_templates(&category, &paths))
}

/// The templates, with last time's ticks that are still there.
#[derive(Serialize)]
pub struct Picker {
    templates: Templates,
    ticked: Vec<TemplatePick>,
}

#[tauri::command]
pub fn template_picker(state: Shared) -> Result<Picker, String> {
    let session = lock(&state)?;
    let store = session.store.as_ref().ok_or("Choose a working folder first")?;
    let templates = store.templates().map_err(|e| e.to_string())?;
    let ticked = templates.still_there(&session.places.last_ticks());
    Ok(Picker { templates, ticked })
}

/// Copies the ticked templates into a job's folder and remembers the ticks for next time.
#[tauri::command]
pub fn add_from_templates(state: Shared, id: String, picks: Vec<TemplatePick>) -> Result<Added, String> {
    let session = lock(&state)?;
    // Only a convenience for next time: a settings file that cannot be written loses no files.
    let _ = session.places.set_last_ticks(&picks);
    let store = session.store.as_ref().ok_or("Choose a working folder first")?;
    store.add_from_templates(&id, &picks).map_err(|e| e.to_string())
}

/// Sends one template to the Recycle Bin.
#[tauri::command]
pub fn remove_template(state: Shared, category: String, name: String) -> Result<(), String> {
    with(&state, |s| s.remove_template(&category, &name))
}

/// Opens the Templates folder in Explorer.
#[tauri::command]
pub fn open_templates(app: tauri::AppHandle, state: Shared) -> Result<(), String> {
    let path = with(&state, |s| s.templates_folder())?;
    app.opener()
        .open_path(path.to_string_lossy(), None::<&str>)
        .map_err(|e| format!("The folder could not be opened: {e}"))
}

#[tauri::command]
pub fn list(state: Shared) -> Result<Vec<Application>, String> {
    with(&state, |s| s.list())
}

/// Why a job was not saved: `kind` for the form to choose what to show, `message` to say.
#[derive(Serialize)]
pub struct SaveProblem {
    /// "no_working_folder", "same_named", "folder_not_made" or "refused".
    kind: &'static str,
    message: String,
    /// Windows' reason the folder was not made.
    detail: Option<String>,
    /// The same-named folder, for the warning.
    same: Option<SameNamed>,
}

fn saving(state: &Shared, f: impl FnOnce(&mut Store) -> tracker_store::Result<Application>) -> Result<Application, SaveProblem> {
    let problem = |kind, message| SaveProblem { kind, message, detail: None, same: None };
    let mut session = lock(state).map_err(|message| problem("refused", message))?;
    let Some(store) = session.store.as_mut() else {
        return Err(problem("no_working_folder", tracker_store::Error::NoWorkingFolder.to_string()));
    };
    f(store).map_err(|error| {
        let message = error.to_string();
        match error {
            tracker_store::Error::NoWorkingFolder => problem("no_working_folder", message),
            tracker_store::Error::SameNamed(same) => SaveProblem { same: Some(*same), ..problem("same_named", message) },
            tracker_store::Error::FolderNotMade(reason) => SaveProblem { detail: Some(reason), ..problem("folder_not_made", message) },
            _ => problem("refused", message),
        }
    })
}

#[tauri::command]
pub fn create(state: Shared, fields: Fields) -> Result<Application, SaveProblem> {
    saving(&state, |s| s.create(fields))
}

#[tauri::command]
pub fn update(state: Shared, id: String, fields: Fields) -> Result<Application, SaveProblem> {
    saving(&state, |s| s.update(&id, fields))
}

#[tauri::command]
pub fn remove(state: Shared, id: String) -> Result<Vec<String>, String> {
    with(&state, |s| s.remove(&id))
}

#[tauri::command]
pub fn set_status(state: Shared, id: String, status: String, date: String, note: String) -> Result<Application, String> {
    with(&state, |s| s.set_status(&id, &status, &date, &note))
}

#[tauri::command]
pub fn remove_event(state: Shared, id: String, event: String) -> Result<Application, String> {
    with(&state, |s| s.remove_event(&id, &event))
}

/// Opens the posting link in the usual browser.
#[tauri::command]
pub fn open_link(app: tauri::AppHandle, state: Shared, id: String) -> Result<(), String> {
    let link = with(&state, |s| s.web_link(&id))?;
    app.opener().open_url(link, None::<&str>).map_err(|e| format!("The browser could not be opened: {e}"))
}

/// Asks where to save the list as a spreadsheet file. Returns whether it was saved.
#[tauri::command]
pub async fn export_csv(window: tauri::Window, state: Shared<'_>) -> Result<bool, String> {
    let chosen = window
        .dialog()
        .file()
        .set_parent(&window)
        .add_filter("CSV", &["csv"])
        .set_file_name("job-applications.csv")
        .blocking_save_file();
    let Some(destination) = chosen.and_then(|file| file.into_path().ok()) else {
        return Ok(false);
    };
    with(&state, |s| s.export_csv(&destination)).map(|()| true)
}

#[tauri::command]
pub fn working_folder(state: Shared) -> Result<Option<PathBuf>, String> {
    Ok(lock(&state)?.places.working_folder())
}

/// What changing the folder would do, or why it cannot be done.
#[tauri::command]
pub async fn check_change(state: Shared<'_>, picked: PathBuf, how: How) -> Result<ChangePreview, String> {
    let places = lock(&state)?.places.clone();
    places.check_change(&picked, how).map_err(|e| e.to_string())
}

/// Set to stop a folder change that is copying.
#[derive(Default)]
pub struct Stop(Arc<AtomicBool>);

#[tauri::command]
pub fn stop_change(stop: State<Stop>) {
    stop.0.store(true, Ordering::Relaxed);
}

#[tauri::command]
pub async fn change_folder(
    window: tauri::Window,
    state: Shared<'_>,
    stop: State<'_, Stop>,
    picked: PathBuf,
    how: How,
) -> Result<ChangeReport, String> {
    // The records are closed first, so nothing is written while the files are copied.
    let (places, unbacked) = {
        let mut session = lock(&state)?;
        let unbacked = session.store.as_ref().is_some_and(|store| store.backup_state().failed);
        session.store = None;
        (session.places.clone(), unbacked)
    };
    let stop = stop.0.clone();
    stop.store(false, Ordering::Relaxed);
    let changed = tauri::async_runtime::spawn_blocking(move || {
        places.change(&picked, how, outside(), &mut |step| {
            let _ = window.emit("change-progress", step);
            !stop.load(Ordering::Relaxed)
        })
    })
    .await;
    // Whichever folder is now remembered is opened again, whatever happened.
    let mut session = lock(&state)?;
    // If this start's backup had failed, it is tried again, so the warning stays truthful.
    let opened = if unbacked { session.places.open(outside()) } else { session.places.reopen(outside()) };
    session.store = match opened {
        Ok(Opened::Ready(store)) => Some(store),
        _ => None,
    };
    changed.map_err(|_| "The change stopped unexpectedly. Your current folder is still in use.".to_string())?
        .map_err(|e| e.to_string())
}

/// What happened to this start's backup.
#[tauri::command]
pub fn backup_state(state: Shared) -> Result<BackupState, String> {
    with(&state, |s| Ok(s.backup_state()))
}

/// Opens the backups of a database that could not be read, in Explorer.
#[tauri::command]
pub fn show_backups(app: tauri::AppHandle, state: Shared) -> Result<(), String> {
    let (folder, backups) = lock(&state)?.damaged.clone().ok_or("There is no damaged database")?;
    let shown = if backups.is_dir() { backups } else { folder };
    app.opener()
        .open_path(shown.to_string_lossy(), None::<&str>)
        .map_err(|e| format!("The folder could not be opened: {e}"))
}

#[tauri::command]
pub fn quit(app: tauri::AppHandle) {
    app.exit(0);
}

/// Which applications to show, in what order, and the counters.
#[tauri::command]
pub fn find(state: Shared, query: Query) -> Result<Found, String> {
    with(&state, |s| s.find(&query))
}

/// The figures for the home screen.
#[tauri::command]
pub fn overview(state: Shared, period: String) -> Result<Overview, String> {
    with(&state, |s| s.overview(&period))
}

/// Earlier applications that look like the job in the form, newest first.
#[tauri::command]
pub fn earlier(state: Shared, fields: Fields, except: Option<String>) -> Result<Vec<String>, String> {
    with(&state, |s| s.earlier(&fields, except.as_deref()))
}

/// Connects the folders of the existing applications from the map file, once.
#[tauri::command]
pub fn connect_folders(state: Shared) -> Result<Option<Connected>, String> {
    with(&state, |s| s.connect_folders())
}

/// "Make folder" on a job without one.
#[tauri::command]
pub fn make_new_folder(state: Shared, id: String) -> Result<Application, String> {
    with(&state, |s| s.make_new_folder(&id))
}

/// A folder with the job's name that belongs to no job, to offer.
#[tauri::command]
pub fn same_named_folder(state: Shared, id: String) -> Result<Option<SameNamed>, String> {
    with(&state, |s| s.same_named_folder(&id))
}

/// Connects a folder chosen in the picker, or the one offered.
#[tauri::command]
pub fn use_folder(state: Shared, id: String, folder: PathBuf) -> Result<Application, String> {
    with(&state, |s| s.use_folder(&id, &folder))
}

/// What is in a job's folder.
#[tauri::command]
pub fn job_folder(state: Shared, id: String) -> Result<JobFolder, String> {
    with(&state, |s| s.job_folder(&id))
}

/// Opens a job's folder in Explorer.
#[tauri::command]
pub fn open_job_folder(app: tauri::AppHandle, state: Shared, id: String) -> Result<(), String> {
    let folder = with(&state, |s| s.job_folder(&id))?;
    if !folder.there {
        return Err(format!("This folder is not there any more: {}", folder.path.display()));
    }
    app.opener()
        .open_path(folder.path.to_string_lossy(), None::<&str>)
        .map_err(|e| format!("The folder could not be opened: {e}"))
}

/// Opens a same-named folder in Explorer, to look inside before choosing.
#[tauri::command]
pub fn look_inside(app: tauri::AppHandle, state: Shared, folder: String) -> Result<(), String> {
    let path = with(&state, |s| s.folder_under_job(&folder))?;
    app.opener()
        .open_path(path.to_string_lossy(), None::<&str>)
        .map_err(|e| format!("The folder could not be opened: {e}"))
}

/// Opens a document, picture or folder from a job's folder. Anything else, such as a program,
/// is only highlighted in Explorer so it never runs from here.
#[tauri::command]
pub fn open_folder_file(app: tauri::AppHandle, state: Shared, id: String, name: String) -> Result<(), String> {
    let (path, opens) = with(&state, |s| s.folder_file(&id, &name))?;
    let opened = if opens || path.is_dir() {
        app.opener().open_path(path.to_string_lossy(), None::<&str>)
    } else {
        app.opener().reveal_item_in_dir(&path)
    };
    opened.map_err(|e| format!("The file could not be opened: {e}"))
}

/// What the screen needs to know of the store's rules, so they are written once.
#[derive(Serialize)]
pub struct Rules {
    limits: std::collections::BTreeMap<&'static str, usize>,
    /// Keys and names, in the order they are offered.
    statuses: [(&'static str, &'static str); 6],
    sorts: [(&'static str, &'static str); 7],
}

#[tauri::command]
pub fn rules() -> Rules {
    Rules { limits: LIMITS.into_iter().collect(), statuses: STATUSES, sorts: SORTS }
}

/// Why a link could not be read: `kind` for the screen to choose what to show, `message` to say.
#[derive(serde::Serialize)]
pub struct ReadFailure {
    kind: tracker_reading::Failure,
    message: String,
}

/// One piece of news for the form while it reads: a stage, or a field and its value.
#[derive(Serialize, Clone)]
pub struct Progress {
    #[serde(skip_serializing_if = "Option::is_none")]
    stage: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    field: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    value: Option<String>,
}

/// Reads a posting link, or pasted posting text, into a draft for the form. Runs off the
/// window's thread and never touches the records, so the app stays usable while a site is slow.
/// Each stage and each field found goes to `progress` at once, so fields appear one by one.
async fn reading(
    app: tauri::AppHandle,
    source: tracker_reading::Source,
    progress: tauri::ipc::Channel<Progress>,
) -> Result<tracker_reading::Draft, ReadFailure> {
    let read = tauri::async_runtime::spawn_blocking(move || {
        let runner = runner(&app);
        let reader = crate::hidden::Reader { web: tracker_reading::Web::default(), app, runner };
        tracker_reading::read(source, &reader, &mut |news| {
            let _ = progress.send(match news {
                tracker_reading::News::Stage(stage) => Progress { stage: Some(stage), field: None, value: None },
                tracker_reading::News::Field(name, value) => Progress { stage: None, field: Some(name), value: Some(value.into()) },
            });
        })
    });
    let failed = |kind: tracker_reading::Failure| ReadFailure { message: kind.to_string(), kind };
    match read.await {
        Ok(result) => result.map_err(failed),
        Err(_) => Err(failed(tracker_reading::Failure::Broken)),
    }
}

#[tauri::command]
pub async fn read_link(
    app: tauri::AppHandle,
    link: String,
    progress: tauri::ipc::Channel<Progress>,
) -> Result<tracker_reading::Draft, ReadFailure> {
    reading(app, tracker_reading::Source::Link(link), progress).await
}

#[tauri::command]
pub async fn read_text(
    app: tauri::AppHandle,
    text: String,
    progress: tauri::ipc::Channel<Progress>,
) -> Result<tracker_reading::Draft, ReadFailure> {
    reading(app, tracker_reading::Source::Text(text), progress).await
}

/// The model download: one at a time, and it can be stopped.
#[derive(Default)]
pub struct ModelDownload {
    running: AtomicBool,
}

/// The shipped runner and the downloaded model, when both are there.
fn runner(app: &tauri::AppHandle) -> Option<tracker_reading::runner::Runner> {
    use tauri::Manager;
    let program = app.path().resource_dir().ok()?.join("runner").join("llama-server.exe");
    let model = model_dir(app).ok()?.join(tracker_reading::model::QWEN3_4B.name);
    tracker_reading::runner::ready(&program, &model).then_some(tracker_reading::runner::Runner { program, model })
}

fn model_dir(app: &tauri::AppHandle) -> Result<PathBuf, String> {
    use tauri::Manager;
    // The app's local data, outside the working folder; the uninstaller offers to remove it.
    Ok(app.path().app_local_data_dir().map_err(|e| e.to_string())?.join("model"))
}

#[derive(Serialize)]
pub struct ModelState {
    state: &'static str,
    done: u64,
    total: u64,
}

#[tauri::command]
pub fn model_state(app: tauri::AppHandle) -> Result<ModelState, String> {
    let file = tracker_reading::model::QWEN3_4B;
    let total = file.size;
    Ok(match tracker_reading::model::state(&model_dir(&app)?, &file) {
        tracker_reading::model::State::Missing => ModelState { state: "missing", done: 0, total },
        tracker_reading::model::State::Partial(done) => ModelState { state: "partial", done, total },
        tracker_reading::model::State::Ready(_) => ModelState { state: "ready", done: total, total },
    })
}

#[derive(Serialize)]
pub struct ModelFailure {
    kind: &'static str,
    message: String,
}

/// Downloads the model, carrying on from a part already there. `progress` hears the bytes
/// done about every ten megabytes.
#[tauri::command]
pub async fn download_model(
    app: tauri::AppHandle,
    downloads: State<'_, ModelDownload>,
    progress: tauri::ipc::Channel<u64>,
) -> Result<(), ModelFailure> {
    use tracker_reading::model::{self, Failure};
    if downloads.running.swap(true, Ordering::SeqCst) {
        return Err(ModelFailure { kind: "Running", message: "The model is already downloading.".into() });
    }
    let dir = model_dir(&app).map_err(|message| ModelFailure { kind: "Disk", message })?;
    let got = tauri::async_runtime::spawn_blocking(move || {
        let mut told = 0;
        model::download(&dir, &model::QWEN3_4B, &model::Web::default(), &mut |done, total| {
            if done - told >= 10_000_000 || done == total {
                told = done;
                let _ = progress.send(done);
            }
            true
        })
    })
    .await;
    downloads.running.store(false, Ordering::SeqCst);
    match got {
        Ok(Ok(_)) => Ok(()),
        Ok(Err(Failure::Stopped { .. })) | Err(_) => Err(ModelFailure { kind: "Stopped", message: String::new() }),
        Ok(Err(Failure::Damaged)) => Err(ModelFailure { kind: "Damaged", message: String::new() }),
        Ok(Err(Failure::Disk(message))) => Err(ModelFailure { kind: "Disk", message }),
    }
}

