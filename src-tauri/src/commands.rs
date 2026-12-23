use std::sync::Mutex;

use tauri::State;
use tracker_store::{Application, NewApplication, Store};

pub type Opened = Result<Store, String>;
type Shared<'a> = State<'a, Mutex<Opened>>;

/// Runs one store operation and turns its error into a message for the screen.
fn with<T>(state: &Shared, f: impl FnOnce(&mut Store) -> tracker_store::Result<T>) -> Result<T, String> {
    let mut opened = state.lock().map_err(|_| "Restart the app and try again".to_string())?;
    let store = opened.as_mut().map_err(|message| message.clone())?;
    f(store).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn list(state: Shared) -> Result<Vec<Application>, String> {
    with(&state, |s| s.list())
}

#[tauri::command]
pub fn create(state: Shared, fields: NewApplication) -> Result<Application, String> {
    with(&state, |s| s.create(fields))
}
