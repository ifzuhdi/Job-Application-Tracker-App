//! Sets up the window and exposes the store as commands, one to one.

mod commands;

use std::path::PathBuf;
use std::sync::Mutex;

use tauri::Manager;
use tracker_store::Store;

/// Where the app keeps what belongs to it, outside any folder the user chooses.
fn app_root(app: &tauri::App) -> tauri::Result<PathBuf> {
    // Debug builds can be pointed at a throwaway folder, so trying the app out
    // never touches real data.
    #[cfg(debug_assertions)]
    if let Some(root) = std::env::var_os("TRACKER_APP_ROOT") {
        return Ok(root.into());
    }
    app.path().app_data_dir()
}

pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            // A store that cannot be opened is kept as its message, so the screen can say why.
            let store = Store::open(&app_root(app)?.join("dev"), Box::new(chrono::Utc::now))
                .map_err(|e| e.to_string());
            app.manage(Mutex::new(store));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![commands::list, commands::create])
        .run(tauri::generate_context!())
        .expect("the app could not start");
}
