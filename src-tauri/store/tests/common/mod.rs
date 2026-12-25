#![allow(dead_code)]
use chrono::{DateTime, Local, TimeZone, Utc};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use tempfile::TempDir;
use tracker_store::{Fields, Outside, Store};

pub fn at(y: i32, mo: u32, d: u32, h: u32, mi: u32) -> DateTime<Utc> {
    Utc.with_ymd_and_hms(y, mo, d, h, mi, 0).unwrap()
}

/// A time as this PC's clock shows it, whatever its time zone.
pub fn local(y: i32, mo: u32, d: u32, h: u32, mi: u32) -> DateTime<Utc> {
    Local.with_ymd_and_hms(y, mo, d, h, mi, 0).unwrap().with_timezone(&Utc)
}

/// A pretend Recycle Bin: remembers what it was given, or refuses like a locked file.
#[derive(Clone, Default)]
pub struct Bin {
    pub taken: Arc<Mutex<Vec<String>>>,
    pub refuses: bool,
}

pub fn outside_with(now: DateTime<Utc>, bin: &Bin) -> Outside {
    let bin = bin.clone();
    Outside {
        clock: Box::new(move || now),
        recycle: Box::new(move |file: &Path| {
            if bin.refuses {
                return Err(std::io::Error::other("in use"));
            }
            bin.taken.lock().unwrap().push(file.file_name().unwrap().to_string_lossy().into_owned());
            fs::remove_file(file)
        }),
    }
}

pub fn outside(now: DateTime<Utc>) -> Outside {
    outside_with(now, &Bin::default())
}

/// The records of a working folder as the app lays it out: `Tracker Data` beside `Job`.
pub fn records(dir: &TempDir) -> PathBuf {
    fs::create_dir_all(dir.path().join("Job")).unwrap();
    dir.path().join("Tracker Data")
}

pub fn open(dir: &TempDir, now: DateTime<Utc>) -> Store {
    Store::open(&records(dir), outside(now)).unwrap()
}

/// The company the made-up jobs are at, unless a test names another. Saving needs one.
pub const COMPANY: &str = "Northwind Robotics";

/// The rest of a job's fields: empty, apart from the company saving needs.
pub fn rest() -> Fields {
    Fields { company: COMPANY.into(), ..Default::default() }
}

pub fn titled(title: &str) -> Fields {
    Fields { job_title: title.into(), company: COMPANY.into(), ..Default::default() }
}

/// Wednesday 16 December 2026, the same day in nearly every time zone.
pub fn wednesday() -> DateTime<Utc> {
    at(2026, 12, 16, 10, 0)
}

/// A new application applied for on `date`. Returns its id.
pub fn applied(store: &mut Store, title: &str, date: &str) -> String {
    store.create(Fields { applied_date: date.into(), ..titled(title) }).unwrap().id
}

/// The titles of the applications `ids`, sorted, so a test reads by name.
pub fn titles_of(store: &Store, ids: &[String]) -> Vec<String> {
    let apps = store.list().unwrap();
    let mut titles: Vec<String> =
        ids.iter().map(|id| apps.iter().find(|app| &app.id == id).unwrap().job_title.clone()).collect();
    titles.sort();
    titles
}

/// A made-up PDF, written where the user might keep it.
pub fn pdf(dir: &TempDir, name: &str) -> PathBuf {
    let path = dir.path().join("Downloads").join(name);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(&path, format!("%PDF-1.4\nmade-up {name}\n%%EOF\n")).unwrap();
    path
}

/// A file attached in the app before job folders, as it sits in the records: a row in the
/// database and the file under `files`. Returns the file's path.
pub fn old_attached(data_dir: &Path, application: &str, kind: &str, name: &str) -> PathBuf {
    let relative = format!("files/{application}-{kind}/{name}");
    let path = data_dir.join(&relative);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(&path, format!("%PDF-1.4\nmade-up {name}\n%%EOF\n")).unwrap();
    let db = rusqlite::Connection::open(data_dir.join(tracker_store::DATABASE_FILE)).unwrap();
    db.execute(
        "INSERT INTO documents (id, application_id, kind, name, size, added, path) VALUES (?1, ?2, ?3, ?4, 30, '2026-11-02', ?5)",
        rusqlite::params![format!("{application}-{kind}-{name}"), application, kind, name, relative],
    )
    .unwrap();
    path
}

/// Makes `id` a job saved before job folders: its empty folder goes and the records forget it.
pub fn without_folder(dir: &TempDir, id: &str) {
    let db = rusqlite::Connection::open(records(dir).join(tracker_store::DATABASE_FILE)).unwrap();
    let folder: Option<String> = db.query_row("SELECT folder FROM applications WHERE id = ?1", [id], |row| row.get(0)).unwrap();
    if let Some(folder) = folder {
        let _ = fs::remove_dir(dir.path().join(folder));
    }
    db.execute("UPDATE applications SET folder = NULL WHERE id = ?1", [id]).unwrap();
}
