//! How long answers take: applied to an interview, applied to a rejection without an
//! interview, and the last interview to a rejection. Counted in calendar days.
mod common;
use common::*;
use tempfile::tempdir;
use tracker_store::{Fields, Overview, Store};

/// Wednesday 16 December 2026 in Germany.
fn wednesday() -> chrono::DateTime<chrono::Utc> {
    at(2026, 12, 16, 10, 0)
}

fn applied(store: &mut Store, title: &str, date: &str) -> String {
    store.create(Fields { job_title: title.into(), applied_date: date.into(), ..Default::default() }).unwrap().id
}

/// Each answer time as "from > to", its median and the titles counted in it.
fn answers(store: &Store, overview: &Overview) -> Vec<(String, Option<f64>, Vec<String>)> {
    let apps = store.list().unwrap();
    let title = |id: &String| apps.iter().find(|app| &app.id == id).unwrap().job_title.clone();
    overview
        .answers
        .iter()
        .map(|answer| {
            let mut titles: Vec<String> = answer.ids.iter().map(title).collect();
            titles.sort();
            (format!("{} > {}", answer.from, answer.to), answer.median, titles)
        })
        .collect()
}

fn titles(names: &[&str]) -> Vec<String> {
    names.iter().map(|name| name.to_string()).collect()
}

#[test]
fn answer_times_are_medians_in_calendar_days() {
    let dir = tempdir().unwrap();
    let mut store = open(&dir, wednesday());
    for (title, rejected) in [("Four days", "2026-11-05"), ("Ten days", "2026-11-11"), ("Twenty days", "2026-11-21")] {
        let id = applied(&mut store, title, "2026-11-01");
        store.set_status(&id, "rejected", rejected, "").unwrap();
    }
    let talked = applied(&mut store, "Talked twice", "2026-11-01");
    store.set_status(&talked, "interview_1", "2026-11-08", "").unwrap();
    store.set_status(&talked, "interview_2", "2026-11-15", "").unwrap();
    store.set_status(&talked, "rejected", "2026-11-25", "").unwrap();
    let talking = applied(&mut store, "Talking", "2026-11-01");
    store.set_status(&talking, "interview_1", "2026-11-04", "").unwrap();
    applied(&mut store, "Waiting", "2026-12-01");

    let overview = store.overview("all").unwrap();
    assert_eq!(
        answers(&store, &overview),
        vec![
            ("applied > interview".into(), Some(5.0), titles(&["Talked twice", "Talking"])),
            ("applied > rejected".into(), Some(10.0), titles(&["Four days", "Ten days", "Twenty days"])),
            ("interview > rejected".into(), Some(10.0), titles(&["Talked twice"])),
        ]
    );
}

#[test]
fn without_answers_there_is_no_median() {
    let dir = tempdir().unwrap();
    let mut store = open(&dir, wednesday());
    applied(&mut store, "Waiting", "2026-12-01");
    let undated = store.create(titled("No applied date")).unwrap().id;
    store.set_status(&undated, "rejected", "2026-12-10", "").unwrap();

    let overview = store.overview("all").unwrap();
    assert!(overview.answers.iter().all(|answer| answer.median.is_none() && answer.ids.is_empty()));
}

#[test]
fn answer_times_follow_the_chosen_period() {
    let dir = tempdir().unwrap();
    let mut store = open(&dir, wednesday());
    let old = applied(&mut store, "Old", "2026-06-01");
    store.set_status(&old, "rejected", "2026-06-30", "").unwrap();
    let recent = applied(&mut store, "Recent", "2026-12-01");
    store.set_status(&recent, "rejected", "2026-12-03", "").unwrap();

    let overview = store.overview("30").unwrap();
    assert_eq!(answers(&store, &overview)[1], ("applied > rejected".into(), Some(2.0), titles(&["Recent"])));
}
