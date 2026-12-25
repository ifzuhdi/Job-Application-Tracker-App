//! The list as a spreadsheet file that Excel opens directly.

use std::fs;
use std::path::Path;

use crate::{Application, Error, Result, Store, STATUSES};

const HEAD: [&str; 12] = [
    "Job name", "Company", "Location", "Status", "Status date", "Salary", "Currency",
    "Issued date", "Applied date", "Link", "Folder", "Notes",
];

impl Store {
    /// Writes every application to `destination`, in the order they were added.
    pub fn export_csv(&self, destination: &Path) -> Result<()> {
        self.refuse_inside_data(destination)?;
        // The byte order mark and "sep=;" make Excel read it correctly on a German system.
        let mut text = format!("\u{feff}sep=;\n{}\n", HEAD.join(";"));
        let mut apps = self.list()?;
        let added = self.ids_as_added()?;
        apps.sort_by_key(|app| added.iter().position(|id| *id == app.id));
        for app in &apps {
            // The job folder in full, as Explorer shows it; empty for an older job without one.
            let folder = match (&app.folder, self.working()) {
                (Some(folder), Some(working)) => working.join(folder.replace('/', "\\")).display().to_string(),
                _ => String::new(),
            };
            text.push_str(&row(app, &folder));
            text.push('\n');
        }
        fs::write(destination, text)?;
        Ok(())
    }

    fn ids_as_added(&self) -> Result<Vec<String>> {
        let mut query = self.db.prepare("SELECT id FROM applications ORDER BY created_at, rowid")?;
        let ids = query.query_map([], |row| row.get(0))?;
        Ok(ids.collect::<rusqlite::Result<_>>()?)
    }
}

fn row(app: &Application, folder: &str) -> String {
    let status = STATUSES.iter().find(|(key, _)| *key == app.status).map_or(app.status.as_str(), |(_, name)| name);
    let date = |date: &Option<String>| date.clone().unwrap_or_default();
    let salary = app.salary.map(|salary| salary.to_string()).unwrap_or_default();
    // A currency without an amount says nothing.
    let currency = if app.salary.is_some_and(|salary| salary != 0.0) { app.currency.as_str() } else { "" };
    let notes = app.notes.replace("\r\n", " ").replace('\n', " ");

    [
        app.job_title.as_str(),
        &app.company,
        &app.city,
        status,
        &date(&app.status_date),
        &salary,
        currency,
        &date(&app.offer_date),
        &date(&app.applied_date),
        &app.link,
        folder,
        &notes,
    ]
    .map(cell)
    .join(";")
}

fn cell(value: &str) -> String {
    // A leading quote stops a spreadsheet from running the text as a formula.
    let escape = if value.starts_with(['=', '+', '-', '@', '\t', '\r']) { "'" } else { "" };
    let value = format!("{escape}{value}");
    if value.contains(['"', ';', '\n', '\r']) {
        format!("\"{}\"", value.replace('"', "\"\""))
    } else {
        value
    }
}

impl Store {
    /// The app's own folder is never a place to write a copy or an export to.
    fn refuse_inside_data(&self, destination: &Path) -> Result<()> {
        let folder = destination.parent().map(fs::canonicalize).transpose()?;
        if folder.is_some_and(|folder| folder.starts_with(fs::canonicalize(&self.dir).unwrap_or_default())) {
            return Err(Error::refused("Choose a folder outside Tracker Data"));
        }
        Ok(())
    }
}
