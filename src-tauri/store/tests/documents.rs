mod common;
use common::*;
use std::fs;
use tempfile::{tempdir, TempDir};
use tracker_store::Store;

/// A store with one application, and its Recycle Bin.
fn setup(refuses: bool) -> (TempDir, Store, Bin, String) {
    let dir = tempdir().unwrap();
    let bin = Bin { refuses, ..Default::default() };
    let mut store = Store::open(&dir.path().join("Tracker Data"), outside_with(at(2026, 3, 5, 10, 0), &bin)).unwrap();
    let id = store.create(titled("Optics Engineer")).unwrap().id;
    (dir, store, bin, id)
}

fn names(store: &Store) -> Vec<(String, String)> {
    let app = store.list().unwrap().remove(0);
    app.documents.into_iter().map(|d| (d.kind, d.name)).collect()
}

fn pair(kind: &str, name: &str) -> (String, String) {
    (kind.into(), name.into())
}

#[test]
fn an_attached_pdf_is_copied_into_the_tracker_data_and_the_original_stays() {
    let (dir, mut store, _, id) = setup(false);
    let source = pdf(&dir, "Resume.pdf");

    let app = store.add_document(&id, "resume", &source).unwrap().application;

    let document = &app.documents[0];
    assert_eq!((document.name.as_str(), document.added.as_str()), ("Resume.pdf", "2026-03-05"));
    assert_eq!(document.size, fs::metadata(&source).unwrap().len());
    let kept = store.document_path(&document.id).unwrap();
    assert!(kept.starts_with(dir.path().join("Tracker Data")));
    assert_eq!(kept.file_name().unwrap(), "Resume.pdf");
    assert_eq!(fs::read(&kept).unwrap(), fs::read(&source).unwrap());
    assert!(source.exists());
}

#[test]
fn there_is_one_resume_and_one_cover_letter_and_any_number_of_certificates() {
    let (dir, mut store, bin, id) = setup(false);
    for (kind, name) in [("resume", "Old.pdf"), ("cover_letter", "Letter.pdf"), ("certificate", "Degree.pdf"), ("certificate", "Degree.pdf"), ("resume", "New.pdf")] {
        store.add_document(&id, kind, &pdf(&dir, name)).unwrap();
    }

    assert_eq!(names(&store), [
        pair("cover_letter", "Letter.pdf"),
        pair("certificate", "Degree.pdf"),
        pair("certificate", "Degree.pdf"),
        pair("resume", "New.pdf"),
    ]);
    assert_eq!(*bin.taken.lock().unwrap(), ["Old.pdf"]);
}

#[test]
fn files_that_are_not_usable_pdfs_are_refused_with_a_reason() {
    let (dir, mut store, _, id) = setup(false);
    let photo = dir.path().join("Photo.png");
    fs::write(&photo, "not a pdf").unwrap();
    let empty = dir.path().join("Empty.pdf");
    fs::write(&empty, "").unwrap();
    let huge = dir.path().join("Huge.pdf");
    let mut bytes = b"%PDF-1.4".to_vec();
    bytes.resize(30 * 1024 * 1024 + 1, b' ');
    fs::write(&huge, bytes).unwrap();
    let good = pdf(&dir, "Resume.pdf");

    for (kind, file, reason) in [
        ("resume", &photo, "Photo.png was not attached. Only PDF files up to 30 MB can be added."),
        ("resume", &empty, "Empty.pdf was not attached. The file is empty."),
        ("resume", &huge, "Huge.pdf was not attached. Only PDF files up to 30 MB can be added."),
        ("posting", &good, "A posting PDF only comes from the old app"),
        ("diary", &good, "Unknown kind of document"),
    ] {
        assert_eq!(store.add_document(&id, kind, file).unwrap_err().to_string(), reason);
    }
    assert!(names(&store).is_empty());
    assert!(!dir.path().join("Tracker Data/files").exists());
}

#[test]
fn a_removed_document_goes_to_the_recycle_bin_after_the_record_is_saved() {
    let dir = tempdir().unwrap();
    let data = dir.path().join("Tracker Data");
    let seen = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let (spy, at_recycle) = (seen.clone(), data.clone());
    let mut outside = outside(at(2026, 3, 5, 10, 0));
    outside.recycle = Box::new(move |file| {
        // What a second look at the records shows while the file is being recycled.
        let now = Store::open(&at_recycle, common::outside(at(2026, 3, 5, 10, 0))).unwrap();
        spy.lock().unwrap().push(now.list().unwrap()[0].documents.len());
        fs::remove_file(file)
    });
    let mut store = Store::open(&data, outside).unwrap();
    let id = store.create(titled("Optics Engineer")).unwrap().id;
    let document = store.add_document(&id, "resume", &pdf(&dir, "Resume.pdf")).unwrap().application.documents[0].id.clone();

    let changed = store.remove_document(&document).unwrap();

    assert!(changed.application.documents.is_empty());
    assert!(changed.kept.is_empty());
    assert_eq!(*seen.lock().unwrap(), [0]);
}

#[test]
fn a_file_the_recycle_bin_cannot_take_is_kept_and_named() {
    let (dir, mut store, _, id) = setup(true);
    let added = store.add_document(&id, "resume", &pdf(&dir, "Resume.pdf")).unwrap().application;
    let path = store.document_path(&added.documents[0].id).unwrap();

    let changed = store.remove_document(&added.documents[0].id).unwrap();

    assert!(changed.application.documents.is_empty());
    assert!(path.exists());
    assert_eq!(changed.kept, [format!("Resume.pdf could not be moved to the Recycle Bin, so it was kept at {}", path.display())]);
}

#[test]
fn deleting_an_application_recycles_its_documents() {
    let (dir, mut store, bin, id) = setup(false);
    store.add_document(&id, "resume", &pdf(&dir, "Resume.pdf")).unwrap();
    store.add_document(&id, "certificate", &pdf(&dir, "Degree.pdf")).unwrap();

    let kept = store.remove(&id).unwrap();

    assert!(kept.is_empty());
    let mut taken = bin.taken.lock().unwrap().clone();
    taken.sort();
    assert_eq!(taken, ["Degree.pdf", "Resume.pdf"]);
    assert_eq!(fs::read_dir(dir.path().join("Tracker Data/files")).unwrap().count(), 0);
}

#[test]
fn a_copy_can_be_saved_anywhere_except_over_the_records() {
    let (dir, mut store, _, id) = setup(false);
    let source = pdf(&dir, "Resume.pdf");
    let document = store.add_document(&id, "resume", &source).unwrap().application.documents[0].id.clone();
    let copy = dir.path().join("Sent.pdf");

    store.save_copy(&document, &copy).unwrap();

    assert_eq!(fs::read(&copy).unwrap(), fs::read(&source).unwrap());
    let inside = store.document_path(&document).unwrap();
    assert_eq!(
        store.save_copy(&document, &inside).unwrap_err().to_string(),
        "Choose a folder outside Tracker Data"
    );
    assert_eq!(fs::read(&inside).unwrap(), fs::read(&source).unwrap());
}

#[test]
fn a_read_only_pdf_can_be_attached() {
    let (dir, mut store, _, id) = setup(false);
    let source = pdf(&dir, "Resume.pdf");
    let mut rights = fs::metadata(&source).unwrap().permissions();
    rights.set_readonly(true);
    fs::set_permissions(&source, rights).unwrap();

    let app = store.add_document(&id, "resume", &source).unwrap().application;

    let kept = store.document_path(&app.documents[0].id).unwrap();
    assert!(!fs::metadata(&kept).unwrap().permissions().readonly());
}
