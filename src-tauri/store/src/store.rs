use std::path::Path;

use chrono::{DateTime, SecondsFormat, Utc};
use rusqlite::{params, Connection, Row};

use crate::{dates, schema, Application, Error, NewApplication, Result};

/// The current time, handed in from outside so tests can set it.
pub type Clock = Box<dyn Fn() -> DateTime<Utc> + Send>;

pub const DATABASE_FILE: &str = "tracker.db";

impl std::fmt::Debug for Store {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Store")
    }
}

pub struct Store {
    db: Connection,
    clock: Clock,
}

impl Store {
    /// Opens the data in `data_dir`, creating it on first use.
    pub fn open(data_dir: &Path, clock: Clock) -> Result<Store> {
        std::fs::create_dir_all(data_dir)?;
        let db = Connection::open(data_dir.join(DATABASE_FILE))?;
        schema::migrate(&db)?;
        Ok(Store { db, clock })
    }

    /// All applications, newest applied first.
    pub fn list(&self) -> Result<Vec<Application>> {
        let mut query = self
            .db
            .prepare("SELECT * FROM applications ORDER BY applied_date DESC, created_at DESC")?;
        let rows = query.query_map([], application)?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    pub fn create(&mut self, new: NewApplication) -> Result<Application> {
        let job_title = new.job_title.trim().to_string();
        if job_title.is_empty() {
            return Err(Error::refused("Add a job title to save"));
        }
        let now = (self.clock)();
        let stamp = now.to_rfc3339_opts(SecondsFormat::Millis, true);
        let app = Application {
            id: uuid::Uuid::new_v4().to_string(),
            job_title,
            status: "no_answer".into(),
            applied_date: Some(dates::today(now)),
            currency: "EUR".into(),
            created_at: stamp.clone(),
            updated_at: stamp,
        };
        self.db.execute(
            "INSERT INTO applications (id, job_title, status, applied_date, currency, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![app.id, app.job_title, app.status, app.applied_date, app.currency, app.created_at, app.updated_at],
        )?;
        Ok(app)
    }
}

fn application(row: &Row) -> rusqlite::Result<Application> {
    Ok(Application {
        id: row.get("id")?,
        job_title: row.get("job_title")?,
        status: row.get("status")?,
        applied_date: row.get("applied_date")?,
        currency: row.get("currency")?,
        created_at: row.get("created_at")?,
        updated_at: row.get("updated_at")?,
    })
}

/// How many applications a database holds and when it last changed, without writing to it.
pub(crate) fn summary(database: &Path) -> Option<(usize, Option<String>)> {
    let db = Connection::open_with_flags(database, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY).ok()?;
    db.query_row("SELECT COUNT(*), MAX(updated_at) FROM applications", [], |row| {
        let count: i64 = row.get(0)?;
        let changed: Option<String> = row.get(1)?;
        Ok((count as usize, changed.as_deref().and_then(dates::day_of)))
    })
    .ok()
}
