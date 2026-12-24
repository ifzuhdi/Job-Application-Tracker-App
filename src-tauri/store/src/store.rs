use std::collections::HashMap;
use std::path::{Path, PathBuf};

use chrono::{DateTime, SecondsFormat, Utc};
use rusqlite::{params, Connection, OptionalExtension, Row};

use crate::{
    backups, checks, dates, documents, schema, Application, BackupState, Document, Error, Event, Fields, Result,
};

/// The current time, handed in from outside so tests can set it.
pub type Clock = Box<dyn Fn() -> DateTime<Utc> + Send>;

/// Moves one file to the Recycle Bin, or fails leaving it where it is.
pub type Recycler = Box<dyn Fn(&Path) -> std::io::Result<()> + Send>;

/// What the store is given from outside, so tests can stand in for it.
pub struct Outside {
    pub clock: Clock,
    pub recycle: Recycler,
}

pub const DATABASE_FILE: &str = "tracker.db";

impl std::fmt::Debug for Store {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Store")
    }
}

pub struct Store {
    pub(crate) db: Connection,
    /// The `Tracker Data` folder.
    pub(crate) dir: PathBuf,
    pub(crate) outside: Outside,
    backup: BackupState,
}

impl Store {
    /// Opens the data in `data_dir`, creating it on first use.
    pub fn open(data_dir: &Path, outside: Outside) -> Result<Store> {
        Store::load(data_dir, outside, true)
    }

    /// `back_up` is false when reopening during a run; an update always needs a backup.
    pub(crate) fn load(data_dir: &Path, outside: Outside, back_up: bool) -> Result<Store> {
        std::fs::create_dir_all(data_dir)?;
        let db = Connection::open(data_dir.join(DATABASE_FILE))?;
        // Nothing is written until the file is known to be sound.
        let version = schema::check(&db)?;
        schema::known(version)?;
        // A new database has nothing to copy yet.
        let taken = match version {
            0 => Ok(()),
            _ if !back_up && version == schema::VERSION => Ok(()),
            _ => backups::take(&db, data_dir, (outside.clock)()),
        };
        if let Err(error) = &taken {
            if version < schema::VERSION {
                return Err(Error::refused(format!(
                    "Your records need updating, but a backup could not be written first. {error}"
                )));
            }
        }
        schema::migrate(&db, version)?;
        db.pragma_update(None, "foreign_keys", true)?;
        let backup = BackupState { last: backups::last(data_dir), failed: taken.is_err() };
        Ok(Store { db, dir: data_dir.to_path_buf(), outside, backup })
    }

    /// What happened to this start's backup.
    pub fn backup_state(&self) -> BackupState {
        self.backup.clone()
    }

    /// All applications, newest applied first.
    pub fn list(&self) -> Result<Vec<Application>> {
        let mut query = self
            .db
            .prepare("SELECT * FROM applications ORDER BY applied_date DESC, created_at DESC")?;
        let rows = query.query_map([], application)?;
        let mut apps: Vec<Application> = rows.collect::<rusqlite::Result<_>>()?;
        let mut events = self.events(None)?;
        let mut documents = self.documents(None)?;
        for app in &mut apps {
            app.documents = documents.remove(&app.id).unwrap_or_default();
            app.events = events.remove(&app.id).unwrap_or_default();
            self.derive(app);
        }
        Ok(apps)
    }

    pub fn create(&mut self, fields: Fields) -> Result<Application> {
        let now = (self.outside.clock)();
        let stamp = stamp(now);
        let mut app = Application {
            id: uuid::Uuid::new_v4().to_string(),
            status: "no_answer".into(),
            created_at: stamp.clone(),
            updated_at: stamp,
            ..Application::default()
        };
        let same_named = fields.same_named.clone();
        apply(&mut app, fields)?;
        app.applied_date.get_or_insert_with(|| dates::today(now));
        date_status(&mut app, now);
        // The folder first: a job is never saved without one.
        let folder = self.place_folder(&app, &same_named)?;
        app.folder = Some(folder.0.clone());
        self.save_with_folder(&app.id, Some(folder), |change| {
            insert(change, &app)?;
            if app.status != "no_answer" {
                add_event(change, &app.id, &app.status, app.status_date.as_deref(), "", now)?;
            }
            Ok(())
        })
    }

    /// Replaces every field the form holds.
    pub fn update(&mut self, id: &str, fields: Fields) -> Result<Application> {
        let mut app = self.get(id)?;
        let (before, dated) = (app.status.clone(), app.status_date.clone());
        let same_named = fields.same_named.clone();
        apply(&mut app, fields)?;
        let now = (self.outside.clock)();
        app.updated_at = stamp(now);
        let chosen = app.status != before;
        if chosen {
            date_status(&mut app, now);
        }
        // A date cleared or changed for the same status is a change to the timeline.
        let redated = !chosen && app.status != "no_answer" && app.status_date != dated;
        let cleared = redated && app.status_date.is_none();
        let entry = dating(&app.events, &before, dated.as_deref()).filter(|_| redated).map(|e| e.id.clone());
        if cleared {
            app.events.retain(|e| Some(&e.id) != entry.as_ref());
            follow_timeline(&mut app);
        }
        // A job saved before folders were made gets its folder now, or is not saved.
        let placed = if app.folder.is_none() { Some(self.place_folder(&app, &same_named)?) } else { None };
        self.save_with_folder(id, placed, |change| {
            write(change, &app)?;
            match &entry {
                Some(event) if cleared => {
                    change.execute("DELETE FROM events WHERE id = ?1", params![event])?;
                }
                Some(event) => {
                    change.execute("UPDATE events SET date = ?2 WHERE id = ?1", params![event, app.status_date])?;
                }
                None if chosen || (redated && !cleared) => {
                    add_event(change, id, &app.status, app.status_date.as_deref(), "", now)?;
                }
                None => {}
            }
            Ok(())
        })
    }

    /// Writes a job in one transaction, so a failure never leaves a half-made record, with
    /// `folder` when it was placed for this save, and whether it was made for it. A folder
    /// made for a job that then could not be written is taken away again.
    fn save_with_folder(&mut self, id: &str, folder: Option<(String, bool)>, write: impl FnOnce(&Connection) -> Result<()>) -> Result<Application> {
        let saved = (|| {
            let change = self.db.transaction()?;
            write(&change)?;
            if let Some((folder, _)) = &folder {
                set_folder(&change, id, folder)?;
            }
            change.commit()?;
            Ok(())
        })();
        if let Err(error) = saved {
            if let Some((folder, true)) = &folder {
                self.unplace_folder(folder);
            }
            return Err(error);
        }
        self.get(id)
    }

    /// Sets the status on a date (today when empty) and records it in the timeline. Setting the
    /// status the job already has corrects the entry that dates it instead of adding one.
    pub fn set_status(&mut self, id: &str, status: &str, date: &str, note: &str) -> Result<Application> {
        let status = checks::status(status)?;
        let date = checks::date("status date", date)?;
        let mut note = checks::text("note", "note", note)?;
        let mut app = self.get(id)?;
        let now = (self.outside.clock)();
        // Choosing "No answer" again is not a change.
        let records = status != "no_answer" || app.status != "no_answer";
        let entry = dating(&app.events, status, app.status_date.as_deref()).filter(|_| app.status == status).cloned();
        // A blank date keeps the one the entry has.
        let date = date.or_else(|| entry.as_ref().map(|e| e.date.clone())).unwrap_or_else(|| dates::today(now));
        // The screen edits a note in one line, which drops its line breaks.
        if let Some(kept) = entry.as_ref().map(|e| &e.note).filter(|kept| kept.replace(['\r', '\n'], "").trim() == note) {
            note = kept.clone();
        }
        app.status = status.into();
        app.status_date = (status != "no_answer").then(|| date.clone());
        app.updated_at = stamp(now);
        let change = self.db.transaction()?;
        write(&change, &app)?;
        if records {
            match entry {
                Some(entry) => {
                    change.execute("UPDATE events SET date = ?2, note = ?3 WHERE id = ?1", params![entry.id, date, note])?;
                }
                None => add_event(&change, id, status, Some(&date), &note, now)?,
            }
        }
        change.commit()?;
        self.get(id)
    }

    /// Removes a timeline entry. Where it dated the current status, the status follows
    /// what is left in the timeline.
    pub fn remove_event(&mut self, id: &str, event: &str) -> Result<Application> {
        let mut app = self.get(id)?;
        let current = app.status_event.as_deref() == Some(event);
        app.events.retain(|e| e.id != event);
        if current {
            follow_timeline(&mut app);
        }
        app.updated_at = stamp((self.outside.clock)());
        let change = self.db.transaction()?;
        change.execute("DELETE FROM events WHERE id = ?1 AND application_id = ?2", params![event, id])?;
        write(&change, &app)?;
        change.commit()?;
        self.get(id)
    }

    /// The posting link, if it is safe to hand to the browser.
    pub fn web_link(&self, id: &str) -> Result<String> {
        checks::web_link(&self.get(id)?.link)
    }

    /// Deletes an application and recycles the files attached to it before job folders. Returns what had to be kept.
    pub fn remove(&mut self, id: &str) -> Result<Vec<String>> {
        let files = documents::paths(&self.db, "application_id = ?1", params![id])?;
        if self.db.execute("DELETE FROM applications WHERE id = ?1", params![id])? == 0 {
            return Err(gone());
        }
        Ok(self.recycle(files))
    }

    pub(crate) fn get(&self, id: &str) -> Result<Application> {
        let mut app = self
            .db
            .query_row("SELECT * FROM applications WHERE id = ?1", params![id], application)
            .optional()?
            .ok_or_else(gone)?;
        app.events = self.events(Some(id))?.remove(id).unwrap_or_default();
        app.documents = self.documents(Some(id))?.remove(id).unwrap_or_default();
        self.derive(&mut app);
        Ok(app)
    }

    /// Timeline entries by application, for one application or all of them.
    fn events(&self, id: Option<&str>) -> Result<HashMap<String, Vec<Event>>> {
        let mut query = self
            .db
            .prepare("SELECT * FROM events WHERE ?1 IS NULL OR application_id = ?1 ORDER BY date, rowid")?;
        let mut rows = query.query(params![id])?;
        let mut events: HashMap<String, Vec<Event>> = HashMap::new();
        while let Some(row) = rows.next()? {
            events.entry(row.get("application_id")?).or_default().push(Event {
                id: row.get("id")?,
                status: row.get("status")?,
                date: row.get("date")?,
                note: row.get("note")?,
            });
        }
        Ok(events)
    }

    /// Documents by application, for one application or all of them.
    fn documents(&self, id: Option<&str>) -> Result<HashMap<String, Vec<Document>>> {
        let mut query = self
            .db
            .prepare("SELECT * FROM documents WHERE ?1 IS NULL OR application_id = ?1 ORDER BY rowid")?;
        let mut rows = query.query(params![id])?;
        let mut documents: HashMap<String, Vec<Document>> = HashMap::new();
        while let Some(row) = rows.next()? {
            documents.entry(row.get("application_id")?).or_default().push(Document {
                id: row.get("id")?,
                kind: row.get("kind")?,
                name: row.get("name")?,
                size: row.get::<_, i64>("size")? as u64,
                added: row.get("added")?,
            });
        }
        Ok(documents)
    }

    /// Fills what is worked out from a record rather than stored in it.
    fn derive(&self, app: &mut Application) {
        app.status_event = dating(&app.events, &app.status, app.status_date.as_deref()).map(|e| e.id.clone());
        app.waiting_days = app
            .applied_date
            .as_deref()
            .filter(|_| app.status == "no_answer")
            .and_then(|applied| dates::days_between(applied, &dates::today((self.outside.clock)())));
    }
}

/// The entry that dates `status`: the one on `date`, or else its newest.
fn dating<'a>(events: &'a [Event], status: &str, date: Option<&str>) -> Option<&'a Event> {
    // The last of the equally good ones wins, which is the newest.
    events.iter().filter(|e| e.status == status).max_by_key(|e| date == Some(e.date.as_str()))
}

/// A status chosen without a date happened today, as its timeline entry says.
fn date_status(app: &mut Application, now: DateTime<Utc>) {
    if app.status != "no_answer" {
        app.status_date.get_or_insert_with(|| dates::today(now));
    }
}

/// Takes the status and its date from the newest timeline entry, if any is left.
fn follow_timeline(app: &mut Application) {
    let newest = app.events.last();
    app.status = newest.map_or("no_answer", |e| &e.status).to_string();
    app.status_date = newest.filter(|e| e.status != "no_answer").map(|e| e.date.clone());
}

/// Adds a timeline entry dated `date`, or today.
fn add_event(
    db: &Connection,
    application: &str,
    status: &str,
    date: Option<&str>,
    note: &str,
    now: DateTime<Utc>,
) -> Result<()> {
    let date = date.map_or_else(|| dates::today(now), str::to_string);
    db.execute(
        "INSERT INTO events (id, application_id, status, date, note, created_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        params![uuid::Uuid::new_v4().to_string(), application, status, date, note, stamp(now)],
    )?;
    Ok(())
}

fn gone() -> Error {
    Error::refused("That application no longer exists")
}

pub(crate) fn stamp(now: DateTime<Utc>) -> String {
    now.to_rfc3339_opts(SecondsFormat::Millis, true)
}

/// Checks every field before changing any, so a refusal changes nothing.
fn apply(app: &mut Application, fields: Fields) -> Result<()> {
    // Soft hyphens from a web page would end up in the folder name.
    let unhyphenated = |text: &str| text.replace('\u{ad}', "");
    let job_title = checks::text("job_title", "job title", &unhyphenated(&fields.job_title))?;
    if job_title.is_empty() {
        return Err(Error::refused("Add a job title to save"));
    }
    let company = checks::text("company", "company", &unhyphenated(&fields.company))?;
    if company.is_empty() {
        return Err(Error::refused("Enter the company. The job folder is named after it."));
    }
    let city = checks::text("city", "city", &fields.city)?;
    let link = checks::text("link", "posting link", &fields.link)?;
    let notes = checks::text("notes", "notes", &fields.notes)?;
    let salary = checks::salary(&fields.salary)?;
    let applied_date = checks::date("applied date", &fields.applied_date)?;
    let offer_date = checks::date("offer issued date", &fields.offer_date)?;
    let posted_date = checks::date("posted date", &fields.posted_date)?;
    let deadline = checks::date("apply-by date", &fields.deadline)?;
    let currency = fields.currency.trim().to_uppercase();
    let status = if fields.status.is_empty() { None } else { Some(checks::status(&fields.status)?) };
    let status_date = checks::date("status date", &fields.status_date)?;

    app.job_title = job_title;
    app.company = company;
    app.city = city;
    app.link = link;
    app.notes = notes;
    // Posting text has no limit and keeps its language.
    app.profile = fields.profile.trim().into();
    app.tasks = fields.tasks.trim().into();
    app.quals = fields.quals.trim().into();
    app.salary = salary;
    app.applied_date = applied_date;
    app.offer_date = offer_date;
    app.posted_date = posted_date;
    app.deadline = deadline;
    if let Some(status) = status {
        app.status = status.into();
    }
    app.status_date = if app.status == "no_answer" { None } else { status_date };
    app.currency = if currency.is_empty() { "EUR".into() } else { currency.chars().take(8).collect() };
    Ok(())
}

/// Adds a new record with all its fields.
pub(crate) fn insert(db: &Connection, app: &Application) -> Result<()> {
    db.execute(
        "INSERT INTO applications (id, status, created_at, updated_at, job_title, currency) VALUES (?1, ?2, ?3, ?4, '', '')",
        params![app.id, app.status, app.created_at, app.updated_at],
    )?;
    write(db, app)
}

fn set_folder(db: &Connection, id: &str, folder: &str) -> Result<()> {
    db.execute("UPDATE applications SET folder = ?2 WHERE id = ?1", params![id, folder])?;
    Ok(())
}

pub(crate) fn write(db: &Connection, app: &Application) -> Result<()> {
    db.execute(
        "UPDATE applications SET job_title = ?2, company = ?3, city = ?4, link = ?5, status = ?6, salary = ?7,
             currency = ?8, applied_date = ?9, offer_date = ?10, notes = ?11, updated_at = ?12, status_date = ?13, profile = ?14, tasks = ?15, quals = ?16,
             posted_date = ?17, deadline = ?18
         WHERE id = ?1",
        params![
            app.id, app.job_title, app.company, app.city, app.link, app.status, app.salary,
            app.currency, app.applied_date, app.offer_date, app.notes, app.updated_at, app.status_date,
            app.profile, app.tasks, app.quals, app.posted_date, app.deadline
        ],
    )?;
    Ok(())
}

fn application(row: &Row) -> rusqlite::Result<Application> {
    Ok(Application {
        id: row.get("id")?,
        job_title: row.get("job_title")?,
        company: row.get("company")?,
        city: row.get("city")?,
        link: row.get("link")?,
        salary: row.get("salary")?,
        offer_date: row.get("offer_date")?,
        posted_date: row.get("posted_date")?,
        deadline: row.get("deadline")?,
        // An older record may hold an empty date, which is none.
        status_date: row.get::<_, Option<String>>("status_date")?.filter(|date| !date.trim().is_empty()),
        status_event: None,
        waiting_days: None,
        events: Vec::new(),
        documents: Vec::new(),
        folder: row.get("folder")?,
        notes: row.get("notes")?,
        profile: row.get("profile")?,
        tasks: row.get("tasks")?,
        quals: row.get("quals")?,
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
