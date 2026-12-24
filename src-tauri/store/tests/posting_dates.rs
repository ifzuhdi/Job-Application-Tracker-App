//! The posting's own dates: when it went up and when to apply by. All data here is made up.
mod common;
use common::*;
use serde_json::json;
use std::fs;
use tempfile::tempdir;
use tracker_store::{Application, Fields, Store};

fn found(store: &Store, id: &str) -> Application {
    store.list().unwrap().into_iter().find(|app| app.id == id).unwrap()
}

fn posting(posted: &str, deadline: &str) -> Fields {
    Fields { job_title: "Telemetry Engineer".into(), posted_date: posted.into(), deadline: deadline.into(), ..Default::default() }
}

#[test]
fn the_posted_date_and_deadline_are_kept_as_dates() {
    let dir = tempdir().unwrap();
    let mut store = open(&dir, at(2026, 12, 16, 10, 0));
    let app = store.create(posting("15.12.2026", "2027-01-15")).unwrap();
    assert_eq!((app.posted_date.as_deref(), app.deadline.as_deref()), (Some("2026-12-15"), Some("2027-01-15")));

    let again = found(&store, &app.id);
    assert_eq!((again.posted_date.as_deref(), again.deadline.as_deref()), (Some("2026-12-15"), Some("2027-01-15")));
}

#[test]
fn empty_dates_stay_empty_and_wrong_ones_are_refused() {
    let dir = tempdir().unwrap();
    let mut store = open(&dir, at(2026, 12, 16, 10, 0));
    let app = store.create(posting("", " ")).unwrap();
    assert_eq!((app.posted_date, app.deadline), (None, None));

    let refused = store.create(posting("", "next Friday")).unwrap_err().to_string();
    assert_eq!(refused, "Enter the apply-by date as DD.MM.YYYY");
    let refused = store.create(posting("32.12.2026", "")).unwrap_err().to_string();
    assert_eq!(refused, "Enter the posted date as DD.MM.YYYY");
    assert_eq!(store.list().unwrap().len(), 1);
}

#[test]
fn editing_other_fields_keeps_the_dates() {
    let dir = tempdir().unwrap();
    let mut store = open(&dir, at(2026, 12, 16, 10, 0));
    let app = store.create(posting("15.12.2026", "15.01.2027")).unwrap();
    let mut fields = posting("15.12.2026", "15.01.2027");
    fields.company = "Northwind Robotics".into();
    let edited = store.update(&app.id, fields).unwrap();
    assert_eq!(edited.deadline.as_deref(), Some("2027-01-15"));
}

#[test]
fn importing_again_leaves_the_dates_alone() {
    let dir = tempdir().unwrap();
    let old = dir.path().join("Old Tracker").join("data");
    fs::create_dir_all(&old).unwrap();
    let record = json!({
        "id": "app-1", "job_name": "Buyer", "company": "Northwind Robotics", "location": "Berlin",
        "status": "no_answer", "status_date": null, "salary": null, "currency": "EUR",
        "issued_date": null, "applied_date": "2026-01-10", "url": "", "notes": "", "events": [], "files": [],
        "created_at": "2026-01-10T09:00:00.000Z", "updated_at": "2026-01-11T09:00:00.000Z",
    });
    fs::write(old.join("db.json"), json!({ "version": 1, "applications": [record] }).to_string()).unwrap();
    let mut store = Store::open(&dir.path().join("Tracker Data"), outside(at(2026, 3, 5, 10, 0))).unwrap();
    store.import(&old).unwrap();
    let mut fields = posting("01.01.2026", "31.01.2026");
    fields.job_title = "Buyer".into();
    store.update("app-1", fields).unwrap();

    store.import(&old).unwrap();

    let app = found(&store, "app-1");
    assert_eq!((app.posted_date.as_deref(), app.deadline.as_deref()), (Some("2026-01-01"), Some("2026-01-31")));
}
