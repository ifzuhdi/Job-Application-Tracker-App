mod common;
use common::*;
use std::fs;
use std::path::Path;
use tempfile::{tempdir, TempDir};
use tracker_store::{Fields, Store};

fn working_at(folder: &Path) -> Store {
    fs::create_dir_all(folder.join("Job")).unwrap();
    Store::open(&folder.join("Tracker Data"), outside(at(2026, 12, 16, 10, 0))).unwrap()
}

fn working(dir: &TempDir) -> Store {
    working_at(dir.path())
}

fn job(title: &str, company: &str, city: &str) -> Fields {
    Fields { job_title: title.into(), company: company.into(), city: city.into(), ..Default::default() }
}

#[test]
fn a_second_application_to_the_same_job_gets_a_folder_marked_with_the_date() {
    let dir = tempdir().unwrap();
    let mut store = working(&dir);
    let first = store.create(job("Tester", "Meridian Energy", "Berlin")).unwrap();
    let second = store.create(job("Tester", "Meridian Energy", "Berlin")).unwrap();
    let third = store.create(job("Tester", "Meridian Energy", "Berlin")).unwrap();

    assert_eq!(first.folder.as_deref(), Some("Job/Meridian Energy/[Berlin] Tester"));
    assert_eq!(second.folder.as_deref(), Some("Job/Meridian Energy/[Berlin] Tester (16-12-2026)"));
    assert_eq!(third.folder.as_deref(), Some("Job/Meridian Energy/[Berlin] Tester (16-12-2026) 2"));
    assert!(dir.path().join("Job/Meridian Energy/[Berlin] Tester (16-12-2026) 2").is_dir());
}

#[test]
fn a_same_named_folder_of_no_application_is_offered_then_used() {
    let dir = tempdir().unwrap();
    let mut store = working(&dir);
    let app = store.create(job("Tester", "Meridian Energy", "")).unwrap();
    without_folder(&dir, &app.id);
    fs::create_dir_all(dir.path().join("Job/Meridian Energy/Tester")).unwrap();
    fs::write(dir.path().join("Job/Meridian Energy/Tester/Notes.txt"), "mine").unwrap();

    assert_eq!(store.same_named_folder(&app.id).unwrap().map(|same| same.folder).as_deref(), Some("Job/Meridian Energy/Tester"));

    let app = store.use_folder(&app.id, &dir.path().join("Job/Meridian Energy/Tester")).unwrap();
    assert_eq!(app.folder.as_deref(), Some("Job/Meridian Energy/Tester"));
    assert_eq!(fs::read_to_string(dir.path().join("Job/Meridian Energy/Tester/Notes.txt")).unwrap(), "mine");
    assert!(store.same_named_folder(&app.id).unwrap().is_none());
}

#[test]
fn a_same_named_folder_can_be_left_for_a_new_one() {
    let dir = tempdir().unwrap();
    let mut store = working(&dir);
    let app = store.create(job("Tester", "Meridian Energy", "")).unwrap();
    without_folder(&dir, &app.id);
    fs::create_dir_all(dir.path().join("Job/Meridian Energy/Tester")).unwrap();

    let app = store.make_new_folder(&app.id).unwrap();
    assert_eq!(app.folder.as_deref(), Some("Job/Meridian Energy/Tester (16-12-2026)"));
    assert_eq!(fs::read_dir(dir.path().join("Job/Meridian Energy/Tester")).unwrap().count(), 0);
}

#[test]
fn make_folder_gives_an_older_job_its_folder() {
    let dir = tempdir().unwrap();
    let mut store = working(&dir);
    let app = store.create(job("Tester", "Meridian Energy", "")).unwrap();
    without_folder(&dir, &app.id);

    let made = store.make_new_folder(&app.id).unwrap();
    assert_eq!(made.folder.as_deref(), Some("Job/Meridian Energy/Tester"));
    // Making it again is refused rather than making a second.
    assert_eq!(store.make_new_folder(&app.id).unwrap_err().to_string(), "This job already has a folder");
}

#[test]
fn choose_folder_connects_only_a_folder_inside_the_working_folder_that_is_nobody_elses() {
    let dir = tempdir().unwrap();
    let elsewhere = tempdir().unwrap();
    let mut store = working(&dir);
    let other = store.create(job("Lead", "Lumen Aerospace", "")).unwrap();
    let app = store.create(job("Tester", "Meridian Energy", "")).unwrap();
    without_folder(&dir, &app.id);
    fs::create_dir_all(dir.path().join("Old applications/Meridian")).unwrap();

    let refused = |store: &mut Store, path: &Path| store.use_folder(&app.id, path).unwrap_err().to_string();
    assert_eq!(refused(&mut store, elsewhere.path()), "Choose a folder inside your working folder");
    assert_eq!(refused(&mut store, dir.path()), "Choose a folder inside your working folder");
    assert_eq!(refused(&mut store, &dir.path().join("Tracker Data")), "The app's own records cannot be a job folder");
    assert_eq!(refused(&mut store, &dir.path().join("Job/Nothing here")), "That folder is not there");
    assert_eq!(
        refused(&mut store, &dir.path().join(other.folder.as_ref().unwrap())),
        "That folder belongs to Lead at Lumen Aerospace"
    );

    let app = store.use_folder(&app.id, &dir.path().join("Old applications/Meridian")).unwrap();
    assert_eq!(app.folder.as_deref(), Some("Old applications/Meridian"));
}

#[test]
fn choose_folder_repairs_a_missing_one() {
    let dir = tempdir().unwrap();
    let mut store = working(&dir);
    let app = store.create(job("Tester", "Meridian Energy", "")).unwrap();
    fs::rename(dir.path().join("Job/Meridian Energy/Tester"), dir.path().join("Job/Meridian Energy/Tester renamed")).unwrap();
    assert!(!store.job_folder(&app.id).unwrap().there);

    store.use_folder(&app.id, &dir.path().join("Job/Meridian Energy/Tester renamed")).unwrap();
    assert!(store.job_folder(&app.id).unwrap().there);
}

#[test]
fn folders_stay_linked_when_the_working_folder_is_moved() {
    let dir = tempdir().unwrap();
    let first = dir.path().join("First");
    let mut store = working_at(&first);
    let app = store.create(job("Tester", "Meridian Energy", "")).unwrap();
    fs::write(first.join(app.folder.as_ref().unwrap()).join("Resume.pdf"), "%PDF-1.4").unwrap();
    drop(store);

    let moved = dir.path().join("Moved");
    fs::rename(&first, &moved).unwrap();
    let store = working_at(&moved);
    let listed = store.job_folder(&app.id).unwrap();
    assert!(listed.there);
    assert_eq!(listed.path, moved.join("Job/Meridian Energy/Tester"));
    assert_eq!(listed.pdfs.len() + listed.others.len(), 1);
}
