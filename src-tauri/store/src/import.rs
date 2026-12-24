//! Reads the old app's records and PDFs. Nothing there is ever written to.

use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

use rusqlite::{params, OptionalExtension};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::documents::safe_name;
use crate::record::Application;
use crate::{backups, checks, dates, store, Error, Result, Store, STATUSES};

/// What arrived, and what the user should look at.
#[derive(Debug, Default, Serialize)]
pub struct ImportReport {
    pub applications: usize,
    pub pdfs: usize,
    pub to_check: Vec<ToCheck>,
}

#[derive(Debug, Serialize)]
pub struct ToCheck {
    /// The application to show, where there is one.
    pub id: Option<String>,
    pub title: String,
    pub reason: String,
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct OldApplication {
    id: Option<String>,
    job_name: Option<String>,
    company: Option<String>,
    location: Option<String>,
    status: Option<String>,
    status_date: Option<String>,
    salary: Option<Value>,
    currency: Option<String>,
    issued_date: Option<String>,
    applied_date: Option<String>,
    url: Option<String>,
    notes: Option<String>,
    events: Vec<OldEvent>,
    files: Vec<OldFile>,
    created_at: Option<String>,
    updated_at: Option<String>,
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct OldEvent {
    id: Option<String>,
    status: Option<String>,
    date: Option<String>,
    note: Option<String>,
    created_at: Option<String>,
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct OldFile {
    id: Option<String>,
    kind: Option<String>,
    name: Option<String>,
    uploaded_at: Option<String>,
}

/// A PDF already copied, waiting for its record.
struct Copied {
    id: String,
    kind: &'static str,
    name: String,
    size: u64,
    added: String,
    path: String,
}

impl Store {
    /// Adds the records and PDFs found in `folder`: the old app's data folder, or the app around it.
    pub fn import(&mut self, folder: &Path) -> Result<ImportReport> {
        let (data, records) = read(folder)?;
        // A way back, should the old records turn out not to be the wanted ones.
        let existing: i64 = self.db.query_row("SELECT count(*) FROM applications", [], |r| r.get(0))?;
        if existing > 0 {
            backups::take(&self.db, &self.dir, (self.outside.clock)())?;
        }
        let mut report = ImportReport::default();
        let mut seen = HashSet::new();
        for record in records {
            // Named in the report even when the rest of it cannot be read.
            let named = record.get("job_name").and_then(Value::as_str).unwrap_or_default().to_string();
            match serde_json::from_value::<OldApplication>(record) {
                Ok(old) if old.id.as_ref().is_some_and(|id| !id.is_empty()) => {
                    if seen.insert(old.id.clone()) {
                        // One record that cannot be saved does not take the report with it.
                        if let Err(error) = self.add(&data, old, &mut report) {
                            report.to_check.push(ToCheck { id: None, title: named, reason: format!("Could not be saved: {error}") });
                        }
                    } else {
                        report.to_check.push(ToCheck {
                            id: old.id,
                            title: old.job_name.unwrap_or_default(),
                            reason: "Has the same identifier as an earlier record, so it was not copied".into(),
                        });
                    }
                }
                _ => report.to_check.push(ToCheck {
                    id: None,
                    title: named,
                    reason: "Could not be read from db.json, so it was not copied".into(),
                }),
            }
        }
        Ok(report)
    }

    fn add(&mut self, data: &Path, old: OldApplication, report: &mut ImportReport) -> Result<()> {
        let id = old.id.clone().unwrap_or_default();
        let here = self
            .db
            .query_row("SELECT 1 FROM applications WHERE id = ?1", params![id], |_| Ok(()))
            .optional()?;
        if here.is_some() {
            return Ok(());
        }
        let now = (self.outside.clock)();
        let title = old.job_name.clone().unwrap_or_default();
        let note = |report: &mut ImportReport, reason: String| {
            report.to_check.push(ToCheck { id: Some(id.clone()), title: title.clone(), reason })
        };
        if title.trim().is_empty() {
            note(report, "Has no title".into());
        }

        let mut copied = Vec::new();
        for file in &old.files {
            let name = file.name.clone().filter(|n| !n.is_empty()).unwrap_or_else(|| "document.pdf".into());
            let file_id = file.id.clone().unwrap_or_default();
            // Identifiers become parts of paths, so only plain ones are followed.
            if !is_plain(&id) || !is_plain(&file_id) {
                note(report, format!("{name} has an unusual identifier and was not copied"));
                continue;
            }
            let source = data.join("files").join(&id).join(format!("{file_id}.pdf"));
            if !source.is_file() {
                note(report, format!("{name} is listed in the old app, but the file is missing"));
                continue;
            }
            let kind = match file.kind.as_deref() {
                Some("resume") => "resume",
                Some("cover_letter") => "cover_letter",
                Some("job_offer") => "posting",
                _ => "certificate",
            };
            // These hold one file each; a second one is kept with the certificates.
            let second = kind != "certificate" && copied.iter().any(|c: &Copied| c.kind == kind);
            let (kind, second_of) = if second { ("certificate", Some(kind)) } else { (kind, None) };
            // A folder of its own, so nothing already there is in the way.
            let path = format!("files/{}/{}", uuid::Uuid::new_v4(), safe_name(&name));
            match self.keep(&source, &path) {
                Ok(size) => {
                    if let Some(first) = second_of {
                        let what = first.replace('_', " ");
                        note(report, format!("{name} is a second {what}, so it is under certificates"));
                    } else if kind == "certificate" {
                        if let Some(looks) = looks_like(&name) {
                            note(report, format!("{name} is under certificates, but looks like a {looks}"));
                        }
                    }
                    let added = file.uploaded_at.as_deref().and_then(dates::day_of).unwrap_or_else(|| dates::today(now));
                    let taken = copied.iter().any(|c| c.id == file_id) || self.has("documents", &file_id)?;
                    let id = if taken { uuid::Uuid::new_v4().to_string() } else { file_id };
                    copied.push(Copied { id, kind, name, size, added, path });
                }
                Err(error) => note(report, format!("{name} could not be copied: {error}")),
            }
        }

        let status = old.status.clone().filter(|s| STATUSES.iter().any(|(key, _)| key == s));
        if status.is_none() && old.status.as_deref().is_some_and(|s| !s.is_empty()) {
            note(report, "Has an unknown status, so it shows as No answer".into());
        }
        // The old app wrote numbers; a figure typed into db.json by hand may be text.
        let salary = match &old.salary {
            None | Some(Value::Null) => None,
            Some(Value::Number(number)) => number.as_f64(),
            Some(other) => {
                let typed = other.as_str().map_or_else(|| other.to_string(), str::to_string);
                checks::salary(&typed).unwrap_or_else(|_| {
                    note(report, format!("Salary “{typed}” could not be read and was left empty"));
                    None
                })
            }
        };
        let stamp = store::stamp(now);
        let created_at = old.created_at.unwrap_or_else(|| stamp.clone());
        let app = Application {
            id: id.clone(),
            job_title: title.clone(),
            company: old.company.unwrap_or_default(),
            city: old.location.unwrap_or_default(),
            link: old.url.unwrap_or_default(),
            status: status.unwrap_or_else(|| "no_answer".into()),
            status_date: old.status_date,
            waiting_days: None,
            events: Vec::new(),
            documents: Vec::new(),
            salary,
            currency: old.currency.unwrap_or_default(),
            applied_date: old.applied_date,
            offer_date: old.issued_date,
            notes: old.notes.unwrap_or_default(),
            profile: String::new(),
            tasks: String::new(),
            quals: String::new(),
            updated_at: old.updated_at.unwrap_or_else(|| created_at.clone()),
            created_at,
        };

        if let Err(error) = self.write_imported(&app, old.events, &copied) {
            // No record points at these copies, so they would only be left lying about.
            for file in &copied {
                let _ = fs::remove_file(self.dir.join(&file.path));
            }
            return Err(error);
        }
        report.applications += 1;
        report.pdfs += copied.len();
        Ok(())
    }

    fn has(&self, table: &str, id: &str) -> Result<bool> {
        let found = self.db.query_row(&format!("SELECT 1 FROM {table} WHERE id = ?1"), params![id], |_| Ok(()));
        Ok(found.optional()?.is_some())
    }

    /// Saves a record with its timeline and documents, all or none.
    fn write_imported(&mut self, app: &Application, events: Vec<OldEvent>, documents: &[Copied]) -> Result<()> {
        let now = (self.outside.clock)();
        let id = &app.id;
        let change = self.db.transaction()?;
        store::insert(&change, app)?;
        // Tells a later import whether the record has been edited since.
        change.execute("UPDATE applications SET imported_stamp = updated_at WHERE id = ?1", params![id])?;
        for event in events {
            let created = event.created_at.unwrap_or_else(|| app.created_at.clone());
            let date = event.date.or_else(|| dates::day_of(&created)).unwrap_or_else(|| dates::today(now));
            change.execute(
                "INSERT INTO events (id, application_id, status, date, note, created_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                params![
                    fresh(&change, event.id)?,
                    id,
                    event.status.unwrap_or_default(),
                    date,
                    event.note.unwrap_or_default(),
                    created
                ],
            )?;
        }
        for file in documents {
            change.execute(
                "INSERT INTO documents (id, application_id, kind, name, size, added, path) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                params![file.id, id, file.kind, file.name, file.size as i64, file.added, file.path],
            )?;
        }
        change.commit()?;
        Ok(())
    }
}

/// The old event identifier where it is still free, otherwise a new one.
fn fresh(db: &rusqlite::Connection, id: Option<String>) -> Result<String> {
    if let Some(id) = id.filter(|id| !id.is_empty()) {
        let taken = db.query_row("SELECT 1 FROM events WHERE id = ?1", params![id], |_| Ok(())).optional()?;
        if taken.is_none() {
            return Ok(id);
        }
    }
    Ok(uuid::Uuid::new_v4().to_string())
}

/// The data folder and the records listed in it.
fn read(folder: &Path) -> Result<(PathBuf, Vec<Value>)> {
    let data = [folder.to_path_buf(), folder.join("data")]
        .into_iter()
        .find(|data| data.join("db.json").is_file())
        .ok_or_else(|| Error::refused("There is no db.json here. Choose the data folder of your old tracker."))?;
    let bytes = fs::read(data.join("db.json"))?;
    let text = bytes.strip_prefix(b"\xef\xbb\xbf").unwrap_or(&bytes);
    let records = serde_json::from_slice::<Value>(text)
        .ok()
        .and_then(|mut db| db.get_mut("applications").map(Value::take))
        .and_then(|list| match list {
            Value::Array(records) => Some(records),
            _ => None,
        })
        .ok_or_else(|| Error::refused("db.json could not be read, so nothing was imported."))?;
    Ok((data, records))
}

fn is_plain(id: &str) -> bool {
    !id.is_empty() && id.len() <= 64 && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}

/// What an "other" PDF's name suggests it really is.
fn looks_like(name: &str) -> Option<&'static str> {
    let name = name.to_lowercase();
    let word = |wanted: &str| name.split(|c: char| !c.is_alphanumeric()).any(|word| word == wanted);
    if word("resume") || word("cv") || name.contains("lebenslauf") || name.contains("résumé") {
        Some("resume")
    } else if word("cover") || word("coverletter") || name.contains("anschreiben") || name.contains("motivation") {
        Some("cover letter")
    } else {
        None
    }
}
