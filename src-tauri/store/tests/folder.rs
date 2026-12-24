mod common;
use common::*;
use std::fs;
use tempfile::{tempdir, TempDir};
use tracker_store::{Opened, Places, Store};

/// A pretend PC: its own settings file, Documents folder and OneDrive folder.
fn places(pc: &TempDir) -> Places {
    Places {
        settings_file: pc.path().join("AppData/settings.json"),
        suggested: pc.path().join("Documents/.Job Application"),
        sync_folders: vec![pc.path().join("OneDrive")],
    }
}

fn clock() -> tracker_store::Outside {
    outside(at(2026, 3, 5, 10, 0))
}

fn ready(places: &Places) -> Store {
    match places.open(clock()).unwrap() {
        Opened::Ready(store) => store,
        other => panic!("expected the records, got {other:?}"),
    }
}

#[test]
fn a_first_start_asks_for_a_folder() {
    let pc = tempdir().unwrap();

    assert!(matches!(places(&pc).open(clock()).unwrap(), Opened::ChooseFolder));
}

#[test]
fn a_chosen_folder_gets_the_structure_and_is_remembered() {
    let pc = tempdir().unwrap();
    let places = places(&pc);
    let folder = pc.path().join("Work");

    places.choose(&folder, clock()).unwrap().create(titled("Optics Engineer")).unwrap();

    assert!(folder.join("Tracker Data").is_dir());
    assert!(folder.join("Job").is_dir());
    assert_eq!(ready(&places).list().unwrap()[0].job_title, "Optics Engineer");
}

#[test]
fn a_folder_with_other_things_gets_its_own_subfolder() {
    let pc = tempdir().unwrap();
    let places = places(&pc);
    let picked = pc.path().join("Personal");
    fs::create_dir_all(picked.join("Holiday photos")).unwrap();

    let preview = places.preview(&picked).unwrap();
    assert_eq!(preview.working_folder, picked.join("Job Application"));
    assert!(preview.subfolder);

    places.choose(&picked, clock()).unwrap();
    assert!(picked.join("Job Application/Tracker Data").is_dir());
    assert!(!picked.join("Tracker Data").exists());
}

#[test]
fn a_folder_holding_only_job_and_templates_and_the_suggested_folder_are_used_as_they_are() {
    let pc = tempdir().unwrap();
    let places = places(&pc);
    let jobs_only = pc.path().join("Career");
    fs::create_dir_all(jobs_only.join("Job")).unwrap();
    fs::create_dir_all(jobs_only.join("Templates/Resume")).unwrap();
    fs::write(jobs_only.join("desktop.ini"), "").unwrap();
    fs::create_dir_all(places.suggested.join("Old papers")).unwrap();

    assert_eq!(places.preview(&jobs_only).unwrap().working_folder, jobs_only);
    assert_eq!(places.preview(&places.suggested).unwrap().working_folder, places.suggested);
}

#[test]
fn existing_records_in_a_chosen_folder_are_reported_and_reused() {
    let pc = tempdir().unwrap();
    let places = places(&pc);
    let folder = pc.path().join("Work");
    let mut store = places.choose(&folder, clock()).unwrap();
    store.create(titled("Optics Engineer")).unwrap();
    store.create(titled("Acoustics Analyst")).unwrap();
    drop(store);
    // The setting is lost; the records are not.
    fs::remove_file(&places.settings_file).unwrap();

    assert!(matches!(places.open(clock()).unwrap(), Opened::ChooseFolder));
    let found = places.preview(&folder).unwrap().existing.expect("records found");
    assert_eq!(found.applications, Some(2));
    assert_eq!(found.last_changed.as_deref(), Some("2026-03-05"));
    assert_eq!(places.choose(&folder, clock()).unwrap().list().unwrap().len(), 2);
}

#[test]
fn a_synced_folder_is_named_and_can_still_be_used() {
    let pc = tempdir().unwrap();
    let places = places(&pc);
    let synced = pc.path().join("OneDrive/Job Application");
    let plain = pc.path().join("OneDrive notes");

    assert_eq!(places.preview(&synced).unwrap().synced_by.as_deref(), Some("OneDrive"));
    assert_eq!(places.preview(&plain).unwrap().synced_by, None);
    places.choose(&synced, clock()).unwrap();
}

#[test]
fn a_missing_working_folder_is_reported_and_no_empty_list_is_made() {
    let pc = tempdir().unwrap();
    let places = places(&pc);
    let folder = pc.path().join("Work");
    places.choose(&folder, clock()).unwrap();
    fs::rename(&folder, pc.path().join("Work renamed")).unwrap();

    let opened = places.open(clock()).unwrap();

    assert!(matches!(opened, Opened::Missing(ref missing) if *missing == folder), "{opened:?}");
    assert!(!folder.exists());
}

#[test]
fn a_folder_whose_database_is_gone_counts_as_missing() {
    let pc = tempdir().unwrap();
    let places = places(&pc);
    let folder = pc.path().join("Work");
    places.choose(&folder, clock()).unwrap();
    fs::remove_dir_all(folder.join("Tracker Data")).unwrap();

    assert!(matches!(places.open(clock()).unwrap(), Opened::Missing(_)));
    assert!(!folder.join("Tracker Data").exists());
}

#[test]
fn nothing_is_ever_created_inside_the_job_folder() {
    let pc = tempdir().unwrap();
    let places = places(&pc);
    let folder = pc.path().join("Work");
    places.choose(&folder, clock()).unwrap();
    let company = folder.join("Job/Northwind");
    fs::create_dir_all(&company).unwrap();

    for picked in [folder.join("Job"), company.clone()] {
        let refused = places.choose(&picked, clock()).unwrap_err();
        assert_eq!(refused.to_string(), "Job holds your job folders. Choose the folder that contains it.");
    }
    assert_eq!(fs::read_dir(&company).unwrap().count(), 0);
    assert_eq!(fs::read_dir(folder.join("Job")).unwrap().count(), 1);
}

#[test]
fn the_last_change_is_dated_in_german_time() {
    let pc = tempdir().unwrap();
    let places = places(&pc);
    let folder = pc.path().join("Work");
    // 23:30 UTC on 5 March is already 6 March in Berlin.
    let late = outside(at(2026, 3, 5, 23, 30));
    places.choose(&folder, late).unwrap().create(titled("Optics Engineer")).unwrap();

    let found = places.preview(&folder).unwrap().existing.unwrap();

    assert_eq!(found.last_changed.as_deref(), Some("2026-03-06"));
}

#[test]
fn picking_the_records_folder_itself_means_the_folder_around_it() {
    let pc = tempdir().unwrap();
    let places = places(&pc);
    let folder = pc.path().join("Work");
    places.choose(&folder, clock()).unwrap().create(titled("Optics Engineer")).unwrap();

    let preview = places.preview(&folder.join("Tracker Data")).unwrap();

    assert_eq!(preview.working_folder, folder);
    assert_eq!(places.choose(&folder.join("Tracker Data"), clock()).unwrap().list().unwrap().len(), 1);
    assert!(!folder.join("Tracker Data").join("Tracker Data").exists());
}

#[test]
fn an_emptied_database_is_not_opened_as_an_empty_list() {
    let pc = tempdir().unwrap();
    let places = places(&pc);
    let folder = pc.path().join("Work");
    places.choose(&folder, clock()).unwrap();
    fs::write(folder.join("Tracker Data/tracker.db"), "").unwrap();

    assert!(matches!(places.open(clock()).unwrap(), Opened::Missing(_)));
}

#[test]
fn the_theme_follows_windows_until_another_is_chosen_and_survives_a_restart() {
    let pc = tempdir().unwrap();
    assert_eq!(places(&pc).theme(), "system");

    // It can be chosen before there is any folder, and choosing one keeps it.
    places(&pc).set_theme("dark").unwrap();
    assert!(matches!(places(&pc).open(clock()).unwrap(), Opened::ChooseFolder));
    places(&pc).choose(&pc.path().join("Work"), clock()).unwrap();
    assert_eq!(places(&pc).theme(), "dark");

    // And changing it keeps the folder.
    places(&pc).set_theme("light").unwrap();
    assert_eq!(places(&pc).theme(), "light");
    assert_eq!(places(&pc).working_folder(), Some(pc.path().join("Work")));
}

#[test]
fn an_unknown_theme_is_refused_and_one_in_the_file_loses_nothing() {
    let pc = tempdir().unwrap();
    let places = places(&pc);
    places.choose(&pc.path().join("Work"), clock()).unwrap();

    assert_eq!(places.set_theme("neon").unwrap_err().to_string(), "Unknown theme");

    let text = fs::read_to_string(&places.settings_file).unwrap().replace(r#""theme": """#, r#""theme": "neon""#);
    assert!(text.contains("neon"));
    fs::write(&places.settings_file, text).unwrap();
    assert_eq!(places.theme(), "system");
    assert_eq!(places.working_folder(), Some(pc.path().join("Work")));
}

#[test]
fn a_theme_change_never_overwrites_a_settings_file_it_cannot_read() {
    let pc = tempdir().unwrap();
    let places = places(&pc);
    places.choose(&pc.path().join("Work"), clock()).unwrap();
    let broken = fs::read_to_string(&places.settings_file).unwrap().replace('}', "");
    fs::write(&places.settings_file, &broken).unwrap();

    assert!(places.set_theme("dark").is_err());
    assert_eq!(fs::read_to_string(&places.settings_file).unwrap(), broken);
}
