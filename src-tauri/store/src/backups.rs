//! Dated copies of the database, taken at each start.

use std::fs;
use std::path::{Path, PathBuf};

use chrono::{DateTime, NaiveDateTime, Utc};
use chrono_tz::Europe::Berlin;
use rusqlite::{params, Connection};
use serde::Serialize;

use crate::{Error, Result};

/// The folder inside `Tracker Data` that holds them.
pub(crate) const FOLDER: &str = "backups";
const KEPT: usize = 14;
/// Names are German time, so they read and sort as the user expects.
const NAME: &str = "tracker-%Y-%m-%d_%H%M%S";

#[derive(Debug, Clone, Default, Serialize)]
pub struct BackupState {
    /// When the newest backup was taken, as `YYYY-MM-DDTHH:MM` German time.
    pub last: Option<String>,
    /// The backup due at this start could not be written.
    pub failed: bool,
}

/// Copies the database into the backups folder and drops those beyond the last 14.
pub(crate) fn take(db: &Connection, data_dir: &Path, now: DateTime<Utc>) -> Result<()> {
    let folder = data_dir.join(FOLDER);
    fs::create_dir_all(&folder)?;
    let stem = now.with_timezone(&Berlin).format(NAME).to_string();
    let mut target = folder.join(format!("{stem}.db"));
    for again in 2.. {
        if !target.exists() {
            break;
        }
        target = folder.join(format!("{stem}-{again}.db"));
    }
    // A consistent copy, whatever state the file's journal is in. It gets its real
    // name only when it is complete, so a half-written one never counts.
    let unfinished = target.with_extension("db.part");
    let _ = fs::remove_file(&unfinished);
    let copied = db
        .execute("VACUUM INTO ?1", params![unfinished.to_string_lossy()])
        .map_err(Error::from)
        .and_then(|_| Ok(fs::rename(&unfinished, &target)?));
    if let Err(error) = copied {
        let _ = fs::remove_file(&unfinished);
        return Err(error);
    }
    // The one just taken stays, whatever the clock says of the others.
    // A copy that cannot be removed now is removed at a later start.
    let others = taken(data_dir).into_iter().rev().filter(|(_, old)| *old != target);
    for (_, old) in others.skip(KEPT - 1) {
        let _ = fs::remove_file(old);
    }
    Ok(())
}

pub(crate) fn last(data_dir: &Path) -> Option<String> {
    taken(data_dir).pop().map(|((time, _), _)| time.format("%Y-%m-%dT%H:%M").to_string())
}

/// The backups the app made, oldest first. Other files in the folder are not its business.
fn taken(data_dir: &Path) -> Vec<((NaiveDateTime, u32), PathBuf)> {
    let Ok(entries) = fs::read_dir(data_dir.join(FOLDER)) else {
        return Vec::new();
    };
    let mut found: Vec<_> = entries
        .flatten()
        .filter_map(|entry| Some((read_name(entry.file_name().to_str()?)?, entry.path())))
        .collect();
    found.sort();
    found
}

/// The time and the count within that second, from a name `take` gave.
fn read_name(name: &str) -> Option<(NaiveDateTime, u32)> {
    let stem = name.strip_suffix(".db")?;
    let length = "tracker-2026-03-05_093000".len();
    let time = NaiveDateTime::parse_from_str(stem.get(..length)?, NAME).ok()?;
    let again = match &stem[length..] {
        "" => 1,
        rest => rest.strip_prefix('-')?.parse().ok()?,
    };
    Some((time, again))
}
