mod common;
use common::*;
use tempfile::tempdir;
use tracker_store::Fields;

#[test]
fn setting_a_status_keeps_its_date_and_note_in_the_timeline() {
    let dir = tempdir().unwrap();
    let mut store = open(&dir, at(2026, 3, 5, 10, 0));
    let id = store.create(titled("Optics Engineer")).unwrap().id;

    store.set_status(&id, "interview_1", "12.03.2026", "Phone call").unwrap();
    store.set_status(&id, "interview_2", "", "").unwrap();

    let app = open(&dir, at(2026, 3, 5, 10, 0)).list().unwrap().remove(0);
    assert_eq!(app.status, "interview_2");
    assert_eq!(app.status_date.as_deref(), Some("2026-03-05"));
    let history: Vec<_> = app.events.iter().map(|e| (e.status.as_str(), e.date.as_str(), e.note.as_str())).collect();
    assert_eq!(history, [("interview_2", "2026-03-05", ""), ("interview_1", "2026-03-12", "Phone call")]);
}

#[test]
fn no_answer_clears_the_status_date_and_counts_the_days_waited() {
    let dir = tempdir().unwrap();
    let mut store = open(&dir, at(2026, 3, 1, 10, 0));
    let id = store.create(titled("Optics Engineer")).unwrap().id;
    store.set_status(&id, "rejected", "", "").unwrap();
    assert_eq!(store.list().unwrap()[0].waiting_days, None);

    let mut later = open(&dir, at(2026, 3, 11, 10, 0));
    let app = later.set_status(&id, "no_answer", "", "").unwrap();

    assert_eq!(app.status_date, None);
    assert_eq!(app.waiting_days, Some(10));
    assert_eq!(app.events.last().unwrap().status, "no_answer");
    assert_eq!(app.events.len(), 2);
}

#[test]
fn a_status_changed_while_editing_is_in_the_timeline_too() {
    let dir = tempdir().unwrap();
    let mut store = open(&dir, at(2026, 3, 5, 10, 0));
    let new = Fields { status: "accepted".into(), status_date: "04.03.2026".into(), ..titled("Optics Engineer") };
    let id = store.create(new.clone()).unwrap().id;

    // Saving again without touching the status adds nothing.
    let same = store.update(&id, new.clone()).unwrap();
    assert_eq!(same.events.len(), 1);
    assert_eq!(same.events[0].date, "2026-03-04");

    let changed = store.update(&id, Fields { status: "rejected".into(), status_date: "".into(), ..new }).unwrap();
    assert_eq!(changed.events.len(), 2);
    assert_eq!(changed.events[1].status, "rejected");
}

#[test]
fn a_wrong_timeline_entry_can_be_removed() {
    let dir = tempdir().unwrap();
    let mut store = open(&dir, at(2026, 3, 5, 10, 0));
    let id = store.create(titled("Optics Engineer")).unwrap().id;
    let entry = store.set_status(&id, "rejected", "", "").unwrap().events[0].id.clone();
    store.set_status(&id, "interview_1", "", "").unwrap();

    let app = store.remove_event(&id, &entry).unwrap();

    assert_eq!(app.events.len(), 1);
    assert_eq!(app.status, "interview_1");
}

#[test]
fn an_unknown_status_or_a_long_note_is_refused() {
    let dir = tempdir().unwrap();
    let mut store = open(&dir, at(2026, 3, 5, 10, 0));
    let id = store.create(titled("Optics Engineer")).unwrap().id;

    let unknown = store.set_status(&id, "ghosted", "", "").unwrap_err();
    let long = store.set_status(&id, "rejected", "", &"n".repeat(1001)).unwrap_err();

    assert_eq!(unknown.to_string(), "Unknown status");
    assert_eq!(long.to_string(), "Shorten the note to save: 1001 of 1000 characters");
    assert!(store.list().unwrap()[0].events.is_empty());
}

#[test]
fn removing_an_application_removes_its_timeline() {
    let dir = tempdir().unwrap();
    let mut store = open(&dir, at(2026, 3, 5, 10, 0));
    let id = store.create(titled("Optics Engineer")).unwrap().id;
    store.set_status(&id, "rejected", "", "").unwrap();

    store.remove(&id).unwrap();

    assert!(store.list().unwrap().is_empty());
}

#[test]
fn removing_the_current_statuss_date_falls_back_to_the_newest_one_left() {
    let dir = tempdir().unwrap();
    let mut store = open(&dir, at(2026, 3, 5, 10, 0));
    let id = store.create(titled("Optics Engineer")).unwrap().id;
    store.set_status(&id, "interview_1", "10.03.2026", "").unwrap();
    let app = store.set_status(&id, "rejected", "20.03.2026", "").unwrap();

    let app = store.remove_event(&id, &app.events[1].id).unwrap();
    assert_eq!((app.status.as_str(), app.status_date.as_deref()), ("interview_1", Some("2026-03-10")));

    let app = store.remove_event(&id, &app.events[0].id).unwrap();
    assert_eq!((app.status.as_str(), app.status_date.as_deref()), ("no_answer", None));
    assert_eq!(app.waiting_days, Some(0));
}

#[test]
fn clearing_the_status_date_while_editing_works_like_removing_it() {
    let dir = tempdir().unwrap();
    let mut store = open(&dir, at(2026, 3, 5, 10, 0));
    let id = store.create(titled("Optics Engineer")).unwrap().id;
    store.set_status(&id, "interview_1", "10.03.2026", "").unwrap();
    store.set_status(&id, "rejected", "20.03.2026", "").unwrap();
    let form = |status: &str| Fields { status: status.into(), ..titled("Optics Engineer") };

    let app = store.update(&id, form("rejected")).unwrap();
    assert_eq!((app.status.as_str(), app.status_date.as_deref()), ("interview_1", Some("2026-03-10")));
    assert_eq!(app.events.len(), 1);

    let app = store.update(&id, form("interview_1")).unwrap();
    assert_eq!((app.status.as_str(), app.status_date.as_deref()), ("no_answer", None));
    assert!(app.events.is_empty());
}

#[test]
fn saving_the_status_a_job_already_has_corrects_its_date() {
    let dir = tempdir().unwrap();
    let mut store = open(&dir, at(2026, 3, 25, 10, 0));
    let id = store.create(titled("Optics Engineer")).unwrap().id;
    let entry = store.set_status(&id, "rejected", "20.03.2026", "By mail").unwrap().events[0].id.clone();

    let app = store.set_status(&id, "rejected", "18.03.2026", "By phone").unwrap();

    assert_eq!(app.status_date.as_deref(), Some("2026-03-18"));
    let history: Vec<_> = app.events.iter().map(|e| (e.id.as_str(), e.date.as_str(), e.note.as_str())).collect();
    assert_eq!(history, [(entry.as_str(), "2026-03-18", "By phone")]);
}

#[test]
fn a_status_date_changed_while_editing_changes_in_the_timeline() {
    let dir = tempdir().unwrap();
    let mut store = open(&dir, at(2026, 3, 25, 10, 0));
    let id = store.create(titled("Optics Engineer")).unwrap().id;
    store.set_status(&id, "rejected", "20.03.2026", "By mail").unwrap();
    let form = |date: &str| Fields { status: "rejected".into(), status_date: date.into(), ..titled("Optics Engineer") };

    let app = store.update(&id, form("18.03.2026")).unwrap();

    assert_eq!(app.status_date.as_deref(), Some("2026-03-18"));
    let history: Vec<_> = app.events.iter().map(|e| (e.date.as_str(), e.note.as_str())).collect();
    assert_eq!(history, [("2026-03-18", "By mail")]);
}

#[test]
fn a_new_status_without_a_date_is_dated_today_like_its_entry() {
    let dir = tempdir().unwrap();
    let mut store = open(&dir, at(2026, 3, 5, 10, 0));
    let rejected = Fields { status: "rejected".into(), ..titled("Optics Engineer") };

    let made = store.create(rejected.clone()).unwrap();
    assert_eq!(made.status_date.as_deref(), Some("2026-03-05"));

    let id = store.create(titled("Test Engineer")).unwrap().id;
    let edited = store.update(&id, rejected).unwrap();
    assert_eq!(edited.status_date.as_deref(), Some("2026-03-05"));
    assert_eq!(edited.events[0].date, "2026-03-05");
}

/// Two entries of one status, where the newer one is then moved before the older.
#[test]
fn a_correction_goes_to_the_entry_that_carries_the_status_date() {
    let dir = tempdir().unwrap();
    let mut store = open(&dir, at(2026, 3, 25, 10, 0));
    let id = store.create(titled("Optics Engineer")).unwrap().id;
    store.set_status(&id, "rejected", "10.03.2026", "").unwrap();
    store.set_status(&id, "interview_1", "15.03.2026", "").unwrap();
    store.set_status(&id, "rejected", "20.03.2026", "").unwrap();
    store.set_status(&id, "rejected", "05.03.2026", "").unwrap();
    let dates = |app: &tracker_store::Application| {
        app.events.iter().filter(|e| e.status == "rejected").map(|e| e.date.clone()).collect::<Vec<_>>()
    };

    let app = store.set_status(&id, "rejected", "06.03.2026", "").unwrap();
    assert_eq!(dates(&app), ["2026-03-06", "2026-03-10"]);

    let form = Fields { status: "rejected".into(), status_date: "07.03.2026".into(), ..titled("Optics Engineer") };
    let app = store.update(&id, form).unwrap();
    assert_eq!(dates(&app), ["2026-03-07", "2026-03-10"]);

    // Removing the other one of the two leaves the status and its date alone.
    let other = app.events.iter().find(|e| e.date == "2026-03-10").unwrap().id.clone();
    let app = store.remove_event(&id, &other).unwrap();
    assert_eq!((app.status.as_str(), app.status_date.as_deref()), ("rejected", Some("2026-03-07")));
}

#[test]
fn a_blank_date_keeps_the_one_the_current_status_has() {
    let dir = tempdir().unwrap();
    let mut store = open(&dir, at(2026, 3, 25, 10, 0));
    let id = store.create(titled("Optics Engineer")).unwrap().id;
    store.set_status(&id, "rejected", "20.03.2026", "").unwrap();

    let app = store.set_status(&id, "rejected", "", "By mail").unwrap();

    assert_eq!(app.status_date.as_deref(), Some("2026-03-20"));
    assert_eq!((app.events[0].date.as_str(), app.events[0].note.as_str()), ("2026-03-20", "By mail"));
}
