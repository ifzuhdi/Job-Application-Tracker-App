mod common;
use common::*;
use tempfile::{tempdir, TempDir};
use tracker_store::{Fields, Query, Store};

#[allow(clippy::too_many_arguments)]
fn add(store: &mut Store, title: &str, company: &str, city: &str, status: &str, applied: &str, salary: &str, notes: &str) {
    store
        .create(Fields {
            job_title: title.into(),
            company: company.into(),
            city: city.into(),
            status: status.into(),
            applied_date: applied.into(),
            salary: salary.into(),
            notes: notes.into(),
            profile: "Zeppelin".into(),
            ..Default::default()
        })
        .unwrap();
}

fn filled() -> (TempDir, Store) {
    let dir = tempdir().unwrap();
    let mut s = open(&dir, at(2026, 3, 5, 10, 0));
    add(&mut s, "Optics Engineer", "Ähre Labs", "Berlin", "no_answer", "01.02.2026", "60000", "");
    add(&mut s, "Test Engineer", "Zander GmbH", "München", "interview_2", "03.02.2026", "", "Ask for Herr Öz");
    add(&mut s, "Data Analyst", "Brook AG", "Hamburg", "rejected", "02.02.2026", "52000", "");
    add(&mut s, "Architect", "Brook AG", "Bremen", "accepted", "", "70000", "");
    add(&mut s, "Buyer", "cedar", "Köln", "interview_1", "03.02.2026", "", "");
    // A new application is dated today, so the date is cleared afterwards.
    let id = s.list().unwrap().into_iter().find(|a| a.job_title == "Architect").unwrap().id;
    let cleared = Fields { job_title: "Architect".into(), company: "Brook AG".into(), city: "Bremen".into(), salary: "70000".into(), status_date: "05.03.2026".into(), ..Default::default() };
    s.update(&id, cleared).unwrap();
    (dir, s)
}

fn titles(store: &Store, search: &str, status: &str, sort: &str) -> Vec<String> {
    let found = store.find(&Query { search: search.into(), status: status.into(), sort: sort.into() }).unwrap();
    let apps = store.list().unwrap();
    found.ids.iter().map(|id| apps.iter().find(|a| &a.id == id).unwrap().job_title.clone()).collect()
}

#[test]
fn the_counters_count_everything_whatever_is_being_searched() {
    let (_dir, store) = filled();

    let counts = store.find(&Query { search: "optics".into(), status: "accepted".into(), ..Default::default() }).unwrap().counts;

    assert_eq!((counts.total, counts.waiting, counts.interviews, counts.accepted, counts.rejected), (5, 1, 2, 1, 1));
}

#[test]
fn search_covers_title_company_city_and_notes_without_regard_to_case() {
    let (_dir, store) = filled();

    assert_eq!(titles(&store, "  ENGINEER ", "", ""), ["Test Engineer", "Optics Engineer"]);
    assert_eq!(titles(&store, "ähre", "", ""), ["Optics Engineer"]);
    assert_eq!(titles(&store, "MÜNCHEN", "", ""), ["Test Engineer"]);
    assert_eq!(titles(&store, "herr öz", "", ""), ["Test Engineer"]);
    // The posting's text is not searched.
    assert!(titles(&store, "zeppelin", "", "").is_empty());
}

#[test]
fn one_status_or_all_interviews_can_be_shown_alone() {
    let (_dir, store) = filled();

    assert_eq!(titles(&store, "", "rejected", ""), ["Data Analyst"]);
    assert_eq!(titles(&store, "", "interview_1", ""), ["Buyer"]);
    assert_eq!(titles(&store, "", "interviews", ""), ["Buyer", "Test Engineer"]);
    assert_eq!(titles(&store, "engineer", "no_answer", ""), ["Optics Engineer"]);
}

#[test]
fn the_sort_orders_are_those_of_the_old_app() {
    let (_dir, store) = filled();
    for (sort, expected) in [
        // newest applied, then company; no date goes last
        ("applied_desc", ["Buyer", "Test Engineer", "Data Analyst", "Optics Engineer", "Architect"]),
        ("applied_asc", ["Architect", "Optics Engineer", "Data Analyst", "Buyer", "Test Engineer"]),
        // Ä sorts with A, and small letters with capitals
        ("company_asc", ["Optics Engineer", "Architect", "Data Analyst", "Buyer", "Test Engineer"]),
        ("job_asc", ["Architect", "Buyer", "Data Analyst", "Optics Engineer", "Test Engineer"]),
        ("status_asc", ["Architect", "Test Engineer", "Buyer", "Optics Engineer", "Data Analyst"]),
        ("salary_desc", ["Architect", "Optics Engineer", "Data Analyst", "Test Engineer", "Buyer"]),
        ("anything else", ["Buyer", "Test Engineer", "Data Analyst", "Optics Engineer", "Architect"]),
    ] {
        let found = titles(&store, "", "", sort);
        if sort == "salary_desc" {
            // the two without a salary may come in either order
            assert_eq!(found[..3], expected[..3], "{sort}");
        } else {
            assert_eq!(found, expected, "{sort}");
        }
    }
}

#[test]
fn recently_updated_comes_first_when_sorting_by_update() {
    let (dir, store) = filled();
    let oldest = store.list().unwrap().into_iter().find(|a| a.job_title == "Data Analyst").unwrap();
    drop(store);
    let mut later = open(&dir, at(2026, 3, 6, 10, 0));
    later.set_status(&oldest.id, "interview_1", "", "").unwrap();

    assert_eq!(titles(&later, "", "", "updated_desc")[0], "Data Analyst");
}

#[test]
fn accented_names_sort_with_their_letter() {
    let dir = tempdir().unwrap();
    let mut store = open(&dir, at(2026, 3, 5, 10, 0));
    for company in ["Zeta", "Østberg", "Èra", "Łuna", "Çelik"] {
        add(&mut store, company, company, "", "", "", "", "");
    }

    assert_eq!(titles(&store, "", "", "company_asc"), ["Çelik", "Èra", "Łuna", "Østberg", "Zeta"]);
}
