mod common;
use common::*;
use tempfile::tempdir;
use tracker_store::{Store, DATABASE_FILE};

#[test]
fn a_database_from_a_newer_app_is_left_alone() {
    let dir = tempdir().unwrap();
    open(&dir, at(2026, 3, 5, 10, 0));
    rusqlite::Connection::open(dir.path().join(DATABASE_FILE))
        .unwrap()
        .execute_batch("PRAGMA user_version = 99")
        .unwrap();

    let refused = Store::open(dir.path(), Box::new(|| at(2026, 3, 5, 10, 0))).err().unwrap();

    assert_eq!(refused.to_string(), "These records were saved by a newer version of the app. Install that version to open them.");
}
