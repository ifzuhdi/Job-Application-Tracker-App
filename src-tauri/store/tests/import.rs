//! All names, companies and files here are made up.
mod common;
use common::*;
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;
use tempfile::{tempdir, TempDir};
use tracker_store::{ImportReport, Store};

fn file(id: &str, kind: &str, name: &str) -> Value {
    json!({ "id": id, "kind": kind, "name": name, "size": 1, "uploaded_at": "2026-01-15T23:30:00.000Z" })
}

fn record(id: &str, title: &str, files: Vec<Value>) -> Value {
    json!({
        "id": id, "job_name": title, "company": "Northwind Robotics", "location": "Berlin",
        "status": "no_answer", "status_date": null, "salary": null, "currency": "EUR",
        "issued_date": null, "applied_date": "2026-01-10", "url": "", "notes": "",
        "events": [], "files": files,
        "created_at": "2026-01-10T09:00:00.000Z", "updated_at": "2026-01-11T09:00:00.000Z",
    })
}

/// The old app's folder, with a cache beside the records as the real one has.
fn old_app(dir: &TempDir, records: Vec<Value>, missing: &[&str]) -> PathBuf {
    let app = dir.path().join("Old Tracker");
    let data = app.join("data");
    fs::create_dir_all(data.join(".cache")).unwrap();
    fs::write(data.join(".cache").join("index"), "cached").unwrap();
    for record in &records {
        for file in record["files"].as_array().into_iter().flatten() {
            let id = file["id"].as_str().unwrap();
            if !missing.contains(&id) {
                let folder = data.join("files").join(record["id"].as_str().unwrap());
                fs::create_dir_all(&folder).unwrap();
                fs::write(folder.join(format!("{id}.pdf")), format!("%PDF-1.4 made up {id}")).unwrap();
            }
        }
    }
    let db = json!({ "version": 1, "applications": records });
    fs::write(data.join("db.json"), serde_json::to_vec_pretty(&db).unwrap()).unwrap();
    app
}

fn new_store(dir: &TempDir) -> Store {
    Store::open(&dir.path().join("Tracker Data"), outside(at(2026, 3, 5, 10, 0))).unwrap()
}

fn reasons(report: &ImportReport) -> Vec<(&str, &str)> {
    report.to_check.iter().map(|c| (c.title.as_str(), c.reason.as_str())).collect()
}

/// Every file under `folder` with its contents and time of last change.
fn everything(folder: &Path) -> BTreeMap<PathBuf, (Vec<u8>, SystemTime)> {
    let mut found = BTreeMap::new();
    for entry in fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            found.extend(everything(&path));
            found.insert(path, (Vec::new(), SystemTime::UNIX_EPOCH));
        } else {
            found.insert(path.clone(), (fs::read(&path).unwrap(), fs::metadata(&path).unwrap().modified().unwrap()));
        }
    }
    found
}

#[test]
fn records_timeline_and_documents_arrive_with_their_old_identifiers() {
    let dir = tempdir().unwrap();
    let long_note = "x".repeat(6000);
    let mut full = record("app-1", "  Optics Engineer (m/w/d) ", vec![
        file("f-resume", "resume", "Resume.pdf"),
        file("f-letter", "cover_letter", "Letter.pdf"),
        file("f-offer", "job_offer", "Posting.pdf"),
        file("f-degree", "other", "Degree.pdf"),
    ]);
    full["status"] = json!("interview_1");
    full["status_date"] = json!("2026-01-20");
    full["salary"] = json!(62000.5);
    full["issued_date"] = json!("2026-01-05");
    full["url"] = json!("not a web address");
    full["notes"] = json!(long_note);
    full["events"] = json!([{ "id": "ev-1", "status": "interview_1", "date": "2026-01-20", "note": "Call at 10", "created_at": "2026-01-12T09:00:00.000Z" }]);
    let old = old_app(&dir, vec![full, record("app-2", "Buyer", vec![])], &[]);
    let mut store = new_store(&dir);

    let report = store.import(&old).unwrap();

    assert_eq!((report.applications, report.pdfs), (2, 4));
    assert!(report.to_check.is_empty(), "{:?}", reasons(&report));
    let app = store.list().unwrap().into_iter().find(|a| a.id == "app-1").unwrap();
    assert_eq!(
        (app.job_title.as_str(), app.company.as_str(), app.city.as_str(), app.link.as_str()),
        ("  Optics Engineer (m/w/d) ", "Northwind Robotics", "Berlin", "not a web address")
    );
    assert_eq!((app.status.as_str(), app.status_date.as_deref()), ("interview_1", Some("2026-01-20")));
    assert_eq!((app.salary, app.currency.as_str()), (Some(62000.5), "EUR"));
    assert_eq!((app.offer_date.as_deref(), app.applied_date.as_deref()), (Some("2026-01-05"), Some("2026-01-10")));
    assert_eq!(app.notes, long_note);
    assert_eq!((app.created_at.as_str(), app.updated_at.as_str()), ("2026-01-10T09:00:00.000Z", "2026-01-11T09:00:00.000Z"));
    assert_eq!((app.events[0].id.as_str(), app.events[0].date.as_str(), app.events[0].note.as_str()), ("ev-1", "2026-01-20", "Call at 10"));
    let documents: Vec<_> = app.documents.iter().map(|d| (d.id.as_str(), d.kind.as_str(), d.name.as_str(), d.added.as_str())).collect();
    // Added on the German date.
    assert_eq!(documents, [
        ("f-resume", "resume", "Resume.pdf", "2026-01-16"),
        ("f-letter", "cover_letter", "Letter.pdf", "2026-01-16"),
        ("f-offer", "posting", "Posting.pdf", "2026-01-16"),
        ("f-degree", "certificate", "Degree.pdf", "2026-01-16"),
    ]);
    for document in &app.documents {
        let kept = store.document_path(&document.id).unwrap();
        assert!(kept.starts_with(dir.path().join("Tracker Data")));
        assert_eq!(fs::read_to_string(kept).unwrap(), format!("%PDF-1.4 made up {}", document.id));
    }
}

#[test]
fn nothing_in_the_old_folder_is_written_moved_or_deleted() {
    let dir = tempdir().unwrap();
    let old = old_app(&dir, vec![record("app-1", "Buyer", vec![file("f-1", "resume", "Resume.pdf"), file("f-2", "other", "CV.pdf")])], &["f-2"]);
    let before = everything(&old);
    let mut store = new_store(&dir);

    store.import(&old).unwrap();
    // Changing and removing what was imported does not reach back either.
    let app = store.list().unwrap().remove(0);
    store.remove_document(&app.documents[0].id).unwrap();
    store.remove(&app.id).unwrap();

    assert_eq!(everything(&old), before);
}

#[test]
fn the_report_says_what_did_not_arrive_and_what_to_look_at() {
    let dir = tempdir().unwrap();
    let old = old_app(
        &dir,
        vec![
            record("app-1", "Optics Engineer", vec![file("gone", "resume", "Resume.pdf"), file("f-2", "other", "Max CV 2026.pdf")]),
            record("app-2", "Buyer", vec![file("f-3", "other", "Anschreiben.pdf"), file("f-4", "other", "Reference letter.pdf"), file("f-5", "other", "Service Manual.pdf")]),
            record("app-3", "", vec![]),
            json!("not a record"),
        ],
        &["gone"],
    );
    let mut store = new_store(&dir);

    let report = store.import(&old).unwrap();

    assert_eq!((report.applications, report.pdfs), (3, 4));
    assert_eq!(reasons(&report), [
        ("Optics Engineer", "Resume.pdf is listed in the old app, but the file is missing"),
        ("Optics Engineer", "Max CV 2026.pdf is under certificates, but looks like a resume"),
        ("Buyer", "Anschreiben.pdf is under certificates, but looks like a cover letter"),
        ("", "Has no title"),
        ("", "Could not be read from db.json, so it was not copied"),
    ]);
    assert_eq!(report.to_check[0].id.as_deref(), Some("app-1"));
}

#[test]
fn importing_the_same_records_again_does_not_double_them() {
    let dir = tempdir().unwrap();
    let old = old_app(&dir, vec![record("app-1", "Buyer", vec![file("f-1", "resume", "Resume.pdf")])], &[]);
    let mut store = new_store(&dir);
    store.import(&old).unwrap();

    let again = store.import(&old).unwrap();

    assert_eq!((again.applications, again.pdfs), (0, 0));
    assert_eq!(store.list().unwrap().len(), 1);
    assert_eq!(store.list().unwrap()[0].documents.len(), 1);
}

#[test]
fn the_data_folder_itself_can_be_chosen_and_other_folders_are_refused() {
    let dir = tempdir().unwrap();
    let old = old_app(&dir, vec![record("app-1", "Buyer", vec![])], &[]);
    let mut store = new_store(&dir);
    let empty = dir.path().join("Empty");
    fs::create_dir_all(&empty).unwrap();

    let none = store.import(&empty).unwrap_err().to_string();
    assert_eq!(none, "There is no db.json here. Choose the data folder of your old tracker.");

    fs::write(empty.join("db.json"), "{ half a file").unwrap();
    let broken = store.import(&empty).unwrap_err().to_string();
    assert_eq!(broken, "db.json could not be read, so nothing was imported.");
    assert!(store.list().unwrap().is_empty());

    assert_eq!(store.import(&old.join("data")).unwrap().applications, 1);
}

#[test]
fn identifiers_cannot_reach_outside_the_old_data() {
    let dir = tempdir().unwrap();
    fs::write(dir.path().join("secret.pdf"), "%PDF-1.4 not yours").unwrap();
    let old = old_app(&dir, vec![record("app-1", "Buyer", vec![])], &[]);
    let data = old.join("data");
    let db = json!({ "applications": [record("..", "Sneaky", vec![file("../../../secret", "resume", "secret.pdf")])] });
    fs::write(data.join("db.json"), db.to_string()).unwrap();
    let mut store = new_store(&dir);

    let report = store.import(&old).unwrap();

    assert_eq!(report.pdfs, 0);
    assert_eq!(reasons(&report), [("Sneaky", "secret.pdf has an unusual identifier and was not copied")]);
    assert!(store.list().unwrap()[0].documents.is_empty());
}

#[test]
fn repeated_identifiers_and_leftovers_lose_nothing() {
    let dir = tempdir().unwrap();
    // Left behind by an import that was cut off.
    let leftover = dir.path().join("Tracker Data").join("files").join("f-1");
    let old = old_app(
        &dir,
        vec![
            record("app-1", "Buyer", vec![file("f-1", "resume", "Resume.pdf")]),
            record("app-2", "Driver", vec![file("f-1", "resume", "Resume.pdf")]),
            record("app-1", "Buyer copy", vec![]),
        ],
        &[],
    );
    let mut store = new_store(&dir);
    fs::create_dir_all(&leftover).unwrap();
    fs::write(leftover.join("Resume.pdf"), "half").unwrap();

    let report = store.import(&old).unwrap();

    assert_eq!((report.applications, report.pdfs), (2, 2));
    assert_eq!(reasons(&report), [("Buyer copy", "Has the same identifier as an earlier record, so it was not copied")]);
    for app in store.list().unwrap() {
        let kept = store.document_path(&app.documents[0].id).unwrap();
        assert_eq!(fs::read_to_string(kept).unwrap(), "%PDF-1.4 made up f-1");
    }
}

#[test]
fn nothing_is_changed_on_the_way_in_without_saying_so() {
    let dir = tempdir().unwrap();
    let mut typed = record("app-1", "Optics Engineer", vec![file("f-1", "resume", "A.pdf"), file("f-2", "resume", "B.pdf")]);
    typed["salary"] = json!("62.000 €");
    let mut unreadable = record("app-2", "Buyer", vec![]);
    unreadable["salary"] = json!("about 60k");
    let mut broken = record("app-3", "Driver", vec![]);
    broken["events"] = json!(null);
    let old = old_app(&dir, vec![typed, unreadable, broken], &[]);
    let mut store = new_store(&dir);

    let report = store.import(&old).unwrap();

    assert_eq!(reasons(&report), [
        ("Optics Engineer", "B.pdf is a second resume, so it is under certificates"),
        ("Buyer", "Salary “about 60k” could not be read and was left empty"),
        ("Driver", "Could not be read from db.json, so it was not copied"),
    ]);
    let app = store.list().unwrap().into_iter().find(|a| a.id == "app-1").unwrap();
    assert_eq!(app.salary, Some(62000.0));
}

fn event(id: &str, status: &str, date: &str) -> Value {
    json!({ "id": id, "status": status, "date": date, "note": "", "created_at": format!("{date}T09:00:00.000Z") })
}

fn by_id(store: &Store, id: &str) -> tracker_store::Application {
    store.list().unwrap().into_iter().find(|a| a.id == id).unwrap_or_else(|| panic!("no {id}"))
}

fn documents(app: &tracker_store::Application) -> Vec<(&str, &str)> {
    app.documents.iter().map(|d| (d.kind.as_str(), d.name.as_str())).collect()
}

#[test]
fn a_repeat_import_adds_new_records_and_refreshes_unedited_ones() {
    let dir = tempdir().unwrap();
    let mut first = record("app-1", "Buyer", vec![file("f-1", "resume", "Resume.pdf")]);
    first["events"] = json!([event("ev-1", "interview_1", "2026-01-20")]);
    let old = old_app(&dir, vec![first.clone()], &[]);
    let bin = Bin::default();
    let mut store = Store::open(&dir.path().join("Tracker Data"), outside_with(at(2026, 3, 5, 10, 0), &bin)).unwrap();
    store.import(&old).unwrap();

    first["company"] = json!("Zander GmbH");
    first["status"] = json!("accepted");
    first["updated_at"] = json!("2026-02-01T09:00:00.000Z");
    first["events"] = json!([event("ev-1", "interview_1", "2026-01-20"), event("ev-2", "accepted", "2026-02-01")]);
    first["files"] = json!([file("f-9", "resume", "Resume v2.pdf"), file("f-2", "other", "Degree.pdf")]);
    fs::remove_dir_all(&old).unwrap();
    let old = old_app(&dir, vec![first, record("app-2", "Driver", vec![])], &[]);

    let report = store.import(&old).unwrap();

    assert_eq!((report.applications, report.refreshed, report.pdfs), (1, 1, 2));
    assert!(report.to_check.is_empty(), "{:?}", reasons(&report));
    let app = by_id(&store, "app-1");
    assert_eq!((app.company.as_str(), app.status.as_str()), ("Zander GmbH", "accepted"));
    assert_eq!(app.events.iter().map(|e| e.id.as_str()).collect::<Vec<_>>(), ["ev-1", "ev-2"]);
    assert_eq!(documents(&app), [("resume", "Resume v2.pdf"), ("certificate", "Degree.pdf")]);
    // The replaced resume goes to the Recycle Bin, not away for good.
    assert_eq!(*bin.taken.lock().unwrap(), ["Resume.pdf"]);

    // Nothing new: nothing changes, and nothing is doubled.
    let again = store.import(&old).unwrap();
    assert_eq!((again.applications, again.refreshed, again.pdfs), (0, 0, 0));
    assert_eq!(by_id(&store, "app-1").events.len(), 2);
    assert_eq!(by_id(&store, "app-1").documents.len(), 2);
}

#[test]
fn records_edited_here_keep_their_fields_and_documents_and_are_listed() {
    let dir = tempdir().unwrap();
    let records = vec![
        record("typed", "Buyer", vec![]),
        record("moved-on", "Driver", vec![]),
        record("attached", "Planner", vec![file("f-1", "resume", "Resume.pdf")]),
    ];
    let old = old_app(&dir, records.clone(), &[]);
    let mut store = new_store(&dir);
    store.import(&old).unwrap();
    store.update("typed", titled("Senior Buyer")).unwrap();
    store.set_status("moved-on", "rejected", "", "").unwrap();
    store.add_document("attached", "resume", &pdf(&dir, "Mine.pdf")).unwrap();

    let changed = records
        .into_iter()
        .map(|mut record| {
            record["company"] = json!("Zander GmbH");
            record["updated_at"] = json!("2026-02-01T09:00:00.000Z");
            record
        })
        .collect();
    fs::remove_dir_all(&old).unwrap();
    let old = old_app(&dir, changed, &[]);
    let report = store.import(&old).unwrap();

    assert_eq!((report.applications, report.refreshed, report.pdfs), (0, 0, 0));
    let kept = "Edited here, so your version was kept";
    assert_eq!(reasons(&report), [("Senior Buyer", kept), ("Driver", kept), ("Planner", kept)]);
    assert_eq!(by_id(&store, "typed").job_title, "Senior Buyer");
    assert_eq!(by_id(&store, "moved-on").status, "rejected");
    assert_eq!(by_id(&store, "moved-on").company, "Northwind Robotics");
    assert_eq!(documents(&by_id(&store, "attached")), [("resume", "Mine.pdf")]);
}

#[test]
fn deletions_in_the_old_app_are_not_copied_over() {
    let dir = tempdir().unwrap();
    let mut first = record("app-1", "Buyer", vec![file("f-1", "resume", "Resume.pdf")]);
    first["events"] = json!([event("ev-1", "interview_1", "2026-01-20")]);
    let old = old_app(&dir, vec![first.clone(), record("app-2", "Driver", vec![])], &[]);
    let mut store = new_store(&dir);
    store.import(&old).unwrap();

    first["events"] = json!([]);
    first["files"] = json!([]);
    first["updated_at"] = json!("2026-02-01T09:00:00.000Z");
    fs::remove_dir_all(&old).unwrap();
    let old = old_app(&dir, vec![first], &[]);
    store.import(&old).unwrap();

    assert_eq!(store.list().unwrap().len(), 2);
    assert_eq!(by_id(&store, "app-1").events.len(), 1);
    assert_eq!(documents(&by_id(&store, "app-1")), [("resume", "Resume.pdf")]);
}

#[test]
fn a_record_deleted_here_is_not_brought_back() {
    let dir = tempdir().unwrap();
    let old = old_app(&dir, vec![record("app-1", "Buyer", vec![])], &[]);
    let mut store = new_store(&dir);
    store.import(&old).unwrap();
    store.remove("app-1").unwrap();

    let report = store.import(&old).unwrap();

    assert_eq!(report.applications, 0);
    assert_eq!(reasons(&report), [("Buyer", "Deleted here, so it was not brought back")]);
    assert!(store.list().unwrap().is_empty());
}

#[test]
fn two_timeline_entries_with_one_identifier_both_arrive() {
    let dir = tempdir().unwrap();
    let mut typed = record("app-1", "Buyer", vec![]);
    typed["events"] = json!([event("e1", "interview_1", "2026-01-20"), event("e1", "rejected", "2026-01-25")]);
    let old = old_app(&dir, vec![typed], &[]);
    let mut store = new_store(&dir);

    store.import(&old).unwrap();
    store.import(&old).unwrap();

    assert_eq!(by_id(&store, "app-1").events.len(), 2);
}

#[test]
fn an_older_copy_of_the_old_data_rolls_nothing_back() {
    let dir = tempdir().unwrap();
    let mut newer = record("app-1", "Buyer", vec![]);
    newer["company"] = json!("Zander GmbH");
    newer["updated_at"] = json!("2026-02-01T09:00:00.000Z");
    let old = old_app(&dir, vec![newer], &[]);
    let mut store = new_store(&dir);
    store.import(&old).unwrap();

    fs::remove_dir_all(&old).unwrap();
    let old = old_app(&dir, vec![record("app-1", "Buyer", vec![])], &[]);
    let report = store.import(&old).unwrap();

    assert_eq!(report.refreshed, 0);
    assert_eq!(reasons(&report), [("Buyer", "The old app holds an older version, so this one was kept")]);
    assert_eq!(by_id(&store, "app-1").company, "Zander GmbH");
}

#[test]
fn the_same_file_added_under_another_kind_arrives() {
    let dir = tempdir().unwrap();
    let mut first = record("app-1", "Buyer", vec![file("f-1", "resume", "Resume.pdf")]);
    let old = old_app(&dir, vec![first.clone()], &[]);
    let mut store = new_store(&dir);
    store.import(&old).unwrap();

    first["files"] = json!([file("f-1", "resume", "Resume.pdf"), file("f-2", "other", "Resume.pdf")]);
    first["updated_at"] = json!("2026-02-01T09:00:00.000Z");
    fs::remove_dir_all(&old).unwrap();
    let old = old_app(&dir, vec![first], &[]);
    fs::write(old.join("data/files/app-1/f-2.pdf"), "%PDF-1.4 made up f-1").unwrap();
    let report = store.import(&old).unwrap();

    assert_eq!(report.pdfs, 1);
    assert_eq!(documents(&by_id(&store, "app-1")), [("resume", "Resume.pdf"), ("certificate", "Resume.pdf")]);
}

#[test]
fn a_removed_date_is_not_brought_back_by_importing_again() {
    let dir = tempdir().unwrap();
    let mut first = record("app-1", "Buyer", vec![]);
    first["status"] = json!("rejected");
    first["status_date"] = json!("2026-01-20");
    first["events"] = json!([event("ev-1", "rejected", "2026-01-20")]);
    let old = old_app(&dir, vec![first], &[]);
    let mut store = new_store(&dir);
    store.import(&old).unwrap();
    store.remove_event("app-1", "ev-1").unwrap();

    store.import(&old).unwrap();

    let app = by_id(&store, "app-1");
    assert_eq!((app.status.as_str(), app.events.len()), ("no_answer", 0));
}

/// The old app, and this one before the status followed the timeline, could leave a status
/// with no entry behind it.
#[test]
fn a_status_left_without_its_date_gets_one_when_set_again() {
    let dir = tempdir().unwrap();
    let mut stuck = record("app-1", "Buyer", vec![]);
    stuck["status"] = json!("rejected");
    let old = old_app(&dir, vec![stuck], &[]);
    let mut store = new_store(&dir);
    store.import(&old).unwrap();

    let app = store.set_status("app-1", "rejected", "20.01.2026", "").unwrap();

    assert_eq!(app.status_date.as_deref(), Some("2026-01-20"));
    let history: Vec<_> = app.events.iter().map(|e| (e.status.as_str(), e.date.as_str())).collect();
    assert_eq!(history, [("rejected", "2026-01-20")]);
}

#[test]
fn an_empty_imported_status_date_is_not_a_cleared_one() {
    let dir = tempdir().unwrap();
    let mut first = record("app-1", "Buyer", vec![]);
    first["status"] = json!("rejected");
    first["status_date"] = json!("");
    first["events"] = json!([event("ev-1", "rejected", "2026-01-20")]);
    let old = old_app(&dir, vec![first], &[]);
    let mut store = new_store(&dir);
    store.import(&old).unwrap();

    let form = tracker_store::Fields { status: "rejected".into(), notes: "Asked again".into(), ..titled("Buyer") };
    let app = store.update("app-1", form).unwrap();

    assert_eq!((app.status.as_str(), app.events.len()), ("rejected", 1));
}

/// The screen edits a note in one line, so the line breaks of an imported one never arrive.
#[test]
fn correcting_a_date_keeps_the_line_breaks_of_a_note() {
    let dir = tempdir().unwrap();
    let mut first = record("app-1", "Buyer", vec![]);
    first["status"] = json!("rejected");
    let mut noted = event("ev-1", "rejected", "2026-01-20");
    noted["note"] = json!("By mail.\nAsk in May.");
    first["events"] = json!([noted]);
    let old = old_app(&dir, vec![first], &[]);
    let mut store = new_store(&dir);
    store.import(&old).unwrap();

    let app = store.set_status("app-1", "rejected", "21.01.2026", "By mail.Ask in May.").unwrap();

    assert_eq!(app.events[0].note, "By mail.\nAsk in May.");
}

#[test]
fn imported_records_count_in_the_answer_times_by_their_status_date() {
    let dir = tempdir().unwrap();
    let mut rejected = record("r1", "Sample Rejected", vec![]);
    rejected["status"] = json!("rejected");
    rejected["status_date"] = json!("2026-02-01");
    let mut talked = record("r2", "Sample Interview", vec![]);
    talked["status"] = json!("interview_1");
    talked["status_date"] = json!("2026-01-20");
    let old = old_app(&dir, vec![rejected, talked], &[]);
    let mut store = new_store(&dir);
    store.import(&old).unwrap();

    let overview = store.overview("all").unwrap();
    let median = |from: &str, to: &str| overview.answers.iter().find(|a| a.from == from && a.to == to).unwrap().median;
    // Both were applied for on 10 January.
    assert_eq!(median("applied", "rejected"), Some(22.0));
    assert_eq!(median("applied", "interview"), Some(10.0));
}
