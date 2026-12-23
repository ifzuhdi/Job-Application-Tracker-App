use rusqlite::Connection;

use crate::{Error, Result};

/// Version of the database layout, kept in SQLite's `user_version`.
pub(crate) const VERSION: i64 = 1;

pub(crate) fn migrate(db: &Connection) -> Result<()> {
    let found: i64 = db.query_row("PRAGMA user_version", [], |r| r.get(0))?;
    if found > VERSION {
        return Err(Error::refused(
            "These records were saved by a newer version of the app. Install that version to open them.",
        ));
    }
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
    Ok(())
}
