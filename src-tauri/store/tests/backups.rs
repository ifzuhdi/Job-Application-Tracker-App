mod common;
use common::*;
use std::fs;
use std::path::{Path, PathBuf};
use tempfile::{tempdir, TempDir};
use tracker_store::{Opened, Places, Store};

fn backups_in(data: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(data.join("backups"))
        .map(|entries| entries.map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).collect())
        .unwrap_or_default();
    names.sort();
    names
}

fn count_in(database: &Path) -> i64 {
    rusqlite::Connection::open(database).unwrap().query_row("SELECT count(*) FROM applications", [], |r| r.get(0)).unwrap()
}

/// A data folder with one application in it.
fn with_one() -> (TempDir, PathBuf) {
    let dir = tempdir().unwrap();
    let data = dir.path().join("Tracker Data");
    Store::open(&data, outside(local(2026, 3, 1, 9, 0))).unwrap().create(titled("Optics Engineer")).unwrap();
    (dir, data)
}

#[test]
fn each_start_keeps_a_dated_copy_of_the_records() {
    let (_dir, data) = with_one();
    // There was nothing to copy at the very first start.
    assert!(backups_in(&data).is_empty());

    let store = Store::open(&data, outside(local(2026, 3, 5, 9, 30))).unwrap();

    // Named by the PC's clock.
    assert_eq!(backups_in(&data), ["tracker-2026-03-05_093000.db"]);
    assert_eq!(count_in(&data.join("backups").join("tracker-2026-03-05_093000.db")), 1);
    let state = store.backup_state();
    assert_eq!((state.last.as_deref(), state.failed), (Some("2026-03-05T09:30"), false));
}

#[test]
fn the_last_fourteen_backups_are_kept_and_other_files_are_left_alone() {
    let (_dir, data) = with_one();
    fs::create_dir_all(data.join("backups")).unwrap();
    fs::write(data.join("backups").join("tracker-before-my-trip.db"), "mine").unwrap();

    for day in 2..=17 {
        Store::open(&data, outside(local(2026, 3, day, 9, 0))).unwrap();
    }
    // Twice in one second.
    Store::open(&data, outside(local(2026, 3, 17, 9, 0))).unwrap();

    let names = backups_in(&data);
    assert_eq!(names.len(), 15);
    assert!(names.contains(&"tracker-before-my-trip.db".to_string()));
    assert_eq!(names[0], "tracker-2026-03-05_090000.db");
    assert!(names.contains(&"tracker-2026-03-17_090000.db".to_string()));
    assert!(names.contains(&"tracker-2026-03-17_090000-2.db".to_string()));
}

#[test]
fn a_backup_that_cannot_be_written_is_reported_and_the_records_still_open() {
    let (_dir, data) = with_one();
    Store::open(&data, outside(local(2026, 3, 2, 9, 0))).unwrap();
    let taken = backups_in(&data);
    // A file where the folder should be.
    fs::rename(data.join("backups"), data.join("old backups")).unwrap();
    fs::write(data.join("backups"), "in the way").unwrap();

    let store = Store::open(&data, outside(local(2026, 3, 3, 9, 0))).unwrap();

    assert!(store.backup_state().failed);
    assert_eq!(store.list().unwrap().len(), 1);
    assert_eq!(taken.len(), 1);
}

/// The records as the first version of the app laid them out.
fn first_layout(data: &Path) {
    fs::create_dir_all(data).unwrap();
    rusqlite::Connection::open(data.join("tracker.db"))
        .unwrap()
        .execute_batch(
            "CREATE TABLE applications (id TEXT PRIMARY KEY, job_title TEXT NOT NULL, status TEXT NOT NULL,
                 applied_date TEXT, currency TEXT NOT NULL, created_at TEXT NOT NULL, updated_at TEXT NOT NULL);
             INSERT INTO applications VALUES ('a', 'Old', 'no_answer', NULL, '', '2026-01-01T00:00:00.000Z', '2026-01-01T00:00:00.000Z');
             PRAGMA user_version = 1;",
        )
        .unwrap();
}

fn layout_of(database: &Path) -> i64 {
    rusqlite::Connection::open(database).unwrap().query_row("PRAGMA user_version", [], |r| r.get(0)).unwrap()
}

#[test]
fn the_records_are_copied_before_their_layout_is_changed() {
    let dir = tempdir().unwrap();
    let data = dir.path().join("Tracker Data");
    first_layout(&data);

    Store::open(&data, outside(local(2026, 3, 5, 9, 0))).unwrap();

    assert_eq!(layout_of(&data.join("backups").join(&backups_in(&data)[0])), 1);
    assert!(layout_of(&data.join("tracker.db")) > 1);
}

#[test]
fn without_a_backup_the_layout_is_not_changed() {
    let dir = tempdir().unwrap();
    let data = dir.path().join("Tracker Data");
    first_layout(&data);
    fs::write(data.join("backups"), "in the way").unwrap();

    let refused = Store::open(&data, outside(local(2026, 3, 5, 9, 0))).unwrap_err().to_string();

    assert!(refused.starts_with("Your records need updating, but a backup could not be written first"), "{refused}");
    assert_eq!(layout_of(&data.join("tracker.db")), 1);
}

#[test]
fn a_damaged_database_is_left_exactly_as_it_is() {
    for spoil in [spoil_completely, spoil_a_page] {
        let (dir, data) = with_one();
        let mut store = Store::open(&data, outside(local(2026, 3, 2, 9, 0))).unwrap();
        for n in 0..200 {
            store.create(titled(&format!("Buyer {n}"))).unwrap();
        }
        drop(store);
        let database = data.join("tracker.db");
        spoil(&database);
        let before = fs::read(&database).unwrap();
        let backups = backups_in(&data);

        let refused = Store::open(&data, outside(local(2026, 3, 3, 9, 0))).unwrap_err().to_string();
        assert_eq!(refused, "The database can’t be read. Nothing was changed.");

        // At the next start of the app, the screen is told where to look.
        let places = Places { settings_file: dir.path().join("settings.json"), suggested: dir.path().to_path_buf(), sync_folders: vec![] };
        fs::write(&places.settings_file, serde_json::json!({ "working_folder": dir.path() }).to_string()).unwrap();
        match places.open(outside(local(2026, 3, 3, 9, 0))).unwrap() {
            Opened::Damaged { folder, backups, last_backup } => {
                assert_eq!(folder, data);
                assert_eq!(backups, data.join("backups"));
                assert_eq!(last_backup.as_deref(), Some("2026-03-02T09:00"));
            }
            _ => panic!("a damaged database should stop the app"),
        }

        assert_eq!(fs::read(&database).unwrap(), before);
        assert_eq!(backups_in(&data), backups);
    }
}

fn spoil_completely(database: &Path) {
    fs::write(database, "this is not a database at all, not even slightly, whatever its name says").unwrap();
}

/// The file still starts like a database, but a page in the middle is scrambled.
fn spoil_a_page(database: &Path) {
    let mut bytes = fs::read(database).unwrap();
    assert!(bytes.len() > 3 * 4096);
    bytes[4096..2 * 4096].fill(0xAB);
    fs::write(database, bytes).unwrap();
}

#[test]
fn what_is_left_of_an_unfinished_backup_is_never_taken_for_one() {
    let (_dir, data) = with_one();
    fs::create_dir_all(data.join("backups")).unwrap();
    fs::write(data.join("backups").join("tracker-2026-03-05_090000.db.part"), "half").unwrap();

    let store = Store::open(&data, outside(local(2026, 3, 5, 9, 0))).unwrap();

    assert_eq!(backups_in(&data), ["tracker-2026-03-05_090000.db"]);
    assert_eq!(store.backup_state().last.as_deref(), Some("2026-03-05T09:00"));
}

#[test]
fn records_from_a_newer_version_are_not_copied() {
    let (_dir, data) = with_one();
    rusqlite::Connection::open(data.join("tracker.db")).unwrap().execute_batch("PRAGMA user_version = 99").unwrap();

    let refused = Store::open(&data, outside(local(2026, 3, 5, 9, 0))).unwrap_err().to_string();

    assert!(refused.contains("newer version"), "{refused}");
    assert!(backups_in(&data).is_empty());
}

#[test]
fn the_backup_just_taken_is_kept_even_if_the_clock_was_set_back() {
    let (_dir, data) = with_one();
    for day in 2..=15 {
        Store::open(&data, outside(local(2026, 3, day, 9, 0))).unwrap();
    }

    Store::open(&data, outside(local(2026, 1, 1, 9, 0))).unwrap();

    let names = backups_in(&data);
    assert_eq!(names.len(), 14);
    assert!(names.contains(&"tracker-2026-01-01_090000.db".to_string()));
}
