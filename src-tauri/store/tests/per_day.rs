mod common;
use common::*;
use tempfile::tempdir;
use tracker_store::{Fields, Outlier, PerDay, Store};

fn applied(store: &mut Store, date: &str) {
    store.create(Fields { job_title: "Tester".into(), applied_date: date.into(), ..Default::default() }).unwrap();
}

/// Wednesday 16 December 2026 in Germany.
fn wednesday() -> chrono::DateTime<chrono::Utc> {
    at(2026, 12, 16, 10, 0)
}

fn per_day(store: &Store, period: &str) -> PerDay {
    store.overview(period).unwrap().per_day
}

#[test]
fn with_no_applications_there_are_no_business_days_to_show() {
    let dir = tempdir().unwrap();
    let box_plot = per_day(&open(&dir, wednesday()), "all");
    assert_eq!((box_plot.business_days, box_plot.busiest), (0, 0));
}

#[test]
fn one_business_day_so_far_is_its_own_box() {
    let dir = tempdir().unwrap();
    let mut store = open(&dir, wednesday());
    applied(&mut store, "2026-12-16");
    let box_plot = per_day(&store, "all");
    assert_eq!((box_plot.business_days, box_plot.with_none), (1, 0));
    assert_eq!((box_plot.low, box_plot.median, box_plot.high), (1.0, 1.0, 1.0));
    assert_eq!((box_plot.whisker_low, box_plot.whisker_high), (1, 1));
    assert!(box_plot.outliers.is_empty());
}

#[test]
fn the_box_is_the_middle_half_and_the_whiskers_reach_one_and_a_half_boxes() {
    let dir = tempdir().unwrap();
    let mut store = open(&dir, wednesday());
    // Tuesday 8 to Wednesday 16 December: 1, 1, 2, 3, then Monday 6, then two days with none.
    for (date, n) in [("2026-12-08", 1), ("2026-12-09", 1), ("2026-12-10", 2), ("2026-12-11", 3), ("2026-12-14", 6)] {
        for _ in 0..n {
            applied(&mut store, date);
        }
    }
    let box_plot = per_day(&store, "all");
    // Sorted: 0 0 1 1 2 3 6. The box is 0.5 to 2.5, so the whiskers may reach 5.5.
    assert_eq!((box_plot.business_days, box_plot.with_none), (7, 2));
    assert_eq!((box_plot.low, box_plot.median, box_plot.high), (0.5, 1.0, 2.5));
    assert_eq!((box_plot.whisker_low, box_plot.whisker_high), (0, 3));
    assert_eq!(box_plot.outliers, [Outlier { count: 6, days: 1 }]);
    assert_eq!(box_plot.busiest, 6);
}

#[test]
fn mostly_days_with_none_puts_the_box_at_zero_and_the_rest_as_dots() {
    let dir = tempdir().unwrap();
    let mut store = open(&dir, wednesday());
    // From Monday 16 November: 23 business days, three of them with applications.
    applied(&mut store, "2026-11-16");
    applied(&mut store, "2026-11-25");
    applied(&mut store, "2026-12-02");
    applied(&mut store, "2026-12-02");
    let box_plot = per_day(&store, "all");
    assert_eq!((box_plot.business_days, box_plot.with_none), (23, 20));
    assert_eq!((box_plot.low, box_plot.median, box_plot.high), (0.0, 0.0, 0.0));
    assert_eq!((box_plot.whisker_low, box_plot.whisker_high), (0, 0));
    assert_eq!(box_plot.outliers, [Outlier { count: 1, days: 2 }, Outlier { count: 2, days: 1 }]);
}

#[test]
fn weekend_applications_are_counted_beside_the_box() {
    let dir = tempdir().unwrap();
    let mut store = open(&dir, wednesday());
    applied(&mut store, "2026-12-14");
    applied(&mut store, "2026-12-12");
    applied(&mut store, "2026-12-13");
    let box_plot = per_day(&store, "all");
    // The range starts on Saturday the 12th; its business days are Monday to Wednesday.
    assert_eq!((box_plot.business_days, box_plot.weekend), (3, 2));
    assert_eq!(box_plot.median, 0.0);
}

#[test]
fn a_period_starts_the_box_at_its_first_day_and_keeps_one_scale() {
    let dir = tempdir().unwrap();
    let mut store = open(&dir, wednesday());
    for _ in 0..5 {
        applied(&mut store, "2026-06-01");
    }
    applied(&mut store, "2026-12-15");
    let all = per_day(&store, "all");
    let month = per_day(&store, "30");
    // 30 days back from Wednesday 16 December is Monday 16 November.
    assert_eq!(month.business_days, 23);
    assert_eq!(month.outliers, [Outlier { count: 1, days: 1 }]);
    assert_eq!((month.busiest, all.busiest), (5, 5));
    assert!(all.business_days > 100);
}

#[test]
fn a_clock_change_does_not_add_or_lose_a_day() {
    let dir = tempdir().unwrap();
    // Monday 26 October 2026, 00:30 in Germany, the night after summer time ended.
    let mut store = open(&dir, at(2026, 10, 25, 23, 30));
    applied(&mut store, "2026-10-23");
    applied(&mut store, "2026-10-26");
    let box_plot = per_day(&store, "all");
    assert_eq!((box_plot.business_days, box_plot.with_none, box_plot.weekend), (2, 0, 0));
    assert_eq!(box_plot.median, 1.0);
}
