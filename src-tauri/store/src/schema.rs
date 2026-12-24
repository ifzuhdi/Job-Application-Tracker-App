use rusqlite::{Connection, ErrorCode};

use crate::{Error, Result};

/// Version of the database layout, kept in SQLite's `user_version`.
pub(crate) const VERSION: i64 = 10;

/// The layout version of a database that reads as sound; `Error::Damaged` otherwise.
pub(crate) fn check(db: &Connection) -> Result<i64> {
    let sound = db
        .query_row("PRAGMA quick_check(1)", [], |r| r.get::<_, String>(0))
        .and_then(|result| Ok((result == "ok", db.query_row("PRAGMA user_version", [], |r| r.get::<_, i64>(0))?)));
    match sound {
        Ok((true, version)) => Ok(version),
        Ok(_) => Err(Error::Damaged),
        Err(error) => match error.sqlite_error_code() {
            Some(ErrorCode::DatabaseCorrupt | ErrorCode::NotADatabase) => Err(Error::Damaged),
            _ => Err(error.into()),
        },
    }
}

/// Refuses a layout this version does not know.
pub(crate) fn known(found: i64) -> Result<()> {
    if found > VERSION {
        return Err(Error::refused(
            "These records were saved by a newer version of the app. Install that version to open them.",
        ));
    }
    Ok(())
}

pub(crate) fn migrate(db: &Connection, found: i64) -> Result<()> {
    if found < 1 {
        db.execute_batch(
            "BEGIN;
             CREATE TABLE applications (
                 id           TEXT PRIMARY KEY,
                 job_title    TEXT NOT NULL,
                 status       TEXT NOT NULL,
                 applied_date TEXT,
                 currency     TEXT NOT NULL,
                 created_at   TEXT NOT NULL,
                 updated_at   TEXT NOT NULL
             );
             PRAGMA user_version = 1;
             COMMIT;",
        )?;
    }
    if found < 2 {
        db.execute_batch(
            "BEGIN;
             ALTER TABLE applications ADD COLUMN company TEXT NOT NULL DEFAULT '';
             ALTER TABLE applications ADD COLUMN city TEXT NOT NULL DEFAULT '';
             ALTER TABLE applications ADD COLUMN link TEXT NOT NULL DEFAULT '';
             ALTER TABLE applications ADD COLUMN salary REAL;
             ALTER TABLE applications ADD COLUMN offer_date TEXT;
             ALTER TABLE applications ADD COLUMN notes TEXT NOT NULL DEFAULT '';
             PRAGMA user_version = 2;
             COMMIT;",
        )?;
    }
    if found < 3 {
        db.execute_batch(
            "BEGIN;
             ALTER TABLE applications ADD COLUMN status_date TEXT;
             CREATE TABLE events (
                 id             TEXT PRIMARY KEY,
                 application_id TEXT NOT NULL REFERENCES applications(id) ON DELETE CASCADE,
                 status         TEXT NOT NULL,
                 date           TEXT NOT NULL,
                 note           TEXT NOT NULL,
                 created_at     TEXT NOT NULL
             );
             CREATE INDEX events_by_application ON events(application_id);
             PRAGMA user_version = 3;
             COMMIT;",
        )?;
    }
    if found < 4 {
        db.execute_batch(
            "BEGIN;
             ALTER TABLE applications ADD COLUMN profile TEXT NOT NULL DEFAULT '';
             ALTER TABLE applications ADD COLUMN tasks TEXT NOT NULL DEFAULT '';
             ALTER TABLE applications ADD COLUMN quals TEXT NOT NULL DEFAULT '';
             PRAGMA user_version = 4;
             COMMIT;",
        )?;
    }
    if found < 5 {
        db.execute_batch(
            "BEGIN;
             CREATE TABLE documents (
                 id             TEXT PRIMARY KEY,
                 application_id TEXT NOT NULL REFERENCES applications(id) ON DELETE CASCADE,
                 kind           TEXT NOT NULL,
                 name           TEXT NOT NULL,
                 size           INTEGER NOT NULL,
                 added          TEXT NOT NULL,
                 path           TEXT NOT NULL
             );
             CREATE INDEX documents_by_application ON documents(application_id);
             PRAGMA user_version = 5;
             COMMIT;",
        )?;
    }
    if found < 6 {
        // The update time an imported record arrived with; empty for records made here.
        db.execute_batch(
            "BEGIN;
             ALTER TABLE applications ADD COLUMN imported_stamp TEXT;
             PRAGMA user_version = 6;
             COMMIT;",
        )?;
    }
    if found < 7 {
        // Imported records deleted here.
        db.execute_batch(
            "BEGIN;
             CREATE TABLE removed (id TEXT PRIMARY KEY);
             PRAGMA user_version = 7;
             COMMIT;",
        )?;
    }
    if found < 8 {
        // The job's folder, relative to the working folder so moving it keeps the link.
        db.execute_batch(
            "BEGIN;
             ALTER TABLE applications ADD COLUMN folder TEXT;
             PRAGMA user_version = 8;
             COMMIT;",
        )?;
    }
    if found < 9 {
        // One-time steps that have run, such as connecting the folders from the map file.
        db.execute_batch(
            "BEGIN;
             CREATE TABLE done (step TEXT PRIMARY KEY);
             PRAGMA user_version = 9;
             COMMIT;",
        )?;
    }
    if found < 10 {
        // The posting's own dates, filled from a link or typed.
        db.execute_batch(
            "BEGIN;
             ALTER TABLE applications ADD COLUMN posted_date TEXT;
             ALTER TABLE applications ADD COLUMN deadline TEXT;
             PRAGMA user_version = 10;
             COMMIT;",
        )?;
    }
    Ok(())
}
