use std::sync::Mutex;

use tauri::State;
use tracker_store::{Application, NewApplication, Store};

type Shared<'a> = State<'a, Mutex<Store>>;

/// Runs one store operation and turns its error into a message for the screen.
fn with<T>(state: &Shared, f: impl FnOnce(&mut Store) -> tracker_store::Result<T>) -> Result<T, String> {
    let mut store = state.lock().map_err(|_| "Restart the app and try again".to_string())?;
    f(&mut store).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn list(state: Shared) -> Result<Vec<Application>, String> {
    with(&state, |s| s.list())
}

#[tauri::command]
pub fn create(state: Shared, fields: NewApplication) -> Result<Application, String> {
    with(&state, |s| s.create(fields))
}
