mod common;
use common::*;
use std::fs;
use std::path::Path;
use tempfile::{tempdir, TempDir};
use tracker_store::{Connected, Fields, Store};

fn working(dir: &TempDir) -> Store {
    fs::create_dir_all(dir.path().join("Job")).unwrap();
    Store::open(&dir.path().join("Tracker Data"), outside(at(2026, 12, 16, 10, 0))).unwrap()
}

/// A job saved without a company, so it gets no folder of its own.
fn older(store: &mut Store, title: &str) -> String {
    store.create(Fields { job_title: title.into(), ..Default::default() }).unwrap().id
}

/// A folder made by hand under `Job`, with one file in it.
fn made(dir: &TempDir, relative: &str) {
    let folder = dir.path().join("Job").join(relative);
    fs::create_dir_all(&folder).unwrap();
    fs::write(folder.join("Resume.pdf"), "%PDF-1.4").unwrap();
}

fn map(dir: &TempDir, text: &str) {
    fs::write(dir.path().join("Tracker Data").join("folder-map.json"), text).unwrap();
}

fn folder_of(store: &Store, id: &str) -> Option<String> {
    store.list().unwrap().into_iter().find(|app| app.id == id).unwrap().folder
}

fn stamp(path: &Path) -> (u64, std::time::SystemTime) {
    let meta = fs::metadata(path).unwrap();
    (meta.len(), meta.modified().unwrap())
}

#[test]
fn the_map_connects_each_job_to_its_folder_once_and_says_how_many() {
    let dir = tempdir().unwrap();
    let mut store = working(&dir);
    let first = older(&mut store, "Tester");
    let second = older(&mut store, "Analyst");
    made(&dir, "Meridian Energy/[Berlin] Tester");
    made(&dir, "Orbit Instruments/Analyst");
    let text = format!(
        r#"{{"{first}": "Meridian Energy\\[Berlin] Tester", "{second}": "Orbit Instruments\\Analyst"}}"#
    );
    map(&dir, &text);
    let before = stamp(&dir.path().join("Tracker Data/folder-map.json"));

    assert_eq!(store.connect_folders().unwrap(), Some(Connected { connected: 2, listed: 2 }));
    assert_eq!(folder_of(&store, &first).as_deref(), Some("Job/Meridian Energy/[Berlin] Tester"));
    assert_eq!(folder_of(&store, &second).as_deref(), Some("Job/Orbit Instruments/Analyst"));
    // The map file is read, not changed, and not read again.
    assert_eq!(stamp(&dir.path().join("Tracker Data/folder-map.json")), before);
    assert_eq!(store.connect_folders().unwrap(), None);
    assert_eq!(fs::read_to_string(dir.path().join("Job/Orbit Instruments/Analyst/Resume.pdf")).unwrap(), "%PDF-1.4");
}

#[test]
fn a_partly_wrong_map_connects_what_it_can() {
    let dir = tempdir().unwrap();
    let mut store = working(&dir);
    let good = older(&mut store, "Tester");
    let has_one = store
        .create(Fields { job_title: "Lead".into(), company: "Lumen Aerospace".into(), ..Default::default() })
        .unwrap();
    let no_folder = older(&mut store, "Missing");
    let outside = older(&mut store, "Outside");
    let shared = older(&mut store, "Shared");
    let also = older(&mut store, "Shared too");
    made(&dir, "Meridian Energy/Tester");
    made(&dir, "Orbit Instruments/Analyst");
    fs::create_dir_all(dir.path().join("Elsewhere")).unwrap();
    let text = format!(
        r#"{{"{good}": "Meridian Energy\\Tester",
            "{shared}": "Orbit Instruments\\Analyst",
            "{also}": "Orbit Instruments\\Analyst",
            "{}": "Meridian Energy\\Tester",
            "not-a-job": "Meridian Energy\\Tester",
            "{no_folder}": "Nobody\\Nothing",
            "{outside}": "..\\Elsewhere",
            "other": 7}}"#,
        has_one.id
    );
    map(&dir, &text);

    assert_eq!(store.connect_folders().unwrap(), Some(Connected { connected: 1, listed: 8 }));
    assert_eq!(folder_of(&store, &good).as_deref(), Some("Job/Meridian Energy/Tester"));
    assert_eq!(folder_of(&store, &has_one.id), has_one.folder);
    // Two jobs claiming one folder is a guess, so neither gets it.
    for id in [&no_folder, &outside, &shared, &also] {
        assert_eq!(folder_of(&store, id), None);
    }
}

#[test]
fn an_unreadable_map_connects_nothing_and_breaks_nothing() {
    let dir = tempdir().unwrap();
    let mut store = working(&dir);
    let id = older(&mut store, "Tester");
    map(&dir, "{ not json");

    assert_eq!(store.connect_folders().unwrap(), Some(Connected { connected: 0, listed: 0 }));
    assert_eq!(folder_of(&store, &id), None);
    assert_eq!(fs::read_to_string(dir.path().join("Tracker Data/folder-map.json")).unwrap(), "{ not json");
}

#[test]
fn without_a_map_nothing_happens_and_it_is_looked_for_again() {
    let dir = tempdir().unwrap();
    let mut store = working(&dir);
    let id = older(&mut store, "Tester");
    assert_eq!(store.connect_folders().unwrap(), None);

    made(&dir, "Meridian Energy/Tester");
    map(&dir, &format!(r#"{{"{id}": "Meridian Energy\\Tester"}}"#));
    assert_eq!(store.connect_folders().unwrap(), Some(Connected { connected: 1, listed: 1 }));
}

#[test]
fn importing_again_keeps_a_connected_folder() {
    let dir = tempdir().unwrap();
    let mut store = working(&dir);
    let old = dir.path().join("Old Tracker");
    fs::create_dir_all(old.join("data")).unwrap();
    fs::write(
        old.join("data/db.json"),
        r#"{"version": 1, "applications": [{"id": "imp-1", "job_name": "Tester", "company": "", "location": "",
            "status": "no_answer", "applied_date": "2026-11-02", "url": "", "notes": "", "events": [], "files": [],
            "created_at": "2026-11-02T08:00:00.000Z", "updated_at": "2026-11-02T08:00:00.000Z"}]}"#,
    )
    .unwrap();
    store.import(&old).unwrap();
    made(&dir, "Meridian Energy/Tester");
    map(&dir, r#"{"imp-1": "Meridian Energy\\Tester"}"#);
    assert_eq!(store.connect_folders().unwrap(), Some(Connected { connected: 1, listed: 1 }));

    store.import(&old).unwrap();
    assert_eq!(folder_of(&store, "imp-1").as_deref(), Some("Job/Meridian Energy/Tester"));
}
