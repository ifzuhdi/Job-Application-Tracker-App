//! The Templates folder: four categories of the user's own files, to copy into a job.
mod common;
use common::*;
use std::fs;
use std::path::PathBuf;
use tempfile::{tempdir, TempDir};
use tracker_store::{Places, Store};

fn store(dir: &TempDir, bin: &Bin) -> Store {
    fs::create_dir_all(dir.path().join("Job")).unwrap();
    Store::open(&dir.path().join("Tracker Data"), outside_with(at(2026, 12, 16, 10, 0), bin)).unwrap()
}

/// A file outside the working folder, as on the desktop.
fn source(dir: &TempDir, name: &str) -> PathBuf {
    let from = dir.path().join("Desktop");
    fs::create_dir_all(&from).unwrap();
    fs::write(from.join(name), name).unwrap();
    from.join(name)
}

fn listed(store: &Store) -> Vec<(String, Vec<String>)> {
    let templates = store.templates().unwrap();
    templates.groups.into_iter().map(|g| (g.label, g.files.into_iter().map(|f| f.name).collect())).collect()
}

#[test]
fn the_templates_folder_starts_with_four_empty_categories() {
    let dir = tempdir().unwrap();
    let store = store(&dir, &Bin::default());

    let templates = store.templates().unwrap();

    assert_eq!(templates.path, dir.path().join("Templates"));
    assert_eq!(
        listed(&store),
        [("Resume".into(), vec![]), ("Cover letter".into(), vec![]), ("Certificates".into(), vec![]), ("Other".into(), vec![])]
    );
    for category in ["Resume", "Cover letter", "Certificates", "Other"] {
        assert_eq!(fs::read_dir(dir.path().join("Templates").join(category)).unwrap().count(), 0);
    }
}

#[test]
fn choosing_a_working_folder_makes_the_templates_folder() {
    let dir = tempdir().unwrap();
    let places = Places { settings_file: dir.path().join("settings.json"), suggested: dir.path().join("Suggested"), sync_folders: vec![] };

    places.choose(&dir.path().join("Applications"), outside(at(2026, 12, 16, 10, 0))).unwrap();

    assert!(dir.path().join("Applications/Templates/Cover letter").is_dir());
}

#[test]
fn added_templates_are_copied_in_numbered_on_a_clash_and_listed_by_name() {
    let dir = tempdir().unwrap();
    let store = store(&dir, &Bin::default());
    let resume = source(&dir, "Resume EN.pdf");

    store.add_templates("resume", &[resume.clone(), source(&dir, "CV DE.docx")]).unwrap();
    let again = store.add_templates("resume", &[resume.clone()]).unwrap();
    store.add_templates("certificates", &[resume.clone()]).unwrap();

    assert_eq!(again.copied[0].name, "Resume EN (2).pdf");
    assert!(resume.is_file());
    let groups = listed(&store);
    assert_eq!(groups[0].1, ["CV DE.docx", "Resume EN (2).pdf", "Resume EN.pdf"]);
    // A name is only taken within its own category.
    assert_eq!(groups[2].1, ["Resume EN.pdf"]);
    assert_eq!(store.templates().unwrap().groups[0].files[2].size, 13);
}

#[test]
fn remove_sends_the_template_to_the_recycle_bin() {
    let dir = tempdir().unwrap();
    let bin = Bin::default();
    let store = store(&dir, &bin);
    store.add_templates("other", &[source(&dir, "Portfolio.pdf")]).unwrap();

    store.remove_template("other", "Portfolio.pdf").unwrap();

    assert_eq!(*bin.taken.lock().unwrap(), ["Portfolio.pdf"]);
    assert!(listed(&store)[3].1.is_empty());
}

#[test]
fn only_a_template_in_a_known_category_can_be_removed() {
    let dir = tempdir().unwrap();
    let bin = Bin::default();
    let store = store(&dir, &bin);
    store.add_templates("resume", &[source(&dir, "Resume.pdf")]).unwrap();

    for (category, name) in [("resume", "../Other/x.pdf"), ("resume", ".."), ("nowhere", "Resume.pdf"), ("resume", "missing.pdf")] {
        assert!(store.remove_template(category, name).is_err(), "{category} {name}");
    }
    assert!(store.add_templates("nowhere", &[source(&dir, "x.pdf")]).is_err());
    assert!(bin.taken.lock().unwrap().is_empty());
}

#[test]
fn a_refused_recycle_keeps_the_template_and_says_so() {
    let dir = tempdir().unwrap();
    let store = store(&dir, &Bin { refuses: true, ..Bin::default() });
    store.add_templates("resume", &[source(&dir, "Resume.pdf")]).unwrap();

    let refused = store.remove_template("resume", "Resume.pdf").unwrap_err();

    assert!(refused.to_string().contains("Recycle Bin"), "{refused}");
    assert_eq!(listed(&store)[0].1, ["Resume.pdf"]);
}
