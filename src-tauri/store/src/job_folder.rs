//! Each job's folder under `Job` in the working folder. The app makes folders and reads what
//! is in them; it never writes, moves, renames or deletes anything inside one.

use std::collections::HashMap;
use std::ffi::OsStr;
use std::fs;
use std::path::{Component, Path, PathBuf};

use serde::Serialize;

use crate::folder::{JOB, TEMPLATES};
use crate::names::{company_folder, job_name, make, plain, room, suffix, IfThere};
use crate::{Application, Error, Result, Store};

/// Written when the existing folders were copied by hand: application id to a folder under
/// `Job`, such as `Company\\[City] Job name`. Read once, never changed.
const MAP: &str = "folder-map.json";
const MAP_READ: &str = "folder-map";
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
    /// The PDFs in it, by name ignoring case.
    pub pdfs: Vec<FolderFile>,
    /// Everything else, subfolders too, by name ignoring case.
    pub others: Vec<FolderFile>,
}

/// A folder with a job's name that is there and belongs to no job, as the warning shows it.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct SameNamed {
    /// Relative to the working folder.
    pub folder: String,
    pub company: String,
    /// The folder's own name.
    pub name: String,
    /// Files and folders directly inside.
    pub files: usize,
    /// `YYYY-MM-DD` of the newest change in it.
    pub changed: String,
    /// What a new dated folder beside it would be called.
    pub dated: String,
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
    pub(crate) fn working(&self) -> Option<&Path> {
        self.dir
            .file_name()
            .filter(|name| name.eq_ignore_ascii_case(crate::folder::DATA))
            .and_then(|_| self.dir.parent())
    }

    /// Finds or makes the folder a job is saved with: relative to the working folder, and
    /// whether it was made now. The job is saved only once this has worked. A same-named
    /// folder that belongs to no job is used or passed over as `same_named` says, or else
    /// left for the user to decide; one that belongs to another job gets a dated folder.
    pub(crate) fn place_folder(&self, app: &Application, same_named: &str) -> Result<(String, bool)> {
        let working = self.working().ok_or(Error::NoWorkingFolder)?;
        let used = self.used_folders()?;
        if same_named == "use" {
            let named = plain(working, app);
            if working.join(&named).is_dir() && !used.contains(&named.to_lowercase()) {
                return Ok((named, false));
            }
        }
        let if_there = if same_named == "dated" { IfThere::New } else { IfThere::Offer };
        match make(working, app, &self.mark(), &used, if_there) {
            Ok(Some(relative)) => Ok((relative, true)),
            Ok(None) => Err(Error::SameNamed(Box::new(self.same_named(working, app)))),
            // "Access is denied. (os error 5)" reads as "Access is denied."
            Err(e) => Err(Error::FolderNotMade(e.to_string().split(" (os error").next().unwrap_or_default().to_string())),
        }
    }

    /// Takes away a folder `place_folder` made, when the job could not be saved after all. Only
    /// an empty folder is removed.
    pub(crate) fn unplace_folder(&self, relative: &str) {
        if let Some(working) = self.working() {
            let _ = fs::remove_dir(working.join(relative));
        }
    }

    /// "Make folder": a folder for a job without one, marked with the date if the name is taken.
    pub fn make_new_folder(&mut self, id: &str) -> Result<Application> {
        let app = self.get(id)?;
        if app.folder.is_some() {
            return Err(Error::refused("This job already has a folder"));
        }
        if app.company.is_empty() {
            return Err(Error::refused("Add the company to make a folder"));
        }
        let working = self.working().ok_or_else(|| Error::refused("Choose a working folder first"))?;
        let made = make(working, &app, &self.mark(), &self.used_folders()?, IfThere::New)
            .map_err(|e| Error::refused(format!("The folder could not be made: {e}")))?
            .ok_or_else(|| Error::refused("The folder could not be made"))?;
        self.set_folder(id, &made)
    }

    /// The folder with this job's name when it is there and belongs to no job, to be offered.
    pub fn same_named_folder(&self, id: &str) -> Result<Option<SameNamed>> {
        let app = self.get(id)?;
        let Some(working) = self.working() else { return Ok(None) };
        if app.folder.is_some() || app.company.is_empty() {
            return Ok(None);
        }
        let named = plain(working, &app);
        let used = self.used_folders()?;
        let offered = working.join(&named).is_dir() && !used.contains(&named.to_lowercase());
        Ok(offered.then(|| self.same_named(working, &app)))
    }

    /// What the warning shows of the same-named folder of `app`.
    fn same_named(&self, working: &Path, app: &Application) -> SameNamed {
        let company = company_folder(working, app);
        let most = room(working, &company);
        let name = job_name(app, most, "");
        let folder = format!("{JOB}/{company}/{name}");
        let path = working.join(&folder);
        let entries: Vec<fs::DirEntry> = fs::read_dir(&path).map(|e| e.filter_map(|e| e.ok()).collect()).unwrap_or_default();
        let newest = entries
            .iter()
            .filter_map(|e| e.metadata().ok()?.modified().ok())
            .chain(fs::metadata(&path).ok().and_then(|m| m.modified().ok()))
            .max()
            .map(|time| crate::dates::today(time.into()))
            .unwrap_or_default();
        let mark = self.mark();
        let company_path = path.parent().map(Path::to_path_buf).unwrap_or_default();
        let dated = (1..100)
            .map(|n| job_name(app, most, &suffix(n, &mark)))
            .find(|candidate| !company_path.join(candidate).exists())
            .unwrap_or_default();
        SameNamed { folder, company, name, files: entries.len(), changed: newest, dated }
    }

    /// "Choose folder": connects a folder inside the working folder that is no other job's.
    pub fn use_folder(&mut self, id: &str, chosen: &Path) -> Result<Application> {
        let app = self.get(id)?;
        let working = self.working().ok_or_else(|| Error::refused("Choose a working folder first"))?;
        // A folder the app offered comes relative to the working folder.
        let chosen = &working.join(chosen);
        let base = working.canonicalize().unwrap_or_else(|_| working.to_path_buf());
        let full = chosen.canonicalize().unwrap_or_else(|_| chosen.to_path_buf());
        let relative = full
            .strip_prefix(&base)
            .or_else(|_| chosen.strip_prefix(working))
            .ok()
            .filter(|r| r.components().next().is_some() && r.components().all(|c| matches!(c, Component::Normal(_))))
            .map(Path::to_path_buf);
        let Some(relative) = relative else {
            return Err(Error::refused("Choose a folder inside your working folder"));
        };
        let named: Vec<String> = relative.components().map(|c| c.as_os_str().to_string_lossy().into_owned()).collect();
        if named[0].eq_ignore_ascii_case(crate::folder::DATA) {
            return Err(Error::refused("The app's own records cannot be a job folder"));
        }
        if named[0].eq_ignore_ascii_case(TEMPLATES) {
            return Err(Error::refused("The templates cannot be a job folder"));
        }
        if !working.join(&relative).is_dir() {
            return Err(Error::refused("That folder is not there"));
        }
        let named = named.join("/");
        let owner = self.list()?.into_iter().find(|other| {
            other.id != app.id && other.folder.as_deref().is_some_and(|f| f.eq_ignore_ascii_case(&named))
        });
        if let Some(owner) = owner {
            let company = if owner.company.is_empty() { String::new() } else { format!(" at {}", owner.company) };
            return Err(Error::refused(format!("That folder belongs to {}{company}", owner.job_title)));
        }
        self.set_folder(id, &named)
    }

    fn set_folder(&mut self, id: &str, relative: &str) -> Result<Application> {
        crate::store::set_folder(&self.db, id, relative)?;
        self.get(id)
    }

    /// Every job's folder, in lower case.
    fn used_folders(&self) -> Result<Vec<String>> {
        let mut query = self.db.prepare("SELECT folder FROM applications WHERE folder IS NOT NULL")?;
        let rows = query.query_map([], |row| row.get::<_, String>(0))?;
        Ok(rows.collect::<rusqlite::Result<Vec<String>>>()?.iter().map(|f| f.to_lowercase()).collect())
    }

    /// Today as `DD-MM-YYYY` on this PC's clock, for marking a second folder.
    fn mark(&self) -> String {
        let today = crate::dates::today((self.outside.clock)());
        format!("{}-{}-{}", &today[8..10], &today[5..7], &today[..4])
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
        // Rebuilt part by part, so it reads with backslashes throughout.
        let path: PathBuf = self.folder_path(id)?.components().collect();
        let Ok(entries) = fs::read_dir(&path) else {
            return Ok(JobFolder { there: path.is_dir(), path, pdfs: Vec::new(), others: Vec::new() });
        };
        let mut files: Vec<FolderFile> = entries
            .filter_map(|entry| entry.ok())
            .filter_map(|entry| {
                let name = entry.file_name().to_string_lossy().into_owned();
                let meta = entry.metadata().ok()?;
                if hidden_file(&name) {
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
        let (pdfs, others) = files.into_iter().partition(|file| file.kind == "PDF");
        Ok(JobFolder { path, there: true, pdfs, others })
    }

    /// One entry of a job's folder and whether it may be opened, never anything outside it.
    pub fn folder_file(&self, id: &str, name: &str) -> Result<(PathBuf, bool)> {
        let folder = self.folder_path(id)?;
        let part = single_name(name).ok_or_else(|| Error::refused("That file is not in the job folder"))?;
        let path = folder.join(part);
        if !path.exists() {
            return Err(Error::refused(format!("The file is not there: {}", path.display())));
        }
        let opens = path.is_file() && kind_of(name).1;
        Ok((path, opens))
    }

    /// Where a folder under `Job` is, given as `Job/...`, so it can be looked into before it is
    /// chosen. Nothing outside `Job` is given.
    pub fn folder_under_job(&self, relative: &str) -> Result<PathBuf> {
        let working = self.working().ok_or(Error::NoWorkingFolder)?;
        let inside = relative.strip_prefix(&format!("{JOB}/")).and_then(under_job);
        let path = inside.map(|inside| working.join(inside)).filter(|path| path.is_dir());
        path.ok_or_else(|| Error::refused("That folder is not there"))
    }

    /// The job's folder, which must be there; it is never made here.
    pub(crate) fn existing_folder(&self, id: &str) -> Result<PathBuf> {
        let path = self.folder_path(id)?;
        if !path.is_dir() {
            return Err(Error::refused("This job's folder is not there any more"));
        }
        Ok(path)
    }

    pub(crate) fn folder_path(&self, id: &str) -> Result<PathBuf> {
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

/// Files Windows and Office leave behind, which are never listed.
pub(crate) fn hidden_file(name: &str) -> bool {
    name.eq_ignore_ascii_case("desktop.ini") || name.starts_with("~$")
}

/// `name` when it is one plain file name, so it cannot lead outside its folder.
pub(crate) fn single_name(name: &str) -> Option<&OsStr> {
    let mut parts = Path::new(name).components();
    match (parts.next(), parts.next()) {
        (Some(Component::Normal(part)), None) => Some(part),
        _ => None,
    }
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
