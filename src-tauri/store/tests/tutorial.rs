//! The tutorial is offered on the first use of the app only, until it is skipped or finished.

use std::fs;

use tempfile::{tempdir, TempDir};
use tracker_store::{Places, Sidebar};

fn places(pc: &TempDir) -> Places {
    Places {
        settings_file: pc.path().join("settings.json"),
        suggested: pc.path().join("Documents").join("Applications"),
        sync_folders: Vec::new(),
    }
}

#[test]
fn a_first_use_offers_the_tutorial_until_it_is_done_with() {
    let pc = tempdir().unwrap();
    let app = places(&pc);

    app.mark_first_use();
    assert!(app.tutorial_due());

    // Closed halfway, after other things were remembered: the next start offers it again.
    app.set_sidebar(Sidebar { width: 300, hidden: false }).unwrap();
    app.mark_first_use();
    assert!(app.tutorial_due());

    app.tutorial_done().unwrap();
    assert!(!app.tutorial_due());
    app.mark_first_use();
    assert!(!app.tutorial_due());
    assert_eq!(app.sidebar().width, 300);
}

#[test]
fn an_update_never_offers_it() {
    let pc = tempdir().unwrap();
    let app = places(&pc);
    // What version 1.0.0 left behind.
    fs::write(&app.settings_file, r#"{"working_folder":null,"theme":"dark","window":null,"sidebar":null,"ticks":[]}"#).unwrap();

    app.mark_first_use();

    assert!(!app.tutorial_due());
    assert_eq!(app.theme(), "dark");
}

#[test]
fn a_settings_file_that_cannot_be_read_is_left_alone() {
    let pc = tempdir().unwrap();
    let app = places(&pc);
    fs::write(&app.settings_file, "not settings").unwrap();

    app.mark_first_use();

    assert!(!app.tutorial_due());
    assert!(app.tutorial_done().is_err());
    assert_eq!(fs::read_to_string(&app.settings_file).unwrap(), "not settings");
}
