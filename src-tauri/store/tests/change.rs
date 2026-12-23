//! All names and files here are made up.
mod common;
use common::*;
use std::collections::BTreeMap;
use std::fs;
use std::os::windows::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use tempfile::{tempdir, TempDir};
use tracker_store::{How, Opened, Outside, Places, Store};

fn clock() -> Outside {
    outside(at(2026, 3, 5, 10, 0))
}

fn places(pc: &TempDir) -> Places {
    Places {
        settings_file: pc.path().join("AppData/settings.json"),
        suggested: pc.path().join("Documents/.Job Application"),
        sync_folders: vec![pc.path().join("OneDrive")],
    }
}

/// A folder in use: one application with a PDF, a backup, and files the user keeps there.
fn in_use(pc: &TempDir) -> (Places, PathBuf) {
    let places = places(pc);
    let folder = pc.path().join("Work");
    let mut store = places.choose(&folder, clock()).unwrap();
    let app = store.create(titled("Optics Engineer")).unwrap();
    store.add_document(&app.id, "resume", &pdf(pc, "Resume.pdf")).unwrap();
    drop(store);
    // A second start takes a backup.
    drop(places.open(clock()).unwrap());
    fs::create_dir_all(folder.join("Job/Northwind/[Berlin] Buyer")).unwrap();
    fs::write(folder.join("Job/Northwind/[Berlin] Buyer/notes.docx"), "my own notes").unwrap();
    fs::create_dir_all(folder.join("Job/Empty")).unwrap();
    (places, folder)
}

fn records(places: &Places) -> (PathBuf, Vec<String>) {
    let store: Store = match places.reopen(clock()).unwrap() {
        Opened::Ready(store) => store,
        other => panic!("expected the records, got {other:?}"),
    };
    let titles = store.list().unwrap().into_iter().map(|a| a.job_title).collect();
    (places.working_folder().unwrap(), titles)
}

/// Every file and folder under `folder`, with contents.
fn everything(folder: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    let mut found = BTreeMap::new();
    for entry in fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            found.insert(path.strip_prefix(folder).unwrap().to_path_buf(), Vec::new());
            for (below, contents) in everything(&path) {
                found.insert(path.strip_prefix(folder).unwrap().join(below), contents);
            }
        } else {
            found.insert(path.strip_prefix(folder).unwrap().to_path_buf(), fs::read(&path).unwrap());
        }
    }
    found
}

fn go(places: &Places, to: &Path, how: How) -> Result<tracker_store::ChangeReport, String> {
    places.change(to, how, clock(), &mut |_, _| true).map_err(|e| e.to_string())
}

#[test]
fn copying_takes_everything_and_leaves_the_old_folder_as_it_was() {
    let pc = tempdir().unwrap();
    let (places, old) = in_use(&pc);
    let before = everything(&old);
    let new = pc.path().join("Elsewhere");
    let preview = places.check_change(&new, How::Copy).unwrap();
    let mut seen = Vec::new();

    let report = places.change(&new, How::Copy, clock(), &mut |done, total| {
        seen.push((done, total));
        true
    });

    let report = report.unwrap();
    assert_eq!(everything(&old), before);
    assert_eq!(everything(&new), before);
    assert_eq!(records(&places), (new.clone(), vec!["Optics Engineer".to_string()]));
    let files = before.keys().filter(|p| old.join(p).is_file()).count();
    assert_eq!((report.copied, preview.files), (files, files));
    assert!(report.left.is_empty());
    assert_eq!(seen.first(), Some(&(0, files)));
    assert_eq!(seen.last(), Some(&(files, files)));
}

#[test]
fn a_destination_with_items_of_the_same_name_is_refused() {
    let pc = tempdir().unwrap();
    let (places, old) = in_use(&pc);
    let new = pc.path().join("Elsewhere");
    fs::create_dir_all(new.join("job")).unwrap();
    let before = everything(&new);

    let message = go(&places, &new, How::Copy).unwrap_err();

    assert_eq!(message, "This folder already has an item named Job. Nothing was changed. Choose an empty folder.");
    assert_eq!(places.check_change(&new, How::Copy).unwrap_err().to_string(), message);
    assert_eq!(everything(&new), before);
    assert_eq!(places.working_folder(), Some(old));
}

#[test]
fn the_current_folder_and_folders_inside_or_around_it_are_refused() {
    let pc = tempdir().unwrap();
    let (places, old) = in_use(&pc);
    let before = everything(&old);

    for how in [How::Copy, How::Fresh] {
        assert_eq!(go(&places, &old, how).unwrap_err(), "That is the folder you already use.");
        assert_eq!(go(&places, &old.join("Inside"), how).unwrap_err(), "Choose a folder outside your current folder.");
        assert_eq!(go(&places, &old.join("Job"), how).unwrap_err(), "Choose a folder outside your current folder.");
    }

    assert_eq!(everything(&old), before);
    assert_eq!(places.working_folder(), Some(old));
}

#[test]
fn a_file_that_cannot_be_read_keeps_the_old_folder_in_use() {
    let pc = tempdir().unwrap();
    let (places, old) = in_use(&pc);
    let new = pc.path().join("Elsewhere");
    // Open the way Word holds a document: nobody else may read it.
    let held = fs::OpenOptions::new().read(true).share_mode(0).open(old.join("Job/Northwind/[Berlin] Buyer/notes.docx")).unwrap();

    let message = go(&places, &new, How::Copy).unwrap_err();
    drop(held);

    assert!(message.starts_with("Job\\Northwind\\[Berlin] Buyer\\notes.docx could not be copied"), "{message}");
    assert!(!new.exists(), "the half copy is cleared away");
    assert_eq!(records(&places).0, old);
    // And it can simply be tried again.
    assert!(go(&places, &new, How::Copy).is_ok());
}

#[test]
fn stopping_keeps_the_old_folder_and_clears_away_the_copies() {
    let pc = tempdir().unwrap();
    let (places, old) = in_use(&pc);
    let before = everything(&old);
    let new = pc.path().join("Elsewhere");
    // A folder that was already there stays.
    fs::create_dir_all(&new).unwrap();

    let stopped = places.change(&new, How::Copy, clock(), &mut |done, _| done < 2);

    assert_eq!(stopped.unwrap_err().to_string(), "Stopped. Your current folder is still in use.");
    assert!(everything(&new).is_empty());
    assert_eq!(everything(&old), before);
    assert_eq!(places.working_folder(), Some(old));
}

#[test]
fn a_change_to_the_originals_during_the_copy_is_noticed() {
    let pc = tempdir().unwrap();
    let (places, old) = in_use(&pc);
    let new = pc.path().join("Elsewhere");

    let result = places.change(&new, How::Copy, clock(), &mut |done, total| {
        if done == total {
            fs::write(old.join("Job/late.txt"), "added while copying").unwrap();
        }
        true
    });

    assert_eq!(result.unwrap_err().to_string(), "Files changed while they were being copied. Try again.");
    assert!(!new.exists());
    assert_eq!(places.working_folder(), Some(old));
}

#[test]
fn links_are_not_followed_and_are_reported() {
    let pc = tempdir().unwrap();
    let (places, old) = in_use(&pc);
    let outside_folder = pc.path().join("Photos");
    fs::create_dir_all(&outside_folder).unwrap();
    fs::write(outside_folder.join("holiday.jpg"), "not ours").unwrap();
    let made = std::process::Command::new("cmd")
        .args(["/C", "mklink", "/J"])
        .arg(old.join("Job").join("shortcut"))
        .arg(&outside_folder)
        .output()
        .unwrap();
    assert!(made.status.success());
    let new = pc.path().join("Elsewhere");

    let report = go(&places, &new, How::Copy).unwrap();

    assert_eq!(report.left, ["Job\\shortcut is a link to another place, so it was not copied"]);
    assert!(!new.join("Job/shortcut").exists());
}

#[test]
fn starting_fresh_gives_an_empty_list_and_touches_nothing_old() {
    let pc = tempdir().unwrap();
    let (places, old) = in_use(&pc);
    let before = everything(&old);
    let new = pc.path().join("Elsewhere");

    let report = go(&places, &new, How::Fresh).unwrap();

    assert!(!report.found_existing);
    assert_eq!(report.working_folder, new);
    assert_eq!(records(&places), (new.clone(), vec![]));
    assert!(new.join("Job").is_dir());
    assert_eq!(everything(&old), before);
}

#[test]
fn starting_fresh_where_there_is_data_opens_it_and_says_so() {
    let pc = tempdir().unwrap();
    let (places, _) = in_use(&pc);
    let other = pc.path().join("Other");
    let mut store = places.choose(&other, clock()).unwrap();
    store.create(titled("Buyer")).unwrap();
    drop(store);
    places.choose(&pc.path().join("Work"), clock()).unwrap();

    let report = go(&places, &other, How::Fresh).unwrap();

    assert!(report.found_existing);
    assert_eq!(records(&places), (other, vec!["Buyer".to_string()]));
}

#[test]
fn a_folder_around_the_current_one_is_refused() {
    let pc = tempdir().unwrap();
    let places = places(&pc);
    // The suggested folder is used as it is, even with another working folder inside it.
    let inner = places.suggested.join("Inner");
    drop(places.choose(&inner, clock()).unwrap());

    for how in [How::Copy, How::Fresh] {
        let message = go(&places, &places.suggested, how).unwrap_err();
        assert_eq!(message, "Choose a folder that does not contain your current folder.");
    }
}

#[test]
fn stopping_at_the_last_moment_still_keeps_the_old_folder() {
    let pc = tempdir().unwrap();
    let (places, old) = in_use(&pc);
    let new = pc.path().join("Elsewhere");
    let mut all_done = 0;

    // Stop is pressed after the last file, while the old folder is being looked over.
    let stopped = places.change(&new, How::Copy, clock(), &mut |done, total| {
        all_done += usize::from(done == total);
        all_done < 2
    });

    assert_eq!(stopped.unwrap_err().to_string(), "Stopped. Your current folder is still in use.");
    assert!(!new.exists());
    assert_eq!(places.working_folder(), Some(old));
}

#[test]
fn starting_fresh_does_not_need_to_read_the_old_files() {
    let pc = tempdir().unwrap();
    let (places, old) = in_use(&pc);
    // A folder another program keeps to itself; 0x02000000 lets a folder be opened.
    let held = fs::OpenOptions::new().read(true).share_mode(0).custom_flags(0x0200_0000).open(old.join("Job/Empty")).unwrap();

    assert!(go(&places, &pc.path().join("Copy"), How::Copy).is_err());
    let report = go(&places, &pc.path().join("Elsewhere"), How::Fresh);
    drop(held);

    assert!(report.is_ok(), "{report:?}");
}

#[test]
fn only_the_files_actually_copied_are_counted() {
    let pc = tempdir().unwrap();
    let (places, old) = in_use(&pc);
    fs::write(old.join("desktop.ini"), "old").unwrap();
    let new = pc.path().join("Elsewhere");
    fs::create_dir_all(&new).unwrap();
    fs::write(new.join("desktop.ini"), "theirs").unwrap();
    let files = everything(&old).keys().filter(|p| old.join(p).is_file()).count();

    let report = go(&places, &new, How::Copy).unwrap();

    assert_eq!(report.copied, files - 1);
    assert_eq!(fs::read_to_string(new.join("desktop.ini")).unwrap(), "theirs");
}
