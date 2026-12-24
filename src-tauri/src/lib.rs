//! Sets up the window and exposes the store as commands, one to one.

mod commands;
mod hidden;
mod places;
mod window;

use std::sync::Mutex;

use tauri::Manager;

pub fn run() {
    tauri::Builder::default()
        // First, so a second launch stops here and two copies never write at once.
        .plugin(tauri_plugin_single_instance::init(|app, _, _| {
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.unminimize();
                let _ = window.show();
                let _ = window.set_focus();
            }
        }))
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            // Postings printed for forms that a crash left open.
            if let Some(postings) = commands::postings_dir(app.handle()) {
                tracker_store::clear_postings(&postings);
            }
            let places = places::find(app)?;
            if let Some(window) = app.get_webview_window("main") {
                commands::dress(&window, places.theme());
                window::open(&window, places.clone());
            }
            app.manage(Mutex::new(commands::Session::new(places)));
            app.manage(commands::Stop::default());
            app.manage(commands::ModelDownload::default());
            Ok(())
        })
        .on_window_event(window::follow)
        .invoke_handler(tauri::generate_handler![
            commands::startup,
            commands::theme,
            commands::set_theme,
            commands::sidebar,
            commands::set_sidebar,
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
            commands::connect_folders,
            commands::earlier,
            commands::job_folder,
            commands::read_link,
            commands::read_text,
            commands::model_state,
            commands::download_model,
            commands::make_new_folder,
            commands::same_named_folder,
            commands::use_folder,
            commands::look_inside,
            commands::pick_files,
            commands::add_files,
            commands::templates,
            commands::template_picker,
            commands::add_from_templates,
            commands::print_posting,
            commands::discard_posting,
            commands::place_posting,
            commands::add_templates,
            commands::remove_template,
            commands::open_templates,
            commands::open_job_folder,
            commands::open_folder_file,
            commands::find,
            commands::overview,
            commands::export_csv,
            commands::backup_state,
            commands::working_folder,
            commands::check_change,
            commands::change_folder,
            commands::stop_change,
            commands::show_backups,
            commands::quit,
        ])
        .run(tauri::generate_context!())
        .expect("the app could not start");
}
