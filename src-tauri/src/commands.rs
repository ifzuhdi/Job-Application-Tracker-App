use std::path::PathBuf;
use std::sync::{Mutex, MutexGuard};

use serde::Serialize;
use tauri::State;
use tauri_plugin_dialog::DialogExt;
use tauri_plugin_opener::OpenerExt;
use tracker_store::{Application, Fields, FolderPreview, Opened, Places, Store, LIMITS, STATUSES};

pub struct Session {
    places: Places,
    /// Open once a working folder is in place.
    store: Option<Store>,
}

impl Session {
    pub fn new(places: Places) -> Self {
        Session { places, store: None }
    }
}

type Shared<'a> = State<'a, Mutex<Session>>;

fn lock<'a>(state: &'a Shared) -> Result<MutexGuard<'a, Session>, String> {
    state.lock().map_err(|_| "Restart the app and try again".to_string())
}

fn clock() -> tracker_store::Clock {
    Box::new(chrono::Utc::now)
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
    Ready,
}

#[tauri::command]
pub fn startup(state: Shared) -> Result<Startup, String> {
    let mut session = lock(&state)?;
    session.store = None;
    let suggested = session.places.suggested.clone();
    Ok(match session.places.open(clock()).map_err(|e| e.to_string())? {
        Opened::ChooseFolder => Startup::ChooseFolder { suggested },
        Opened::Missing(folder) => Startup::Missing { folder, suggested },
        Opened::Ready(store) => {
            session.store = Some(store);
            Startup::Ready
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
    let store = session.places.choose(&picked, clock()).map_err(|e| e.to_string())?;
    session.store = Some(store);
    Ok(())
}

/// The Windows folder picker. `async` so it does not block the window's own thread.
#[tauri::command]
pub async fn pick_folder(window: tauri::Window) -> Option<PathBuf> {
    window.dialog().file().set_parent(&window).blocking_pick_folder()?.into_path().ok()
}

#[tauri::command]
pub fn list(state: Shared) -> Result<Vec<Application>, String> {
    with(&state, |s| s.list())
}

#[tauri::command]
pub fn create(state: Shared, fields: Fields) -> Result<Application, String> {
    with(&state, |s| s.create(fields))
}

#[tauri::command]
pub fn update(state: Shared, id: String, fields: Fields) -> Result<Application, String> {
    with(&state, |s| s.update(&id, fields))
}

#[tauri::command]
pub fn remove(state: Shared, id: String) -> Result<(), String> {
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

/// What the screen needs to know of the store's rules, so they are written once.
#[derive(Serialize)]
pub struct Rules {
    limits: std::collections::BTreeMap<&'static str, usize>,
    /// Keys and names, in the order they are offered.
    statuses: [(&'static str, &'static str); 6],
}

#[tauri::command]
pub fn rules() -> Rules {
    Rules { limits: LIMITS.into_iter().collect(), statuses: STATUSES }
}
