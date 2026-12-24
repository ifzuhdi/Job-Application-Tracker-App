mod common;
use common::*;
use tempfile::tempdir;
use tracker_store::{Fields, Store};

fn job(title: &str, company: &str, city: &str, link: &str) -> Fields {
    Fields {
        job_title: title.into(),
        company: company.into(),
        city: city.into(),
        link: link.into(),
        ..Default::default()
    }
}

fn store_with(jobs: &[Fields]) -> (tempfile::TempDir, Store, Vec<String>) {
    let dir = tempdir().unwrap();
    let mut store = open(&dir, at(2026, 12, 16, 10, 0));
    let ids = jobs.iter().map(|fields| store.create(fields.clone()).unwrap().id).collect();
    (dir, store, ids)
}

#[test]
fn the_same_link_matches_whatever_tracking_it_carries() {
    let (_dir, store, ids) = store_with(&[job("Tester", "Meridian Energy", "Berlin", "https://jobs.example.com/view/4711?utm_source=mail&ref=feed")]);
    for link in [
        "https://jobs.example.com/view/4711",
        "http://www.jobs.example.com/view/4711/",
        "https://JOBS.example.com/view/4711?gclid=abc#apply",
        "https://jobs.example.com/view/4711?trk=public&utm_campaign=x",
    ] {
        assert_eq!(store.earlier(&job("Other title", "", "", link), None).unwrap(), ids, "{link}");
    }
    for link in ["https://jobs.example.com/view/4712", "https://jobs.example.com/view/4711?id=2", ""] {
        assert!(store.earlier(&job("Other title", "", "", link), None).unwrap().is_empty(), "{link}");
    }
}

#[test]
fn the_same_company_city_and_a_very_similar_title_match() {
    let (_dir, store, ids) = store_with(&[job("Senior Firmware Engineer (m/w/d)", "Northwind Robotics GmbH", "Berlin", "")]);
    for (title, company, city) in [
        ("Senior Firmware Engineer", "Northwind Robotics", "Berlin"),
        ("senior firmware engineer (m/f/d)", "northwind robotics gmbh", "berlin"),
        ("Senior Firmware-Engineer (w/m/d)", "Northwind Robotics AG", " Berlin "),
        ("Senior Firmware Enginer", "Northwind Robotics", "Berlin"),
    ] {
        assert_eq!(store.earlier(&job(title, company, city, ""), None).unwrap(), ids, "{title} / {company} / {city}");
    }
}

#[test]
fn near_misses_do_not_match() {
    let (_dir, store, _) = store_with(&[job("Senior Firmware Engineer (m/w/d)", "Northwind Robotics GmbH", "Berlin", "")]);
    for (title, company, city) in [
        ("Junior Firmware Engineer", "Northwind Robotics", "Berlin"),
        ("Senior Firmware Engineer", "Northwind Robotics", "Hamburg"),
        ("Senior Firmware Engineer", "Northwind Aerospace", "Berlin"),
        ("Senior Software Engineer", "Northwind Robotics", "Berlin"),
        ("Senior Firmware Engineer", "", "Berlin"),
    ] {
        assert!(store.earlier(&job(title, company, city, ""), None).unwrap().is_empty(), "{title} / {company} / {city}");
    }
}

#[test]
fn rejected_applications_are_included_and_the_newest_comes_first() {
    let (_dir, mut store, ids) = store_with(&[
        Fields { applied_date: "2026-03-01".into(), ..job("Tester", "Meridian Energy", "", "") },
        Fields { applied_date: "2026-10-14".into(), ..job("Tester (m/w/d)", "Meridian Energy", "", "") },
    ]);
    store.set_status(&ids[1], "rejected", "2026-11-02", "").unwrap();
    assert_eq!(store.earlier(&job("Tester", "Meridian Energy", "", ""), None).unwrap(), [ids[1].clone(), ids[0].clone()]);
}

#[test]
fn a_job_does_not_match_itself_when_edited() {
    let (_dir, store, ids) = store_with(&[job("Tester", "Meridian Energy", "", "https://example.com/a")]);
    assert!(store.earlier(&job("Tester", "Meridian Energy", "", "https://example.com/a"), Some(&ids[0])).unwrap().is_empty());
}
