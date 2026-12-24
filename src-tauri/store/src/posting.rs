//! The posting printed to a PDF when a link is read. It waits in the app's own temporary
//! folder, outside the working folder, until the form is saved or closed.

use std::fs::{self, OpenOptions};
use std::io::ErrorKind;
use std::path::Path;

use serde::Serialize;

use crate::job_folder::job_name;
use crate::{Error, Result, Store};

/// The longest name the posting gets, ending included.
const NAME_CHARS: usize = 80;

/// What Save did with the posting.
#[derive(Debug, PartialEq, Serialize)]
#[serde(tag = "kind", content = "name", rename_all = "snake_case")]
pub enum Posting {
    /// Copied into the job folder under this name.
    Placed(String),
    /// A file with this name is in the job folder already; it was kept and nothing written.
    AlreadyThere(String),
}

/// Whether `name` is one of the app's own printed postings.
fn is_print(name: &str) -> bool {
    name.starts_with("form-") && name.ends_with(".pdf")
}

impl Store {
    /// Puts the printed posting into the job's folder as `[City] Job title.pdf`, unless that
    /// name is there already, then removes the print. A job without its folder gets nothing.
    pub fn place_posting(&self, id: &str, printed: &Path) -> Result<Posting> {
        let app = self.get(id)?;
        let folder = self.folder_path(id)?;
        if !folder.is_dir() {
            return Err(Error::refused("The job folder is not there, so the posting PDF was not saved"));
        }
        let name = job_name(&app, NAME_CHARS, ".pdf");
        let taken = fs::read_dir(&folder)?
            .filter_map(|entry| entry.ok())
            .any(|entry| entry.file_name().to_string_lossy().eq_ignore_ascii_case(&name));
        let placed = if taken {
            Posting::AlreadyThere(name)
        } else {
            let mut from = fs::File::open(printed)?;
            let target = folder.join(&name);
            match OpenOptions::new().write(true).create_new(true).open(&target) {
                Ok(mut to) => {
                    if let Err(failed) = std::io::copy(&mut from, &mut to) {
                        drop(to);
                        let _ = fs::remove_file(&target);
                        return Err(failed.into());
                    }
                    Posting::Placed(name)
                }
                Err(e) if e.kind() == ErrorKind::AlreadyExists => Posting::AlreadyThere(name),
                Err(e) => return Err(e.into()),
            }
        };
        let _ = fs::remove_file(printed);
        Ok(placed)
    }
}

/// Removes printed postings left in the app's temporary folder, and nothing else there.
pub fn clear_postings(temp: &Path) {
    let Ok(entries) = fs::read_dir(temp) else { return };
    for entry in entries.filter_map(|entry| entry.ok()) {
        let is_file = entry.file_type().is_ok_and(|kind| kind.is_file());
        if is_file && is_print(&entry.file_name().to_string_lossy()) {
            let _ = fs::remove_file(entry.path());
        }
    }
}
