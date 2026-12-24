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

/// A cell as the export writes it: quoted when it holds a separator.
fn cell(text: &str) -> String {
    if text.contains(';') { format!("\"{text}\"") } else { text.to_string() }
}

const HEAD: &str = "\u{feff}sep=;\nJob name;Company;Location;Status;Status date;Salary;Currency;Issued date;Applied date;Link;Folder;Notes\n";

#[test]
fn the_export_has_one_row_per_job_with_its_folder_in_the_order_they_were_added() {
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
    // Files attached in the app before folders are not columns any more.
    old_attached(&dir.path().join("Tracker Data"), &first.id, "resume", "Resume.pdf");
    // Added later but applied earlier: still the second row. No salary, so no currency.
    let second = store.create(Fields { job_title: "Buyer".into(), applied_date: "01.01.2026".into(), currency: "CHF".into(), ..rest() }).unwrap();
    // An older job saved before every job had a folder: the column stays empty.
    without_folder(&dir, &second.id);
    let folder = dir.path().join(first.folder.unwrap().replace('/', "\\")).display().to_string();

    assert_eq!(
        export(&dir, &store),
        format!(
            "{HEAD}{}\n{}\n",
            format!(
                "Optics Engineer (m/w/d);\"Northwind; Robotics\";München;Interview 1;2026-03-04;62000.5;EUR;2026-02-01;2026-02-03;https://example.com/a;{};\"Said \"\"soon\"\". Call again\"",
                cell(&folder)
            ),
            "Buyer;Northwind Robotics;;No answer;;;;;2026-01-01;;;",
        )
    );
}

#[test]
fn text_a_spreadsheet_would_run_as_a_formula_is_escaped() {
    let dir = tempdir().unwrap();
    let mut store = store_in(&dir);
    let app = store
        .create(Fields {
            job_title: "=HYPERLINK(\"x\")".into(),
            company: "+49 Labs".into(),
            city: "-Ost".into(),
            notes: "@here".into(),
            applied_date: "01.01.2026".into(),
            ..Default::default()
        })
        .unwrap();
    // Without a folder, so the row is only the typed text.
    without_folder(&dir, &app.id);

    let row = export(&dir, &store).lines().last().unwrap().to_string();

    assert_eq!(row, "\"'=HYPERLINK(\"\"x\"\")\";'+49 Labs;'-Ost;No answer;;;;;2026-01-01;;;'@here");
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
