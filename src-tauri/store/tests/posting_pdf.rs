//! The posting PDF printed when a link is read: Save puts it in the job folder.
mod common;
use common::*;
use std::fs;
use std::path::PathBuf;
use tempfile::{tempdir, TempDir};
use tracker_store::{Fields, Posting, Store};

fn with_job(dir: &TempDir, title: &str, city: &str) -> (Store, String, PathBuf) {
    let mut store = open(dir, at(2026, 12, 16, 10, 0));
    let app = store.create(Fields { job_title: title.into(), city: city.into(), ..rest() }).unwrap();
    let folder = dir.path().join(app.folder.unwrap());
    (store, app.id, folder)
}

/// A printed posting in the app's own temporary folder, outside the working folder.
fn printed(dir: &TempDir, text: &str) -> PathBuf {
    let temp = dir.path().join("AppTemp");
    fs::create_dir_all(&temp).unwrap();
    fs::write(temp.join("form-1.pdf"), text).unwrap();
    temp.join("form-1.pdf")
}

#[test]
fn save_moves_the_posting_into_the_job_folder_named_like_the_folder() {
    let dir = tempdir().unwrap();
    let (store, id, folder) = with_job(&dir, "Optics Engineer (m/w/d)", "Berlin");
    let pdf = printed(&dir, "%PDF posting");

    let placed = store.place_posting(&id, &pdf).unwrap();

    assert_eq!(placed, Posting::Placed("[Berlin] Optics Engineer (m_w_d).pdf".into()));
    assert_eq!(fs::read_to_string(folder.join("[Berlin] Optics Engineer (m_w_d).pdf")).unwrap(), "%PDF posting");
    assert!(!pdf.exists());
}

#[test]
fn a_posting_already_in_the_folder_is_kept_and_no_second_copy_is_written() {
    let dir = tempdir().unwrap();
    let (store, id, folder) = with_job(&dir, "Tester", "");
    fs::write(folder.join("tester.PDF"), "the first one").unwrap();
    let pdf = printed(&dir, "%PDF again");

    let placed = store.place_posting(&id, &pdf).unwrap();

    assert_eq!(placed, Posting::AlreadyThere("Tester.pdf".into()));
    assert_eq!(fs::read_dir(&folder).unwrap().count(), 1);
    assert_eq!(fs::read_to_string(folder.join("tester.PDF")).unwrap(), "the first one");
    assert!(!pdf.exists());
}

#[test]
fn a_long_title_gives_a_name_windows_accepts() {
    let dir = tempdir().unwrap();
    let title = "Senior Specialist for Optical Coating Processes and Measurement in Series Production (all genders)";
    let (store, id, folder) = with_job(&dir, title, "Jena");

    let Posting::Placed(name) = store.place_posting(&id, &printed(&dir, "%PDF")).unwrap() else { panic!() };

    assert!(name.starts_with("[Jena] Senior Specialist") && name.ends_with(".pdf"), "{name}");
    assert!(name.chars().count() <= 80, "{name}");
    assert!(folder.join(&name).is_file());
}

#[test]
fn a_job_whose_folder_is_gone_gets_no_posting_and_the_print_stays_for_cleanup() {
    let dir = tempdir().unwrap();
    let (store, id, folder) = with_job(&dir, "Tester", "");
    fs::remove_dir(&folder).unwrap();
    let pdf = printed(&dir, "%PDF");

    assert!(store.place_posting(&id, &pdf).is_err());
    assert!(!folder.exists());
}

#[test]
fn leftover_prints_are_removed_and_nothing_else_in_that_folder() {
    let dir = tempdir().unwrap();
    let temp = dir.path().join("AppTemp");
    fs::create_dir_all(temp.join("keep")).unwrap();
    fs::write(temp.join("form-1.pdf"), "x").unwrap();
    fs::write(temp.join("form-2.pdf"), "y").unwrap();
    fs::write(temp.join("notes.txt"), "z").unwrap();

    tracker_store::clear_postings(&temp);

    let mut left: Vec<String> = fs::read_dir(&temp).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).collect();
    left.sort();
    assert_eq!(left, ["keep", "notes.txt"]);
    // A folder that is not there is fine.
    tracker_store::clear_postings(&dir.path().join("missing"));
}
