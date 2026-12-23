//! The PDFs sent with an application, kept as ordinary files.

use std::fs;
use std::io::{self, Read};
use std::path::{Path, PathBuf};

use rusqlite::{params, OptionalExtension};
use serde::Serialize;

use crate::{dates, Application, Error, Result, Store};

/// The kinds of document and what they are called, in one place.
/// All but certificates hold one file per application.
pub const KINDS: [(&str, &str); 4] =
    [("posting", "Posting"), ("resume", "Resume"), ("cover_letter", "Cover letter"), ("certificate", "Certificate")];

const LARGEST: u64 = 30 * 1024 * 1024;
const FILES: &str = "files";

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

/// The application after a change, and what to tell the user about files that stayed.
#[derive(Debug, Serialize)]
pub struct Changed {
    pub application: Application,
    pub kept: Vec<String>,
}

impl Store {
    /// Copies `source` into the data folder and attaches it.
    pub fn add_document(&mut self, application: &str, kind: &str, source: &Path) -> Result<Changed> {
        match kind {
            "resume" | "cover_letter" | "certificate" => {}
            "posting" => return Err(Error::refused("A posting PDF only comes from the old app")),
            _ => return Err(Error::refused("Unknown kind of document")),
        }
        self.get(application)?;
        let name = source.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        check_pdf(source, &name)?;

        let id = uuid::Uuid::new_v4().to_string();
        let relative = format!("{FILES}/{id}/{}", safe_name(&name));
        let target = self.dir.join(&relative);
        // The file is complete on disk before any record points at it.
        let folder = self.dir.join(FILES).join(&id);
        let size = self.keep(source, &relative);
        let saved = size.map_err(Error::from).and_then(|size| {
            let now = (self.outside.clock)();
            let change = self.db.transaction()?;
            let replaced = if kind == "certificate" {
                Vec::new()
            } else {
                paths(&change, "application_id = ?1 AND kind = ?2", params![application, kind])?
            };
            if kind != "certificate" {
                change.execute("DELETE FROM documents WHERE application_id = ?1 AND kind = ?2", params![application, kind])?;
            }
            change.execute(
                "INSERT INTO documents (id, application_id, kind, name, size, added, path) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                params![id, application, kind, name, size as i64, dates::today(now), relative],
            )?;
            touch(&change, application, now)?;
            change.commit()?;
            Ok(replaced)
        });
        match saved {
            Ok(replaced) => {
                let kept = self.recycle(replaced);
                Ok(Changed { application: self.get(application)?, kept })
            }
            Err(error) => {
                // Nothing points at this half-made copy, and the original is untouched.
                let _ = fs::remove_file(&target);
                let _ = fs::remove_dir(&folder);
                Err(error)
            }
        }
    }

    /// Copies `source` to `relative` inside the data folder and returns its size.
    pub(crate) fn keep(&self, source: &Path, relative: &str) -> io::Result<u64> {
        let target = self.dir.join(relative);
        if let Some(folder) = target.parent() {
            fs::create_dir_all(folder)?;
        }
        // Only the contents are copied, so a read-only mark does not come along.
        let mut from = fs::File::open(source)?;
        let mut to = fs::File::create_new(&target)?;
        let written = io::copy(&mut from, &mut to).and_then(|size| to.sync_all().map(|()| size));
        if written.is_err() {
            drop(to);
            let _ = fs::remove_file(&target);
        }
        written
    }

    pub fn remove_document(&mut self, document: &str) -> Result<Changed> {
        let (application, path) = self.locate(document)?;
        let now = (self.outside.clock)();
        let change = self.db.transaction()?;
        change.execute("DELETE FROM documents WHERE id = ?1", params![document])?;
        touch(&change, &application, now)?;
        change.commit()?;
        let kept = self.recycle(vec![path]);
        Ok(Changed { application: self.get(&application)?, kept })
    }

    /// Where the file is, for opening it.
    pub fn document_path(&self, document: &str) -> Result<PathBuf> {
        let (_, relative) = self.locate(document)?;
        let path = self.dir.join(relative);
        if path.is_file() {
            Ok(path)
        } else {
            Err(Error::refused(format!("The file is not there: {}", path.display())))
        }
    }

    pub fn save_copy(&self, document: &str, destination: &Path) -> Result<()> {
        let source = self.document_path(document)?;
        self.refuse_inside_data(destination)?;
        fs::copy(source, destination)?;
        Ok(())
    }

    /// The app's own folder is never a place to write a copy or an export to.
    pub(crate) fn refuse_inside_data(&self, destination: &Path) -> Result<()> {
        let folder = destination.parent().map(fs::canonicalize).transpose()?;
        if folder.is_some_and(|folder| folder.starts_with(fs::canonicalize(&self.dir).unwrap_or_default())) {
            return Err(Error::refused("Choose a folder outside Tracker Data"));
        }
        Ok(())
    }

    fn locate(&self, document: &str) -> Result<(String, String)> {
        self.db
            .query_row("SELECT application_id, path FROM documents WHERE id = ?1", params![document], |row| {
                Ok((row.get(0)?, row.get(1)?))
            })
            .optional()?
            .ok_or_else(|| Error::refused("That document no longer exists"))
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

fn touch(db: &rusqlite::Connection, application: &str, now: chrono::DateTime<chrono::Utc>) -> Result<()> {
    db.execute(
        "UPDATE applications SET updated_at = ?2 WHERE id = ?1",
        params![application, crate::store::stamp(now)],
    )?;
    Ok(())
}

fn check_pdf(source: &Path, name: &str) -> Result<()> {
    let refused = |reason: &str| Error::refused(format!("{name} was not attached. {reason}"));
    let unusable = "Only PDF files up to 30 MB can be added.";
    let details = fs::metadata(source).map_err(|_| refused("The file could not be read."))?;
    if !details.is_file() || details.len() > LARGEST {
        return Err(refused(unusable));
    }
    if details.len() == 0 {
        return Err(refused("The file is empty."));
    }
    let mut start = [0; 4];
    let read = fs::File::open(source).and_then(|mut file| file.read_exact(&mut start));
    if read.is_err() || &start != b"%PDF" {
        return Err(refused(unusable));
    }
    Ok(())
}

/// A file name Windows accepts, ending in `.pdf`, short enough for long paths.
pub(crate) fn safe_name(name: &str) -> String {
    let clean: String = name
        .chars()
        .map(|c| if c.is_control() || "<>:\"/\\|?*".contains(c) { '_' } else { c })
        .collect();
    let stem = clean.strip_suffix(".pdf").or_else(|| clean.strip_suffix(".PDF")).unwrap_or(&clean);
    let mut stem: String = stem.chars().take(100).collect();
    stem.truncate(stem.trim_end_matches([' ', '.']).len());
    let device = stem.split('.').next().unwrap_or_default().to_ascii_uppercase();
    let reserved = matches!(device.as_str(), "CON" | "PRN" | "AUX" | "NUL")
        || (device.len() == 4 && (device.starts_with("COM") || device.starts_with("LPT")) && device.ends_with(|c: char| c.is_ascii_digit()));
    if stem.is_empty() || reserved {
        stem.insert(0, '_');
    }
    format!("{stem}.pdf")
}
