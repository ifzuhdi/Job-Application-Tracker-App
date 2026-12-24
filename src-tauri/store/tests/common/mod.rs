#![allow(dead_code)]
use chrono::{DateTime, TimeZone, Utc};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use tempfile::TempDir;
use tracker_store::{Fields, Outside, Store};

pub fn at(y: i32, mo: u32, d: u32, h: u32, mi: u32) -> DateTime<Utc> {
    Utc.with_ymd_and_hms(y, mo, d, h, mi, 0).unwrap()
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

pub fn open(dir: &TempDir, now: DateTime<Utc>) -> Store {
    Store::open(dir.path(), outside(now)).unwrap()
}

pub fn titled(title: &str) -> Fields {
    Fields { job_title: title.into(), ..Default::default() }
}

/// Wednesday 16 December 2026, 11:00 in Germany.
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
