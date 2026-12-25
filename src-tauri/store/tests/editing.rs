mod common;
use common::*;
use tempfile::tempdir;
use tracker_store::Fields;

fn everything() -> Fields {
    Fields {
        job_title: "Optics Engineer".into(),
        company: "Northwind Robotics".into(),
        city: "Berlin".into(),
        link: "https://example.com/jobs/1".into(),
        salary: "62.000".into(),
        currency: "chf".into(),
        applied_date: "01.03.2026".into(),
        offer_date: "2026-03-20".into(),
        notes: "Referral from a friend".into(),
        ..Default::default()
    }
}

#[test]
fn every_field_is_kept() {
    let dir = tempdir().unwrap();
    open(&dir, at(2026, 3, 5, 10, 0)).create(everything()).unwrap();

    let app = open(&dir, at(2026, 3, 5, 10, 0)).list().unwrap().remove(0);

    assert_eq!(app.company, "Northwind Robotics");
    assert_eq!(app.city, "Berlin");
    assert_eq!(app.link, "https://example.com/jobs/1");
    assert_eq!(app.salary, Some(62000.0));
    assert_eq!(app.currency, "CHF");
    assert_eq!(app.applied_date.as_deref(), Some("2026-03-01"));
    assert_eq!(app.offer_date.as_deref(), Some("2026-03-20"));
    assert_eq!(app.notes, "Referral from a friend");
}

#[test]
fn an_edit_replaces_the_fields_and_dates_the_change() {
    let dir = tempdir().unwrap();
    let id = open(&dir, at(2026, 3, 5, 10, 0)).create(everything()).unwrap().id;

    let mut later = open(&dir, at(2026, 3, 9, 10, 0));
    let changed = Fields { city: "Hamburg".into(), salary: "".into(), offer_date: "".into(), ..everything() };
    later.update(&id, changed).unwrap();

    let app = later.list().unwrap().remove(0);
    assert_eq!(app.city, "Hamburg");
    assert_eq!(app.salary, None);
    assert_eq!(app.offer_date, None);
    assert!(app.created_at.starts_with("2026-03-05"));
    assert!(app.updated_at.starts_with("2026-03-09"));
}

#[test]
fn a_value_over_its_limit_is_refused_and_nothing_is_cut() {
    let dir = tempdir().unwrap();
    let mut store = open(&dir, at(2026, 3, 5, 10, 0));
    let id = store.create(everything()).unwrap().id;
    let long = |n: usize| "ä".repeat(n);

    for (fields, message) in [
        (Fields { job_title: long(501), ..everything() }, "Shorten the job title to save: 501 of 500 characters"),
        (Fields { company: long(501), ..everything() }, "Shorten the company to save: 501 of 500 characters"),
        (Fields { city: long(501), ..everything() }, "Shorten the city to save: 501 of 500 characters"),
        (Fields { link: long(1001), ..everything() }, "Shorten the posting link to save: 1001 of 1000 characters"),
        (Fields { notes: long(5001), ..everything() }, "Shorten the notes to save: 5001 of 5000 characters"),
    ] {
        assert_eq!(store.update(&id, fields.clone()).unwrap_err().to_string(), message);
        assert_eq!(store.create(fields).unwrap_err().to_string(), message);
    }
    assert_eq!(store.list().unwrap().len(), 1);

    store.update(&id, Fields { notes: long(5000), ..everything() }).unwrap();
    assert_eq!(store.list().unwrap()[0].notes.chars().count(), 5000);
}

#[test]
fn a_date_or_salary_that_cannot_be_read_is_refused() {
    let dir = tempdir().unwrap();
    let mut store = open(&dir, at(2026, 3, 5, 10, 0));

    let date = store.create(Fields { offer_date: "31.02.2026".into(), ..everything() }).unwrap_err();
    let salary = store.create(Fields { salary: "about 60k".into(), ..everything() }).unwrap_err();

    assert_eq!(date.to_string(), "Enter the offer issued date as DD.MM.YYYY");
    assert_eq!(salary.to_string(), "Enter the salary as a number, such as 62000");
    assert!(store.list().unwrap().is_empty());
}

#[test]
fn salaries_can_be_typed_the_german_way() {
    let dir = tempdir().unwrap();
    let mut store = open(&dir, at(2026, 3, 5, 10, 0));

    for (typed, read) in [("62000", 62000.0), ("62.000 €", 62000.0), ("1.250.000", 1250000.0), ("2.500,50", 2500.5), ("18.5", 18.5)] {
        let app = store.create(Fields { salary: typed.into(), ..everything() }).unwrap();
        assert_eq!(app.salary, Some(read), "{typed}");
    }
}

#[test]
fn salaries_can_be_typed_the_english_way() {
    let dir = tempdir().unwrap();
    let mut store = open(&dir, at(2026, 3, 5, 10, 0));

    for (typed, read) in [("62,000", 62000.0), ("1,250,000", 1250000.0), ("62,000.50", 62000.5), ("62,5", 62.5), ("62000,000", 62000.0)] {
        let app = store.create(Fields { salary: typed.into(), ..everything() }).unwrap();
        assert_eq!(app.salary, Some(read), "{typed}");
    }
}

#[test]
fn a_comma_that_could_mean_two_things_is_still_asked_about() {
    let dir = tempdir().unwrap();
    let mut store = open(&dir, at(2026, 3, 5, 10, 0));

    for typed in ["0,500", ",500", "1.5,000", "12.5,000", "1.50,000", "00,000"] {
        let refused = store.create(Fields { salary: typed.into(), ..everything() }).unwrap_err();
        assert_eq!(refused.to_string(), "Enter the salary as a number, such as 62000", "{typed}");
    }
    assert!(store.list().unwrap().is_empty());
}

#[test]
fn a_removed_application_is_gone_and_the_others_stay() {
    let dir = tempdir().unwrap();
    let mut store = open(&dir, at(2026, 3, 5, 10, 0));
    let gone = store.create(titled("Optics Engineer")).unwrap().id;
    store.create(titled("Acoustics Analyst")).unwrap();

    store.remove(&gone).unwrap();

    let left = open(&dir, at(2026, 3, 5, 10, 0)).list().unwrap();
    assert_eq!(left.len(), 1);
    assert_eq!(left[0].job_title, "Acoustics Analyst");
    assert_eq!(store.remove(&gone).unwrap_err().to_string(), "That application no longer exists");
}
