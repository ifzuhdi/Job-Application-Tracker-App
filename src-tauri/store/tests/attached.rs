//! Files attached in the app before job folders: kept as they are, and only touched when
//! their job is deleted.

mod common;

use common::*;
use std::fs;
use tempfile::tempdir;
use tracker_store::{Fields, Store};

fn working(dir: &tempfile::TempDir, bin: &Bin) -> Store {
    fs::create_dir_all(dir.path().join("Job")).unwrap();
    Store::open(&dir.path().join("Tracker Data"), outside_with(wednesday(), bin)).unwrap()
}

fn job() -> Fields {
    Fields { job_title: "Optics Engineer".into(), company: "Lumen Werke".into(), city: "Berlin".into(), ..Default::default() }
}

#[test]
fn deleting_a_job_sends_its_old_attached_files_to_the_recycle_bin() {
    let dir = tempdir().unwrap();
    let bin = Bin::default();
    let mut store = working(&dir, &bin);
    let id = store.create(job()).unwrap().id;
    let data = dir.path().join("Tracker Data");
    let resume = old_attached(&data, &id, "resume", "Resume.pdf");
    let degree = old_attached(&data, &id, "certificate", "Degree.pdf");

    let kept = store.remove(&id).unwrap();

    assert!(kept.is_empty());
    let mut taken = bin.taken.lock().unwrap().clone();
    taken.sort();
    assert_eq!(taken, ["Degree.pdf", "Resume.pdf"]);
    assert!(!resume.exists() && !degree.exists());
}

#[test]
fn an_old_file_the_recycle_bin_cannot_take_is_kept_and_named() {
    let dir = tempdir().unwrap();
    let bin = Bin { refuses: true, ..Default::default() };
    let mut store = working(&dir, &bin);
    let id = store.create(job()).unwrap().id;
    let resume = old_attached(&dir.path().join("Tracker Data"), &id, "resume", "Resume.pdf");

    let kept = store.remove(&id).unwrap();

    assert_eq!(kept.len(), 1);
    assert!(kept[0].starts_with("Resume.pdf could not be moved to the Recycle Bin"));
    assert!(resume.exists());
}

#[test]
fn deleting_a_job_leaves_its_job_folder_as_it_was() {
    let dir = tempdir().unwrap();
    let mut store = working(&dir, &Bin::default());
    let app = store.create(job()).unwrap();
    let folder = dir.path().join(app.folder.unwrap());
    fs::write(folder.join("Resume.pdf"), "%PDF-1.4").unwrap();
    old_attached(&dir.path().join("Tracker Data"), &app.id, "resume", "Resume.pdf");

    store.remove(&app.id).unwrap();

    assert_eq!(fs::read_to_string(folder.join("Resume.pdf")).unwrap(), "%PDF-1.4");
}

#[test]
fn opening_the_app_changes_nothing_in_the_old_attached_files() {
    let dir = tempdir().unwrap();
    let mut store = working(&dir, &Bin::default());
    let id = store.create(job()).unwrap().id;
    let resume = old_attached(&dir.path().join("Tracker Data"), &id, "resume", "Resume.pdf");
    let before = fs::read(&resume).unwrap();
    drop(store);

    let store = working(&dir, &Bin::default());
    store.list().unwrap();

    assert_eq!(fs::read(&resume).unwrap(), before);
    let db = rusqlite::Connection::open(dir.path().join("Tracker Data").join(tracker_store::DATABASE_FILE)).unwrap();
    let rows: i64 = db.query_row("SELECT count(*) FROM documents", [], |row| row.get(0)).unwrap();
    assert_eq!(rows, 1);
}
