//! Adding files to a job's folder: copied, never moved, never replacing anything.
mod common;
use common::*;
use std::fs;
use std::path::PathBuf;
use tempfile::{tempdir, TempDir};
use tracker_store::{Copied, Store};

/// A store in a working folder with one job, and that job's folder.
fn with_job(dir: &TempDir) -> (Store, String, PathBuf) {
    let mut store = open(dir, at(2026, 12, 16, 10, 0));
    let app = store.create(titled("Lens Designer")).unwrap();
    let folder = dir.path().join(app.folder.unwrap());
    (store, app.id, folder)
}

/// A file to add, outside the working folder.
fn source(dir: &TempDir, name: &str, text: &str) -> PathBuf {
    let from = dir.path().join("Desktop");
    fs::create_dir_all(&from).unwrap();
    fs::write(from.join(name), text).unwrap();
    from.join(name)
}

fn names(copied: &[Copied]) -> Vec<(&str, bool)> {
    copied.iter().map(|c| (c.name.as_str(), c.numbered)).collect()
}

#[test]
fn any_file_is_copied_in_and_the_original_stays() {
    let dir = tempdir().unwrap();
    let (store, id, folder) = with_job(&dir);
    let resume = source(&dir, "Resume.pdf", "%PDF resume");
    let sheet = source(&dir, "Salary.xlsx", "cells");

    let added = store.add_files(&id, &[resume.clone(), sheet.clone()]).unwrap();

    assert_eq!(names(&added.copied), [("Resume.pdf", false), ("Salary.xlsx", false)]);
    assert_eq!(fs::read_to_string(folder.join("Resume.pdf")).unwrap(), "%PDF resume");
    assert_eq!(fs::read_to_string(folder.join("Salary.xlsx")).unwrap(), "cells");
    assert!(resume.is_file() && sheet.is_file());
}

#[test]
fn a_taken_name_gets_the_next_number_and_nothing_is_replaced() {
    let dir = tempdir().unwrap();
    let (store, id, folder) = with_job(&dir);
    fs::write(folder.join("Resume.pdf"), "first").unwrap();
    // Windows names ignore case, so this one is taken too.
    fs::write(folder.join("resume (2).PDF"), "second").unwrap();
    fs::write(folder.join("Notes"), "no ending").unwrap();

    let cases = [
        (source(&dir, "Resume.pdf", "third"), "Resume (3).pdf"),
        (source(&dir, "Notes", "again"), "Notes (2)"),
        (source(&dir, "Letter.docx", "new"), "Letter.docx"),
    ];
    let sources: Vec<PathBuf> = cases.iter().map(|(path, _)| path.clone()).collect();

    let added = store.add_files(&id, &sources).unwrap();

    let expected: Vec<(&str, bool)> = cases.iter().map(|(_, name)| (*name, *name != "Letter.docx")).collect();
    assert_eq!(names(&added.copied), expected);
    assert_eq!(fs::read_to_string(folder.join("Resume.pdf")).unwrap(), "first");
    assert_eq!(fs::read_to_string(folder.join("resume (2).PDF")).unwrap(), "second");
    assert_eq!(fs::read_to_string(folder.join("Resume (3).pdf")).unwrap(), "third");
    assert_eq!(fs::read_to_string(folder.join("Notes (2)")).unwrap(), "again");
}

#[test]
fn the_same_file_added_twice_is_numbered_the_second_time() {
    let dir = tempdir().unwrap();
    let (store, id, folder) = with_job(&dir);
    let resume = source(&dir, "Resume.pdf", "one");

    store.add_files(&id, std::slice::from_ref(&resume)).unwrap();
    let again = store.add_files(&id, &[resume]).unwrap();

    assert_eq!(names(&again.copied), [("Resume (2).pdf", true)]);
    assert!(folder.join("Resume.pdf").is_file());
}

#[test]
fn folders_and_missing_files_are_left_out_and_named() {
    let dir = tempdir().unwrap();
    let (store, id, folder) = with_job(&dir);
    let drafts = dir.path().join("Desktop").join("Drafts");
    fs::create_dir_all(&drafts).unwrap();
    let letter = source(&dir, "Letter.pdf", "x");

    let added = store.add_files(&id, &[drafts, dir.path().join("gone.pdf"), letter]).unwrap();

    assert_eq!(names(&added.copied), [("Letter.pdf", false)]);
    assert_eq!(added.skipped, ["Drafts", "gone.pdf"]);
    assert!(!folder.join("Drafts").exists());
}

#[test]
fn a_job_whose_folder_is_gone_takes_nothing_and_makes_no_folder() {
    let dir = tempdir().unwrap();
    let (store, id, folder) = with_job(&dir);
    fs::remove_dir(&folder).unwrap();

    assert!(store.add_files(&id, &[source(&dir, "Resume.pdf", "x")]).is_err());
    assert!(!folder.exists());
}
