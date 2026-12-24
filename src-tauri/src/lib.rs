//! Sets up the window and exposes the store as commands, one to one.

mod commands;
mod places;

use std::sync::Mutex;

use tauri::Manager;

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            app.manage(Mutex::new(commands::Session::new(places::find(app)?)));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::startup,
            commands::preview_folder,
            commands::choose_folder,
            commands::pick_folder,
            commands::list,
            commands::create,
            commands::update,
            commands::remove,
            commands::rules,
            commands::set_status,
            commands::remove_event,
            commands::open_link,
            commands::add_document,
            commands::remove_document,
            commands::open_document,
            commands::pick_pdfs,
            commands::find,
            commands::export_csv,
            commands::save_copy,
        ])
        .run(tauri::generate_context!())
        .expect("the app could not start");
}
