//! Sets up the window and exposes the store as commands, one to one.

mod commands;
mod hidden;
mod places;
mod window;

use std::sync::Mutex;

use tauri::Manager;

pub fn run() {
    let commands: Box<dyn Fn(tauri::ipc::Invoke) -> bool + Send + Sync> = Box::new(tauri::generate_handler![
        commands::startup,
        commands::theme,
        commands::set_theme,
        commands::tutorial_due,
        commands::tutorial_done,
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
        commands::stop_model_download,
        commands::make_new_folder,
        commands::same_named_folder,
        commands::use_folder,
        commands::look_inside,
        commands::pick_files,
        commands::add_files,
        commands::templates,
        commands::template_picker,
        commands::add_from_templates,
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
    ]);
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
            let places = places::find(app)?;
            // Before anything writes the settings: a PC without them is using the app first.
            places.mark_first_use();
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
        // The hidden window that reads a posting shows a page from the web. It gets no command,
        // whatever that page goes on to load.
        .invoke_handler(move |invoke| {
            if invoke.message.webview_ref().label() != "main" {
                invoke.resolver.reject("Not allowed");
                return true;
            }
            commands(invoke)
        })
        .run(tauri::generate_context!())
        .expect("the app could not start");
}
