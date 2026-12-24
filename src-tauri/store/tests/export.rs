mod common;
use common::*;
use std::fs;
use tempfile::tempdir;
use tracker_store::{Fields, Store};

fn store_in(dir: &tempfile::TempDir) -> Store {
    Store::open(&dir.path().join("Tracker Data"), outside(at(2026, 3, 5, 10, 0))).unwrap()
}

fn export(dir: &tempfile::TempDir, store: &Store) -> String {
    let file = dir.path().join("job-applications.csv");
    store.export_csv(&file).unwrap();
    fs::read_to_string(file).unwrap()
}

const HEAD: &str = "\u{feff}sep=;\nJob name;Company;Location;Status;Status date;Salary;Currency;Issued date;Applied date;Link;Resume;Cover letter;Job offer;Notes\n";

#[test]
fn the_export_has_the_old_apps_columns_in_the_order_applications_were_added() {
    let dir = tempdir().unwrap();
    let mut store = store_in(&dir);
    let first = store
        .create(Fields {
            job_title: "Optics Engineer (m/w/d)".into(),
            company: "Northwind; Robotics".into(),
            city: "München".into(),
            status: "interview_1".into(),
            status_date: "04.03.2026".into(),
            salary: "62.000,50".into(),
            currency: "eur".into(),
            offer_date: "01.02.2026".into(),
            applied_date: "03.02.2026".into(),
            link: "https://example.com/a".into(),
            notes: "Said \"soon\".\r\nCall again".into(),
            ..Default::default()
        })
        .unwrap();
    store.add_document(&first.id, "resume", &pdf(&dir, "Resume.pdf")).unwrap();
    store.add_document(&first.id, "cover_letter", &pdf(&dir, "Letter.pdf")).unwrap();
    store.add_document(&first.id, "certificate", &pdf(&dir, "Degree.pdf")).unwrap();
    // Added later but applied earlier: still the second row. No salary, so no currency.
    store.create(Fields { job_title: "Buyer".into(), applied_date: "01.01.2026".into(), currency: "CHF".into(), ..Default::default() }).unwrap();

    assert_eq!(
        export(&dir, &store),
        format!(
            "{HEAD}{}\n{}\n",
            "Optics Engineer (m/w/d);\"Northwind; Robotics\";München;Interview 1;2026-03-04;62000.5;EUR;2026-02-01;2026-02-03;https://example.com/a;Resume.pdf;Letter.pdf;;\"Said \"\"soon\"\". Call again\"",
            "Buyer;;;No answer;;;;;2026-01-01;;;;;",
        )
    );
}

#[test]
fn text_a_spreadsheet_would_run_as_a_formula_is_escaped() {
    let dir = tempdir().unwrap();
    let mut store = store_in(&dir);
    store
        .create(Fields {
            job_title: "=HYPERLINK(\"x\")".into(),
            company: "+49 Labs".into(),
            city: "-Ost".into(),
            notes: "@here".into(),
            applied_date: "01.01.2026".into(),
            ..Default::default()
        })
        .unwrap();

    let row = export(&dir, &store).lines().last().unwrap().to_string();

    assert_eq!(row, "\"'=HYPERLINK(\"\"x\"\")\";'+49 Labs;'-Ost;No answer;;;;;2026-01-01;;;;;'@here");
}

#[test]
fn the_export_cannot_be_written_into_the_tracker_data() {
    let dir = tempdir().unwrap();
    let store = store_in(&dir);
    let inside = dir.path().join("Tracker Data").join("tracker.db");
    let before = fs::read(&inside).unwrap();

    let refused = store.export_csv(&inside).unwrap_err().to_string();

    assert_eq!(refused, "Choose a folder outside Tracker Data");
    assert_eq!(fs::read(&inside).unwrap(), before);
}
