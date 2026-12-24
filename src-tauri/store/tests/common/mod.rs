#![allow(dead_code)]
use chrono::{DateTime, TimeZone, Utc};
use tempfile::TempDir;
use tracker_store::{NewApplication, Store};

pub fn at(y: i32, mo: u32, d: u32, h: u32, mi: u32) -> DateTime<Utc> {
    Utc.with_ymd_and_hms(y, mo, d, h, mi, 0).unwrap()
}

pub fn open(dir: &TempDir, now: DateTime<Utc>) -> Store {
    Store::open(dir.path(), Box::new(move || now)).unwrap()
}

pub fn titled(title: &str) -> NewApplication {
    NewApplication { job_title: title.into(), ..Default::default() }
}
