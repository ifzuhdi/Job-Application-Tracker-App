mod common;
use common::*;
use tempfile::tempdir;

#[test]
fn an_application_with_only_a_title_is_listed_with_defaults() {
    let dir = tempdir().unwrap();
    let mut store = open(&dir, at(2026, 3, 5, 10, 0));

    store.create(titled("Optics Engineer")).unwrap();

    let all = store.list().unwrap();
    assert_eq!(all.len(), 1);
    assert_eq!(all[0].job_title, "Optics Engineer");
    assert_eq!(all[0].applied_date.as_deref(), Some("2026-03-05"));
    assert_eq!(all[0].currency, "EUR");
    assert_eq!(all[0].status, "no_answer");
}

#[test]
fn applications_are_still_there_after_reopening() {
    let dir = tempdir().unwrap();
    open(&dir, at(2026, 3, 5, 10, 0)).create(titled("Optics Engineer")).unwrap();

    let again = open(&dir, at(2026, 3, 6, 10, 0));

    assert_eq!(again.list().unwrap()[0].job_title, "Optics Engineer");
}

#[test]
fn a_blank_title_is_refused_and_nothing_is_saved() {
    let dir = tempdir().unwrap();
    let mut store = open(&dir, at(2026, 3, 5, 10, 0));

    let refused = store.create(titled("   ")).unwrap_err();

    assert_eq!(refused.to_string(), "Add a job title to save");
    assert!(store.list().unwrap().is_empty());
}

#[test]
fn the_applied_date_is_the_date_in_germany() {
    let dir = tempdir().unwrap();
    // 23:30 UTC on 5 March is already 6 March in Berlin.
    let mut store = open(&dir, at(2026, 3, 5, 23, 30));

    let app = store.create(titled("Optics Engineer")).unwrap();

    assert_eq!(app.applied_date.as_deref(), Some("2026-03-06"));
}
