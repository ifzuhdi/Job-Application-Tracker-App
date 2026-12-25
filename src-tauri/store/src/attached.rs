//! Files attached in the app before job folders. They stay where they are and are no longer
//! shown; deleting their job sends them to the Recycle Bin.

use std::fs;

use crate::{Result, Store};

impl Store {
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
