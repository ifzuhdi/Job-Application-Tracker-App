mod common;
use common::*;
use std::fs;
use tempfile::{tempdir, TempDir};
use tracker_store::{Area, Places, Sidebar, WindowPlace};

fn places(pc: &TempDir) -> Places {
    Places {
        settings_file: pc.path().join("AppData/settings.json"),
        suggested: pc.path().join("Documents/.Job Application"),
        sync_folders: Vec::new(),
    }
}

/// A 1920 × 1080 screen with a 48 px taskbar, and a second one to its right.
const MAIN: Area = Area { x: 0, y: 0, width: 1920, height: 1032 };
const RIGHT: Area = Area { x: 1920, y: 0, width: 2560, height: 1392 };

#[test]
fn the_first_start_takes_about_four_fifths_of_the_main_screen_centred() {
    let pc = tempdir().unwrap();
    let place = places(&pc).window_place(&[MAIN, RIGHT]);
    assert_eq!(place, WindowPlace { x: 192, y: 103, width: 1536, height: 826, maximized: false });
}

#[test]
fn the_window_comes_back_where_it_was_left() {
    let pc = tempdir().unwrap();
    let left = WindowPlace { x: 2100, y: 80, width: 1400, height: 900, maximized: true };
    places(&pc).remember_window(left).unwrap();
    assert_eq!(places(&pc).window_place(&[MAIN, RIGHT]), left);
}

#[test]
fn a_window_left_on_a_screen_that_is_gone_opens_on_the_main_screen() {
    let pc = tempdir().unwrap();
    places(&pc).remember_window(WindowPlace { x: 2100, y: 80, width: 1400, height: 900, maximized: false }).unwrap();
    let place = places(&pc).window_place(&[MAIN]);
    assert_eq!((place.x, place.y, place.width, place.height), (192, 103, 1536, 826));

    // Only a sliver of the title bar showing counts as gone too.
    places(&pc).remember_window(WindowPlace { x: 1880, y: 80, width: 1400, height: 900, maximized: false }).unwrap();
    assert_eq!(places(&pc).window_place(&[MAIN]).x, 192);
    // A title bar above the top of every screen cannot be grabbed.
    places(&pc).remember_window(WindowPlace { x: 100, y: -200, width: 1400, height: 900, maximized: false }).unwrap();
    assert_eq!(places(&pc).window_place(&[MAIN]).x, 192);
}

#[test]
fn with_no_screen_reported_the_window_keeps_a_usable_size() {
    let pc = tempdir().unwrap();
    let place = places(&pc).window_place(&[]);
    assert_eq!((place.width, place.height), (1280, 850));
}

#[test]
fn the_sidebar_is_320_wide_and_shown_until_changed_and_survives_a_restart() {
    let pc = tempdir().unwrap();
    assert_eq!(places(&pc).sidebar(), Sidebar { width: 320, hidden: false });

    places(&pc).set_sidebar(Sidebar { width: 380, hidden: true }).unwrap();
    assert_eq!(places(&pc).sidebar(), Sidebar { width: 380, hidden: true });
}

#[test]
fn the_sidebar_stays_between_240_and_420() {
    let pc = tempdir().unwrap();
    places(&pc).set_sidebar(Sidebar { width: 100, hidden: false }).unwrap();
    assert_eq!(places(&pc).sidebar().width, 240);
    places(&pc).set_sidebar(Sidebar { width: 900, hidden: false }).unwrap();
    assert_eq!(places(&pc).sidebar().width, 420);

    // A width written into the file by hand is held to the same limits.
    let text = fs::read_to_string(&places(&pc).settings_file).unwrap().replace("420", "5");
    fs::write(&places(&pc).settings_file, text).unwrap();
    assert_eq!(places(&pc).sidebar().width, 240);
}

#[test]
fn window_and_sidebar_keep_the_folder_and_theme_and_the_other_way_round() {
    let pc = tempdir().unwrap();
    let places = places(&pc);
    places.choose(&pc.path().join("Work"), outside(at(2026, 3, 5, 10, 0))).unwrap();
    places.set_theme("dark").unwrap();
    let left = WindowPlace { x: 10, y: 20, width: 1000, height: 700, maximized: false };
    places.remember_window(left).unwrap();
    places.set_sidebar(Sidebar { width: 300, hidden: true }).unwrap();
    places.set_theme("light").unwrap();

    assert_eq!(places.working_folder(), Some(pc.path().join("Work")));
    assert_eq!(places.theme(), "light");
    assert_eq!(places.window_place(&[MAIN]), left);
    assert_eq!(places.sidebar(), Sidebar { width: 300, hidden: true });
}

#[test]
fn a_settings_file_that_cannot_be_read_is_never_overwritten() {
    let pc = tempdir().unwrap();
    let places = places(&pc);
    places.choose(&pc.path().join("Work"), outside(at(2026, 3, 5, 10, 0))).unwrap();
    let broken = fs::read_to_string(&places.settings_file).unwrap().replace('}', "");
    fs::write(&places.settings_file, &broken).unwrap();

    assert!(places.remember_window(WindowPlace { x: 0, y: 0, width: 900, height: 600, maximized: false }).is_err());
    assert!(places.set_sidebar(Sidebar { width: 300, hidden: false }).is_err());
    assert_eq!(fs::read_to_string(&places.settings_file).unwrap(), broken);
}
