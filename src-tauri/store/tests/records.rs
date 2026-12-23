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
