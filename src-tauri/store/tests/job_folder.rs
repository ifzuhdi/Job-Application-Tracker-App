mod common;
use common::*;
use std::fs;
use std::path::{Path, PathBuf};
use tempfile::{tempdir, TempDir};
use tracker_store::{Error, Fields, FolderFile, Store};

/// A working folder as the app lays it out: records in `Tracker Data`, folders in `Job`.
fn working(dir: &TempDir) -> Store {
    fs::create_dir_all(dir.path().join("Job")).unwrap();
    Store::open(&dir.path().join("Tracker Data"), outside(at(2026, 12, 16, 10, 0))).unwrap()
}

fn job(title: &str, company: &str, city: &str) -> Fields {
    Fields { job_title: title.into(), company: company.into(), city: city.into(), ..Default::default() }
}

fn folder_of(store: &Store, id: &str) -> Option<String> {
    store.list().unwrap().into_iter().find(|app| app.id == id).unwrap().folder
}

/// Every file and folder under `root`, as relative paths with forward slashes.
fn tree(root: &Path) -> Vec<String> {
    fn walk(root: &Path, at: &Path, out: &mut Vec<String>) {
        for entry in fs::read_dir(at).unwrap() {
            let path = entry.unwrap().path();
            out.push(path.strip_prefix(root).unwrap().to_string_lossy().replace('\\', "/"));
            if path.is_dir() {
                walk(root, &path, out);
            }
        }
    }
    let mut out = Vec::new();
    walk(root, root, &mut out);
    out.sort();
    out
}

#[test]
fn saving_a_job_makes_its_folder_by_company_city_and_title() {
    let dir = tempdir().unwrap();
    let mut store = working(&dir);
    let with_city = store.create(job("Firmware Developer", "Northwind Robotics", "Berlin")).unwrap();
    let without = store.create(job("Data Analyst", "Northwind Robotics", "")).unwrap();

    assert_eq!(with_city.folder.as_deref(), Some("Job/Northwind Robotics/[Berlin] Firmware Developer"));
    assert_eq!(without.folder.as_deref(), Some("Job/Northwind Robotics/Data Analyst"));
    assert!(dir.path().join("Job/Northwind Robotics/[Berlin] Firmware Developer").is_dir());
    assert!(dir.path().join("Job/Northwind Robotics/Data Analyst").is_dir());
}

#[test]
fn an_existing_company_folder_is_reused_whatever_its_case() {
    let dir = tempdir().unwrap();
    fs::create_dir_all(dir.path().join("Job/northwind robotics")).unwrap();
    let mut store = working(&dir);
    let app = store.create(job("Tester", "Northwind Robotics", "")).unwrap();

    assert_eq!(app.folder.as_deref(), Some("Job/northwind robotics/Tester"));
    assert_eq!(fs::read_dir(dir.path().join("Job")).unwrap().count(), 1);
}

#[test]
fn names_windows_forbids_are_made_safe_and_long_names_are_cut() {
    let dir = tempdir().unwrap();
    let mut store = working(&dir);
    let odd = store.create(job("C/C++ Developer: *Embedded*?", "Orbit <Instruments> AG.", "Köln")).unwrap();
    assert_eq!(odd.folder.as_deref(), Some("Job/Orbit _Instruments_ AG/[Köln] C_C++ Developer_ _Embedded__"));

    let reserved = store.create(job("Tester", "CON", "")).unwrap();
    assert_eq!(reserved.folder.as_deref(), Some("Job/CON_/Tester"));

    let long = store.create(job(&"Senior Engineer ".repeat(20), &"Lumen Aerospace ".repeat(10), "Hamburg")).unwrap();
    let folder = long.folder.unwrap();
    let parts: Vec<&str> = folder.split('/').collect();
    assert!(parts[1].chars().count() <= 50 && parts[2].chars().count() <= 80, "{folder}");
    assert!(!parts[1].ends_with(' ') && !parts[2].ends_with(' '));
    // Room is left for a file name inside before Word's limit.
    assert!(dir.path().join(&folder).to_string_lossy().chars().count() <= 160, "{folder}");
    assert!(dir.path().join(&folder).is_dir());
}

#[test]
fn renaming_a_job_leaves_its_folder_where_it_is() {
    let dir = tempdir().unwrap();
    let mut store = working(&dir);
    let app = store.create(job("Tester", "Meridian Energy", "Berlin")).unwrap();
    assert_eq!(app.folder.as_deref(), Some("Job/Meridian Energy/[Berlin] Tester"));

    // Renaming later leaves the folder where it is.
    let app = store.update(&app.id, job("Senior Tester", "Meridian Energy", "Berlin")).unwrap();
    assert_eq!(app.folder.as_deref(), Some("Job/Meridian Energy/[Berlin] Tester"));
    assert_eq!(tree(&dir.path().join("Job")), ["Meridian Energy", "Meridian Energy/[Berlin] Tester"]);
}

#[test]
fn a_folder_that_cannot_be_made_leaves_what_is_in_the_way_alone() {
    let dir = tempdir().unwrap();
    let mut store = working(&dir);
    // A file stands where the company folder would go.
    fs::write(dir.path().join("Job/Meridian Energy"), "in the way").unwrap();
    store.create(job("Tester", "Meridian Energy", "")).unwrap_err();

    assert!(store.list().unwrap().is_empty());
    assert_eq!(fs::read_to_string(dir.path().join("Job/Meridian Energy")).unwrap(), "in the way");
}

#[test]
fn a_folder_that_is_already_there_is_not_taken_over() {
    let dir = tempdir().unwrap();
    let made = dir.path().join("Job/Meridian Energy/Tester");
    fs::create_dir_all(&made).unwrap();
    fs::write(made.join("Notes.txt"), "mine").unwrap();
    let mut store = working(&dir);
    let refused = store.create(job("Tester", "Meridian Energy", "")).unwrap_err();

    assert!(matches!(refused, Error::SameNamed(_)));
    assert_eq!(tree(&dir.path().join("Job")), ["Meridian Energy", "Meridian Energy/Tester", "Meridian Energy/Tester/Notes.txt"]);
}

#[test]
fn deleting_an_application_leaves_its_folder_and_files() {
    let dir = tempdir().unwrap();
    let mut store = working(&dir);
    let app = store.create(job("Tester", "Meridian Energy", "")).unwrap();
    let folder = dir.path().join(app.folder.unwrap());
    fs::write(folder.join("Resume.pdf"), "%PDF-1.4").unwrap();

    store.remove(&app.id).unwrap();

    assert_eq!(fs::read_to_string(folder.join("Resume.pdf")).unwrap(), "%PDF-1.4");
}

#[test]
fn the_job_folder_lists_its_files_and_says_which_open() {
    let dir = tempdir().unwrap();
    let mut store = working(&dir);
    let app = store.create(job("Tester", "Meridian Energy", "")).unwrap();
    let folder = dir.path().join(app.folder.as_ref().unwrap());
    for (name, bytes) in [
        ("Resume.pdf", 2048),
        ("Application form.PDF", 10),
        ("Cover letter.DOCX", 10),
        ("Screenshot.png", 10),
        ("notes.md", 10),
        ("tool.exe", 10),
        ("archive.zip", 10),
    ] {
        fs::write(folder.join(name), vec![b'x'; bytes]).unwrap();
    }
    fs::create_dir(folder.join("Drafts")).unwrap();

    let listed = store.job_folder(&app.id).unwrap();
    assert!(listed.there);
    assert_eq!(listed.path, folder);
    // Shown to the user, so it is written one way throughout.
    assert!(!listed.path.to_str().unwrap().contains('/'), "{}", listed.path.display());
    let shown = |files: &[FolderFile]| -> Vec<(String, String, bool)> {
        files.iter().map(|f| (f.name.clone(), f.kind.clone(), f.opens)).collect()
    };
    // PDFs first in their own group; everything else, subfolders too, under Other files.
    assert_eq!(
        shown(&listed.pdfs),
        [("Application form.PDF".into(), "PDF".into(), true), ("Resume.pdf".into(), "PDF".into(), true)]
    );
    assert_eq!(
        shown(&listed.others),
        [
            ("archive.zip".into(), "ZIP".into(), false),
            ("Cover letter.DOCX".into(), "Word".into(), true),
            ("Drafts".into(), "Folder".into(), false),
            ("notes.md".into(), "Text".into(), true),
            ("Screenshot.png".into(), "Picture".into(), true),
            ("tool.exe".into(), "Program".into(), false),
        ]
    );
    assert_eq!(listed.pdfs.iter().find(|f| f.name == "Resume.pdf").unwrap().size, Some(2048));

    assert_eq!(store.folder_file(&app.id, "Resume.pdf").unwrap(), (folder.join("Resume.pdf"), true));
    assert_eq!(store.folder_file(&app.id, "tool.exe").unwrap(), (folder.join("tool.exe"), false));
    for outside in ["../Other/x.pdf", "..", "C:\\Windows\\notepad.exe", "Drafts/../../x.pdf", "missing.pdf"] {
        assert!(store.folder_file(&app.id, outside).is_err(), "{outside}");
    }
}

#[test]
fn a_missing_folder_is_reported_not_made_again() {
    let dir = tempdir().unwrap();
    let mut store = working(&dir);
    let app = store.create(job("Tester", "Meridian Energy", "")).unwrap();
    let folder: PathBuf = dir.path().join(app.folder.as_ref().unwrap());
    fs::remove_dir(&folder).unwrap();

    let listed = store.job_folder(&app.id).unwrap();
    assert!(!listed.there && listed.pdfs.is_empty() && listed.others.is_empty());
    assert!(!folder.exists());
}

#[test]
fn a_job_without_a_folder_has_none_to_list() {
    let dir = tempdir().unwrap();
    let mut store = working(&dir);
    let app = store.create(job("Tester", "Meridian Energy", "")).unwrap();
    without_folder(&dir, &app.id);
    assert_eq!(store.job_folder(&app.id).unwrap_err().to_string(), "This job has no folder");
    assert_eq!(folder_of(&store, &app.id), None);
}

#[test]
fn records_kept_outside_a_working_folder_save_nothing_and_make_no_folders() {
    let dir = tempdir().unwrap();
    let mut store = Store::open(dir.path(), outside(at(2026, 12, 16, 10, 0))).unwrap();
    let refused = store.create(job("Tester", "Meridian Energy", "")).unwrap_err();
    assert!(matches!(refused, Error::NoWorkingFolder));
    assert!(!dir.path().join("Job").exists());
}
