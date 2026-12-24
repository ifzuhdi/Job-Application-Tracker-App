//! Files attached in the app before job folders. They stay where they are and are no longer
//! shown; deleting their job sends them to the Recycle Bin.

use std::fs;
use std::path::Path;

use serde::Serialize;

use crate::{Error, Result, Store};

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Document {
    pub id: String,
    pub kind: String,
    /// The file's name as it was attached.
    pub name: String,
    pub size: u64,
    /// `YYYY-MM-DD`
    pub added: String,
}

impl Store {
    /// The app's own folder is never a place to write a copy or an export to.
    pub(crate) fn refuse_inside_data(&self, destination: &Path) -> Result<()> {
        let folder = destination.parent().map(fs::canonicalize).transpose()?;
        if folder.is_some_and(|folder| folder.starts_with(fs::canonicalize(&self.dir).unwrap_or_default())) {
            return Err(Error::refused("Choose a folder outside Tracker Data"));
        }
        Ok(())
    }

    /// Sends files to the Recycle Bin. One it cannot take stays where it is and is named.
    pub(crate) fn recycle(&self, relative: Vec<String>) -> Vec<String> {
        let mut kept = Vec::new();
        for path in relative.iter().map(|relative| self.dir.join(relative)) {
            if !path.exists() {
                continue;
            }
            if (self.outside.recycle)(&path).is_err() {
                let name = path.file_name().unwrap_or_default().to_string_lossy();
                kept.push(format!("{name} could not be moved to the Recycle Bin, so it was kept at {}", path.display()));
            } else if let Some(folder) = path.parent() {
                // Only removes the document's own folder once it is empty.
                let _ = fs::remove_dir(folder);
            }
        }
        kept
    }
}

/// File paths of the documents matching `filter`.
pub(crate) fn paths(db: &rusqlite::Connection, filter: &str, values: impl rusqlite::Params) -> Result<Vec<String>> {
    let mut query = db.prepare(&format!("SELECT path FROM documents WHERE {filter}"))?;
    let rows = query.query_map(values, |row| row.get(0))?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}
