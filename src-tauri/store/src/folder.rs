//! Which folder holds the records, and how that choice is remembered.

use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::{backups, Error, Outside, Result, Store};

const DATA: &str = "Tracker Data";
const JOB: &str = "Job";
/// Made inside a chosen folder that holds other things, so a later move takes only our files.
const OWN_SUBFOLDER: &str = "Job Application";
/// The looks to choose from. The first stands where nothing is chosen.
const THEMES: [&str; 3] = ["system", "light", "dark"];

/// The outside places the store is told about, so tests never reach real ones.
#[derive(Debug, Clone)]
pub struct Places {
    /// Where the chosen folder is remembered, outside the working folder.
    pub settings_file: PathBuf,
    /// The folder offered on first open.
    pub suggested: PathBuf,
    /// Folders that a sync service copies elsewhere.
    pub sync_folders: Vec<PathBuf>,
}

/// What starting the app found.
#[derive(Debug)]
pub enum Opened {
    /// No folder has been chosen, or the choice was lost.
    ChooseFolder,
    /// The chosen folder, or the records in it, are not there. Nothing was created.
    Missing(PathBuf),
    Ready(Store),
    /// The records are there but cannot be read; `folder` is `Tracker Data`.
    Damaged { folder: PathBuf, backups: PathBuf, last_backup: Option<String> },
}

/// What choosing a folder would do, shown before the user confirms.
#[derive(Debug, Serialize)]
pub struct FolderPreview {
    /// The folder that will actually be used.
    pub working_folder: PathBuf,
    /// True when `working_folder` is a new subfolder of the picked one.
    pub subfolder: bool,
    pub existing: Option<ExistingData>,
    /// Name of the sync folder this is inside, such as "OneDrive".
    pub synced_by: Option<String>,
}

/// Records already in a folder. The counts are missing when the database cannot be read.
#[derive(Debug, Serialize)]
pub struct ExistingData {
    pub applications: Option<usize>,
    /// `YYYY-MM-DD`
    pub last_changed: Option<String>,
}

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct Settings {
    working_folder: Option<PathBuf>,
    /// One of `THEMES`, or empty.
    theme: String,
}

impl Places {
    pub fn open(&self, outside: Outside) -> Result<Opened> {
        self.opened(outside, true)
    }

    /// Opens the records again during a run, without adding a backup to the ones kept.
    pub fn reopen(&self, outside: Outside) -> Result<Opened> {
        self.opened(outside, false)
    }

    fn opened(&self, outside: Outside, back_up: bool) -> Result<Opened> {
        let Some(folder) = self.working_folder() else {
            return Ok(Opened::ChooseFolder);
        };
        // SQLite would take an emptied file for a new database and show an empty list.
        let database = fs::metadata(folder.join(DATA).join(crate::DATABASE_FILE));
        if !database.is_ok_and(|file| file.is_file() && file.len() > 0) {
            return Ok(Opened::Missing(folder));
        }
        let data = folder.join(DATA);
        match Store::load(&data, outside, back_up) {
            Ok(store) => Ok(Opened::Ready(store)),
            Err(Error::Damaged) => Ok(Opened::Damaged {
                backups: data.join(backups::FOLDER),
                last_backup: backups::last(&data),
                folder: data,
            }),
            Err(error) => Err(error),
        }
    }

    pub fn preview(&self, picked: &Path) -> Result<FolderPreview> {
        if self.is_in_job_folder(picked) {
            return Err(Error::refused("Job holds your job folders. Choose the folder that contains it."));
        }
        // The records folder itself stands for the working folder around it.
        let picked = match (picked.file_name(), picked.parent()) {
            (Some(name), Some(parent))
                if name.eq_ignore_ascii_case(DATA) && picked.join(crate::DATABASE_FILE).is_file() =>
            {
                parent
            }
            _ => picked,
        };
        let subfolder = !self.holds_only_ours(picked)?;
        let working_folder = if subfolder { picked.join(OWN_SUBFOLDER) } else { picked.to_path_buf() };
        let database = working_folder.join(DATA).join(crate::DATABASE_FILE);
        let existing = database.is_file().then(|| {
            let (applications, last_changed) = crate::store::summary(&database).unzip();
            ExistingData { applications, last_changed: last_changed.flatten() }
        });
        let synced_by = self
            .sync_folders
            .iter()
            .find(|synced| is_inside(&working_folder, synced))
            .and_then(|synced| Some(synced.file_name()?.to_string_lossy().into_owned()));
        Ok(FolderPreview { working_folder, subfolder, existing, synced_by })
    }

    /// True for the `Job` folder of a working folder, and anything under it.
    fn is_in_job_folder(&self, picked: &Path) -> bool {
        picked.ancestors().any(|folder| {
            folder.file_name().is_some_and(|name| name.eq_ignore_ascii_case(JOB))
                && folder.parent().is_some_and(|parent| {
                    parent.join(DATA).is_dir() || same_path(parent, &self.suggested)
                })
        })
    }

    fn holds_only_ours(&self, picked: &Path) -> Result<bool> {
        if same_path(picked, &self.suggested) || picked.join(DATA).is_dir() || !picked.exists() {
            return Ok(true);
        }
        for entry in fs::read_dir(picked)? {
            let name = entry?.file_name().to_string_lossy().to_lowercase();
            if name != JOB.to_lowercase() && name != "desktop.ini" {
                return Ok(false);
            }
        }
        Ok(true)
    }

    /// Makes `picked` the working folder and opens it.
    pub fn choose(&self, picked: &Path, outside: Outside) -> Result<Store> {
        let folder = self.preview(picked)?.working_folder;
        let store = Store::open(&folder.join(DATA), outside)?;
        fs::create_dir_all(folder.join(JOB))?;
        self.remember(&folder)?;
        Ok(store)
    }

    /// The chosen folder, if one is remembered.
    pub fn working_folder(&self) -> Option<PathBuf> {
        self.settings().working_folder
    }

    /// The chosen look: `light`, `dark`, or `system` to follow Windows.
    pub fn theme(&self) -> &'static str {
        let chosen = self.settings().theme;
        THEMES.into_iter().find(|theme| *theme == chosen).unwrap_or(THEMES[0])
    }

    pub fn set_theme(&self, theme: &str) -> Result<()> {
        if !THEMES.contains(&theme) {
            return Err(Error::refused("Unknown theme"));
        }
        // Rewriting a file that cannot be read would forget the working folder kept in it.
        self.save(&Settings { theme: theme.into(), ..self.read_settings()? })
    }

    fn settings(&self) -> Settings {
        self.read_settings().unwrap_or_default()
    }

    /// The defaults where there is no file yet; an error where there is one that cannot be read.
    fn read_settings(&self) -> Result<Settings> {
        match fs::read(&self.settings_file) {
            Ok(text) => serde_json::from_slice(&text).map_err(|_| Error::refused("The settings file can't be read")),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(Settings::default()),
            Err(error) => Err(error.into()),
        }
    }

    pub(crate) fn remember(&self, folder: &Path) -> Result<()> {
        self.save(&Settings { working_folder: Some(folder.to_path_buf()), ..self.settings() })
    }

    fn save(&self, settings: &Settings) -> Result<()> {
        let text = serde_json::to_vec_pretty(settings).map_err(|e| Error::Io(e.into()))?;
        if let Some(parent) = self.settings_file.parent() {
            fs::create_dir_all(parent)?;
        }
        // Written beside the file and renamed, so a crash never leaves half a setting.
        let draft = self.settings_file.with_extension("new");
        fs::write(&draft, text)?;
        fs::rename(&draft, &self.settings_file)?;
        Ok(())
    }
}

/// Windows ignores case in paths.
fn parts(path: &Path) -> Vec<String> {
    path.components().map(|c| c.as_os_str().to_string_lossy().to_lowercase()).collect()
}

fn same_path(a: &Path, b: &Path) -> bool {
    parts(a) == parts(b)
}

fn is_inside(path: &Path, folder: &Path) -> bool {
    parts(path).starts_with(&parts(folder))
}
