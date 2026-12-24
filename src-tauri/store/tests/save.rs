//! Saving a job makes its folder, or saves nothing. All names are made up.

mod common;

use common::*;
use std::fs;
use tempfile::{tempdir, TempDir};
use tracker_store::{Error, Fields, Store};

fn working(dir: &TempDir) -> Store {
    fs::create_dir_all(dir.path().join("Job")).unwrap();
    Store::open(&dir.path().join("Tracker Data"), outside(wednesday())).unwrap()
}

fn job(title: &str, company: &str, city: &str) -> Fields {
    Fields { job_title: title.into(), company: company.into(), city: city.into(), ..Default::default() }
}

#[test]
fn the_company_is_required_and_nothing_is_saved_without_it() {
    let dir = tempdir().unwrap();
    let mut store = working(&dir);

    let refused = store.create(job("Optics Engineer", "  ", "Berlin")).unwrap_err();

    assert_eq!(refused.to_string(), "Enter the company. The job folder is named after it.");
    assert!(store.list().unwrap().is_empty());
}

#[test]
fn saving_a_job_makes_its_folder() {
    let dir = tempdir().unwrap();
    let mut store = working(&dir);

    let app = store.create(job("Optics Engineer", "Lumen Werke", "Berlin")).unwrap();

    assert_eq!(app.folder.as_deref(), Some("Job/Lumen Werke/[Berlin] Optics Engineer"));
    assert!(dir.path().join("Job/Lumen Werke/[Berlin] Optics Engineer").is_dir());
}

#[test]
fn without_a_working_folder_nothing_is_saved() {
    let dir = tempdir().unwrap();
    let mut store = Store::open(&dir.path().join("Records"), outside(wednesday())).unwrap();

    let refused = store.create(job("Optics Engineer", "Lumen Werke", "Berlin")).unwrap_err();

    assert!(matches!(refused, Error::NoWorkingFolder));
    assert_eq!(refused.to_string(), "Choose your working folder first");
    assert!(store.list().unwrap().is_empty());
}

#[test]
fn a_folder_windows_refuses_saves_nothing_and_says_why() {
    let dir = tempdir().unwrap();
    let mut store = working(&dir);
    // A file where the company folder should go: Windows cannot make the folder.
    fs::write(dir.path().join("Job/Lumen Werke"), "in the way").unwrap();

    let refused = store.create(job("Optics Engineer", "Lumen Werke", "Berlin")).unwrap_err();

    assert!(refused.to_string().starts_with("The job folder could not be made, so nothing was saved. Windows said: "), "{refused}");
    assert!(matches!(&refused, Error::FolderNotMade(reason) if !reason.is_empty() && !reason.contains("os error")), "{refused:?}");
    assert!(store.list().unwrap().is_empty());
}

#[test]
fn soft_hyphens_are_removed_from_the_title_and_company() {
    let dir = tempdir().unwrap();
    let mut store = working(&dir);

    let app = store.create(job("Optik\u{ad}ingenieur", "Lumen\u{ad}werke", "")).unwrap();

    assert_eq!((app.job_title.as_str(), app.company.as_str()), ("Optikingenieur", "Lumenwerke"));
    assert_eq!(app.folder.as_deref(), Some("Job/Lumenwerke/Optikingenieur"));
}

#[test]
fn a_saved_job_without_a_folder_gets_one_when_saved_again() {
    let dir = tempdir().unwrap();
    let mut store = working(&dir);
    let app = store.create(job("Optics Engineer", "Lumen Werke", "Berlin")).unwrap();
    without_folder(&dir, &app.id);

    let saved = store.update(&app.id, job("Optics Engineer", "Lumen Werke", "Jena")).unwrap();

    assert_eq!(saved.folder.as_deref(), Some("Job/Lumen Werke/[Jena] Optics Engineer"));
    assert!(dir.path().join("Job/Lumen Werke/[Jena] Optics Engineer").is_dir());
}

#[test]
fn a_saved_job_whose_folder_cannot_be_made_keeps_its_old_record() {
    let dir = tempdir().unwrap();
    let mut store = working(&dir);
    let app = store.create(job("Optics Engineer", "Lumen Werke", "Berlin")).unwrap();
    without_folder(&dir, &app.id);
    fs::write(dir.path().join("Job/Kestrel Optik"), "in the way").unwrap();

    let refused = store.update(&app.id, job("Lens Designer", "Kestrel Optik", "Jena")).unwrap_err();

    assert!(refused.to_string().starts_with("The job folder could not be made"), "{refused}");
    let kept = store.list().unwrap().remove(0);
    assert_eq!((kept.job_title.as_str(), kept.folder), ("Optics Engineer", None));
}

#[test]
fn a_job_with_a_folder_keeps_it_when_saved() {
    let dir = tempdir().unwrap();
    let mut store = working(&dir);
    let app = store.create(job("Optics Engineer", "Lumen Werke", "Berlin")).unwrap();

    let saved = store.update(&app.id, job("Optics Engineer", "Lumen Werke", "Jena")).unwrap();

    assert_eq!(saved.folder, app.folder);
    assert!(!dir.path().join("Job/Lumen Werke/[Jena] Optics Engineer").exists());
}

#[test]
fn a_same_named_folder_that_is_no_jobs_stops_the_save() {
    let dir = tempdir().unwrap();
    let mut store = working(&dir);
    fs::create_dir_all(dir.path().join("Job/Lumen Werke/[Berlin] Optics Engineer")).unwrap();

    let refused = store.create(job("Optics Engineer", "Lumen Werke", "Berlin")).unwrap_err();

    let Error::SameNamed(same) = refused else { panic!("expected the same-named folder, got {refused:?}") };
    assert_eq!(same.folder, "Job/Lumen Werke/[Berlin] Optics Engineer");
    assert!(store.list().unwrap().is_empty());
}

/// A folder made by hand that no job has, with two files in it.
fn left_from_before(dir: &TempDir) {
    let folder = dir.path().join("Job/Lumen Werke/[Berlin] Optics Engineer");
    fs::create_dir_all(folder.join("Interview notes")).unwrap();
    fs::write(folder.join("Resume.pdf"), "%PDF-1.4").unwrap();
}

#[test]
fn the_warning_says_what_is_in_the_folder_and_what_a_new_one_would_be_called() {
    let dir = tempdir().unwrap();
    let mut store = working(&dir);
    left_from_before(&dir);

    let Error::SameNamed(same) = store.create(job("Optics Engineer", "Lumen Werke", "Berlin")).unwrap_err() else { panic!() };

    assert_eq!((same.company.as_str(), same.name.as_str(), same.files), ("Lumen Werke", "[Berlin] Optics Engineer", 2));
    assert_eq!(same.changed.len(), 10, "a date: {}", same.changed);
    assert_eq!(same.dated, "[Berlin] Optics Engineer (16-12-2026)");
}

#[test]
fn use_that_folder_saves_the_job_with_it_and_leaves_its_files() {
    let dir = tempdir().unwrap();
    let mut store = working(&dir);
    left_from_before(&dir);

    let app = store.create(Fields { same_named: "use".into(), ..job("Optics Engineer", "Lumen Werke", "Berlin") }).unwrap();

    assert_eq!(app.folder.as_deref(), Some("Job/Lumen Werke/[Berlin] Optics Engineer"));
    assert_eq!(fs::read_to_string(dir.path().join("Job/Lumen Werke/[Berlin] Optics Engineer/Resume.pdf")).unwrap(), "%PDF-1.4");
}

#[test]
fn a_new_dated_folder_is_made_beside_it_and_numbered_when_that_is_taken_too() {
    let dir = tempdir().unwrap();
    let mut store = working(&dir);
    left_from_before(&dir);
    fs::create_dir_all(dir.path().join("Job/Lumen Werke/[Berlin] Optics Engineer (16-12-2026)")).unwrap();
    let dated = || Fields { same_named: "dated".into(), ..job("Optics Engineer", "Lumen Werke", "Berlin") };

    let app = store.create(dated()).unwrap();

    assert_eq!(app.folder.as_deref(), Some("Job/Lumen Werke/[Berlin] Optics Engineer (16-12-2026) 2"));
    assert!(dir.path().join("Job/Lumen Werke/[Berlin] Optics Engineer (16-12-2026) 2").is_dir());
    assert_eq!(fs::read_dir(dir.path().join("Job/Lumen Werke/[Berlin] Optics Engineer")).unwrap().count(), 2);
}

#[test]
fn a_folder_another_job_has_gets_a_dated_folder_without_asking() {
    let dir = tempdir().unwrap();
    let mut store = working(&dir);
    store.create(job("Optics Engineer", "Lumen Werke", "Berlin")).unwrap();

    let second = store.create(job("Optics Engineer", "Lumen Werke", "Berlin")).unwrap();

    assert_eq!(second.folder.as_deref(), Some("Job/Lumen Werke/[Berlin] Optics Engineer (16-12-2026)"));
}

#[test]
fn templates_and_the_records_cannot_be_a_jobs_folder() {
    let dir = tempdir().unwrap();
    let mut store = working(&dir);
    let app = store.create(job("Optics Engineer", "Lumen Werke", "Berlin")).unwrap();
    fs::create_dir_all(dir.path().join("Templates/Resume")).unwrap();

    let templates = store.use_folder(&app.id, &dir.path().join("Templates/Resume")).unwrap_err();
    let records = store.use_folder(&app.id, &dir.path().join("Tracker Data")).unwrap_err();

    assert_eq!(templates.to_string(), "The templates cannot be a job folder");
    assert_eq!(records.to_string(), "The app's own records cannot be a job folder");
}
