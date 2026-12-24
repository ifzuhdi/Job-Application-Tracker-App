//! Each job's folder under `Job` in the working folder. The app makes folders and reads what
//! is in them; it never writes, moves, renames or deletes anything inside one.

use std::collections::HashMap;
use std::fs;
use std::io::ErrorKind;
use std::path::{Component, Path, PathBuf};

use serde::Serialize;

use crate::{Application, Error, Result, Store};

const JOB: &str = "Job";
/// Written when the existing folders were copied by hand: application id to a folder under
/// `Job`, such as `Company\\[City] Job name`. Read once, never changed.
const MAP: &str = "folder-map.json";
const MAP_READ: &str = "folder-map";
const COMPANY_CHARS: usize = 50;
const JOB_CHARS: usize = 80;
/// The longest folder path made, so a file name still fits under Word's limit of 218.
const LONGEST_PATH: usize = 160;
/// Words Windows keeps for devices, which cannot name a folder.
const RESERVED: [&str; 22] = [
    "CON", "PRN", "AUX", "NUL", "COM1", "COM2", "COM3", "COM4", "COM5", "COM6", "COM7", "COM8", "COM9", "LPT1",
    "LPT2", "LPT3", "LPT4", "LPT5", "LPT6", "LPT7", "LPT8", "LPT9",
];
/// Kinds of file by ending, and whether a click opens them. Anything else is only shown.
const KINDS: [(&[&str], &str); 7] = [
    (&["pdf"], "PDF"),
    (&["doc", "docx", "odt", "rtf"], "Word"),
    (&["xls", "xlsx", "ods", "csv"], "Excel"),
    (&["ppt", "pptx", "odp"], "PowerPoint"),
    (&["txt", "md"], "Text"),
    (&["png", "jpg", "jpeg", "gif", "bmp", "webp", "heic", "tif", "tiff"], "Picture"),
    (&["exe", "msi", "bat", "cmd", "com", "ps1", "vbs", "js", "lnk", "scr"], "Program"),
];

/// A job's folder and what is in it.
#[derive(Debug, Serialize)]
pub struct JobFolder {
    pub path: PathBuf,
    /// False when the folder is not there any more.
    pub there: bool,
    /// By name, ignoring case.
    pub files: Vec<FolderFile>,
}

/// What reading the map file did.
#[derive(Debug, PartialEq, Serialize)]
pub struct Connected {
    pub connected: usize,
    /// Entries in the map file.
    pub listed: usize,
}

#[derive(Debug, Serialize)]
pub struct FolderFile {
    pub name: String,
    /// "PDF", "Word", "Picture", "Folder", or the ending in capitals.
    pub kind: String,
    /// Bytes; none for a folder.
    pub size: Option<u64>,
    /// Whether a click opens it. Anything else is only shown in Explorer.
    pub opens: bool,
}

impl Store {
    /// The working folder, when the records sit in its `Tracker Data` as the app lays them out.
    fn working(&self) -> Option<&Path> {
        self.dir
            .file_name()
            .filter(|name| name.eq_ignore_ascii_case(crate::folder::DATA))
            .and_then(|_| self.dir.parent())
    }

    /// Makes the job's folder if it has a company and none yet, and records it. Saving the job
    /// does not depend on this: a folder that cannot be made, or is already there, is left out.
    pub(crate) fn make_folder(&self, app: &mut Application) {
        if app.folder.is_some() || app.company.is_empty() {
            return;
        }
        let Some(working) = self.working() else { return };
        let Ok(relative) = make(working, app) else { return };
        let saved = self.db.execute("UPDATE applications SET folder = ?2 WHERE id = ?1", (&app.id, &relative));
        if saved.is_ok() {
            app.folder = Some(relative);
        }
    }

    /// Connects the folders named in the map file, once. None when there is nothing to do:
    /// no map file, or it was read before. Only a folder that is there under `Job`, claimed by
    /// exactly one job without a folder, and nobody's folder yet, is connected.
    pub fn connect_folders(&mut self) -> Result<Option<Connected>> {
        let Some(working) = self.working().map(Path::to_path_buf) else { return Ok(None) };
        let read: bool =
            self.db.query_row("SELECT EXISTS (SELECT 1 FROM done WHERE step = ?1)", [MAP_READ], |r| r.get(0))?;
        if read {
            return Ok(None);
        }
        let Ok(text) = fs::read_to_string(self.dir.join(MAP)) else { return Ok(None) };
        // A file that cannot be read connects nothing; it is not tried again.
        let entries: serde_json::Map<String, serde_json::Value> = serde_json::from_str(&text).unwrap_or_default();
        let apps = self.list()?;
        let waiting = |id: &str| apps.iter().any(|app| app.id == id && app.folder.is_none());
        let used: Vec<String> = apps.iter().filter_map(|app| app.folder.as_deref()).map(str::to_lowercase).collect();
        let claims: Vec<(&String, String)> = entries
            .iter()
            .filter(|(id, _)| waiting(id))
            .filter_map(|(id, value)| Some((id, under_job(value.as_str()?)?)))
            .collect();
        let mut claimed: HashMap<String, usize> = HashMap::new();
        for (_, folder) in &claims {
            *claimed.entry(folder.to_lowercase()).or_default() += 1;
        }
        let change = self.db.transaction()?;
        let mut connected = 0;
        for (id, folder) in &claims {
            let key = folder.to_lowercase();
            if claimed[&key] == 1 && !used.contains(&key) && working.join(folder).is_dir() {
                connected +=
                    change.execute("UPDATE applications SET folder = ?2 WHERE id = ?1 AND folder IS NULL", (id, folder))?;
            }
        }
        change.execute("INSERT INTO done (step) VALUES (?1)", [MAP_READ])?;
        change.commit()?;
        Ok(Some(Connected { connected, listed: entries.len() }))
    }

    /// What is in a job's folder.
    pub fn job_folder(&self, id: &str) -> Result<JobFolder> {
        let path = self.folder_path(id)?;
        let Ok(entries) = fs::read_dir(&path) else {
            return Ok(JobFolder { there: path.is_dir(), path, files: Vec::new() });
        };
        let mut files: Vec<FolderFile> = entries
            .filter_map(|entry| entry.ok())
            .filter_map(|entry| {
                let name = entry.file_name().to_string_lossy().into_owned();
                let meta = entry.metadata().ok()?;
                if name.eq_ignore_ascii_case("desktop.ini") || name.starts_with("~$") {
                    return None;
                }
                Some(if meta.is_dir() {
                    FolderFile { name, kind: "Folder".into(), size: None, opens: false }
                } else {
                    let (kind, opens) = kind_of(&name);
                    FolderFile { name, kind, size: Some(meta.len()), opens }
                })
            })
            .collect();
        files.sort_by_key(|file| file.name.to_lowercase());
        Ok(JobFolder { path, there: true, files })
    }

    /// One entry of a job's folder and whether it may be opened, never anything outside it.
    pub fn folder_file(&self, id: &str, name: &str) -> Result<(PathBuf, bool)> {
        let folder = self.folder_path(id)?;
        let mut parts = Path::new(name).components();
        let (Some(Component::Normal(part)), None) = (parts.next(), parts.next()) else {
            return Err(Error::refused("That file is not in the job folder"));
        };
        let path = folder.join(part);
        if !path.exists() {
            return Err(Error::refused(format!("The file is not there: {}", path.display())));
        }
        let opens = path.is_file() && kind_of(name).1;
        Ok((path, opens))
    }

    fn folder_path(&self, id: &str) -> Result<PathBuf> {
        let relative = self.get(id)?.folder.ok_or_else(|| Error::refused("This job has no folder"))?;
        let working = self.working().ok_or_else(|| Error::refused("This job has no folder"))?;
        Ok(working.join(relative))
    }
}

/// A folder named relative to `Job` as `Job/...` with "/" between parts; none if it would
/// leave `Job`.
fn under_job(named: &str) -> Option<String> {
    let parts: Vec<&str> = named.split(['\\', '/']).filter(|part| !part.is_empty()).collect();
    let plain = |part: &&str| *part != "." && *part != ".." && !part.contains(':');
    (!parts.is_empty() && parts.iter().all(plain)).then(|| format!("{JOB}/{}", parts.join("/")))
}

/// Makes `Job/company/[City] Job name` and returns it relative to the working folder.
fn make(working: &Path, app: &Application) -> std::io::Result<String> {
    let jobs = working.join(JOB);
    let wanted = safe(&app.company, COMPANY_CHARS);
    // One company has one folder, whatever case it was typed in.
    let company = fs::read_dir(&jobs)
        .ok()
        .and_then(|entries| {
            entries
                .filter_map(|entry| entry.ok())
                .map(|entry| entry.file_name().to_string_lossy().into_owned())
                .find(|name| name.to_lowercase() == wanted.to_lowercase())
        })
        .unwrap_or(wanted);
    let named = if app.city.is_empty() { app.job_title.clone() } else { format!("[{}] {}", app.city, app.job_title) };
    let base = jobs.join(&company);
    let room = LONGEST_PATH.saturating_sub(base.to_string_lossy().chars().count() + 1).max(16);
    let job = safe(&named, JOB_CHARS.min(room));
    fs::create_dir_all(&base)?;
    // Never takes over a folder that is already there.
    match fs::create_dir(base.join(&job)) {
        Err(error) if error.kind() == ErrorKind::AlreadyExists => Err(error),
        other => other,
    }?;
    Ok(format!("{JOB}/{company}/{job}"))
}

/// A name Windows accepts: forbidden characters become "_", no trailing dot or space, no
/// device name, at most `most` characters.
fn safe(name: &str, most: usize) -> String {
    let replaced: String =
        name.chars().map(|c| if c.is_control() || r#"<>:"/\|?*"#.contains(c) { '_' } else { c }).collect();
    let cut: String = replaced.trim().chars().take(most).collect();
    let mut cut = cut.trim_end_matches([' ', '.']).to_string();
    if cut.is_empty() {
        cut = "_".into();
    }
    let stem = cut.split('.').next().unwrap_or_default().trim_end();
    if RESERVED.iter().any(|word| word.eq_ignore_ascii_case(stem)) {
        cut.push('_');
    }
    cut
}

fn kind_of(name: &str) -> (String, bool) {
    let ending = Path::new(name).extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
    match KINDS.iter().find(|(endings, _)| endings.contains(&ending.as_str())) {
        Some((_, "Program")) => ("Program".into(), false),
        Some((_, kind)) => ((*kind).into(), true),
        None if ending.is_empty() => ("File".into(), false),
        None => (ending.to_uppercase(), false),
    }
}
