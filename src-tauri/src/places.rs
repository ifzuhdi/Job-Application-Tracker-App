//! The outside places on this PC that the store is told about.

use std::path::PathBuf;

use tauri::Manager;
use tracker_store::Places;

pub fn find(app: &tauri::App) -> tauri::Result<Places> {
    // Debug builds can be pointed at a throwaway folder, so trying the app out
    // never touches real settings or documents.
    #[cfg(debug_assertions)]
    if let Some(root) = std::env::var_os("TRACKER_APP_ROOT") {
        let root = PathBuf::from(root);
        return Ok(Places {
            settings_file: root.join("settings.json"),
            suggested: root.join("Documents").join(".Job Application"),
            sync_folders: vec![root.join("OneDrive")],
        });
    }
    Ok(Places {
        settings_file: app.path().app_data_dir()?.join("settings.json"),
        suggested: app.path().document_dir()?.join(".Job Application"),
        sync_folders: sync_folders(),
    })
}

/// Folders the usual sync services keep a copy of.
fn sync_folders() -> Vec<PathBuf> {
    let env = |name: &str| std::env::var_os(name).map(PathBuf::from);
    let mut folders: Vec<PathBuf> = ["OneDrive", "OneDriveConsumer", "OneDriveCommercial"]
        .iter()
        .filter_map(|name| env(name))
        .collect();
    if let Some(home) = env("USERPROFILE") {
        folders.extend(["Dropbox", "Google Drive", "iCloudDrive"].map(|name| home.join(name)));
    }
    folders
}
