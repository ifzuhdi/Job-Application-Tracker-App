//! Copying files into a folder: never moving them, and never replacing anything there.

use std::fs::{self, File, OpenOptions};
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};

use serde::Serialize;

use crate::{Error, Result, Store};

/// One file copied in, under the name it got there.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Copied {
    /// The name it had where it came from.
    pub from: String,
    pub name: String,
    /// Whether its own name was taken, so it got " (2)" or the next number.
    pub numbered: bool,
}

/// What adding files did.
#[derive(Debug, Default, PartialEq, Serialize)]
pub struct Added {
    pub copied: Vec<Copied>,
    /// Names left out: folders, and files that are not there.
    pub skipped: Vec<String>,
}

impl Store {
    /// Copies files into a job's folder. The folder must be there; it is never made here.
    pub fn add_files(&self, id: &str, sources: &[PathBuf]) -> Result<Added> {
        copy_into(&self.existing_folder(id)?, sources)
    }
}

/// Copies each file into `folder`, the original left where it is. A taken name gets " (2)",
/// " (3)" before the ending. A name is only ever created new, so a file another program writes
/// at the same moment is never replaced either.
pub(crate) fn copy_into(folder: &Path, sources: &[PathBuf]) -> Result<Added> {
    let mut added = Added::default();
    for source in sources {
        let name = source.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        if !source.is_file() {
            added.skipped.push(name);
            continue;
        }
        added.copied.push(copy_one(source, folder, &name)?);
    }
    Ok(added)
}

fn copy_one(source: &Path, folder: &Path, name: &str) -> Result<Copied> {
    let mut from = File::open(source)?;
    let (stem, ending) = split(name);
    for n in 1..1000 {
        let candidate = if n == 1 { name.to_string() } else { format!("{stem} ({n}){ending}") };
        if !copy_new(&mut from, &folder.join(&candidate))? {
            continue;
        }
        return Ok(Copied { from: name.to_string(), name: candidate, numbered: n > 1 });
    }
    Err(Error::refused(format!("{name}: too many files with this name")))
}

/// Writes `from` to a new file at `to`; false when a file already has the name. create_new fails
/// for any file with it, in any case on Windows. A half-written file is removed.
pub(crate) fn copy_new(from: &mut File, to: &Path) -> io::Result<bool> {
    let mut file = match OpenOptions::new().write(true).create_new(true).open(to) {
        Ok(file) => file,
        Err(e) if e.kind() == ErrorKind::AlreadyExists => return Ok(false),
        Err(e) => return Err(e),
    };
    if let Err(e) = io::copy(from, &mut file) {
        drop(file);
        let _ = fs::remove_file(to);
        return Err(e);
    }
    Ok(true)
}

/// "Resume.pdf" as ("Resume", ".pdf"); a name without an ending, or starting with a dot, whole.
fn split(name: &str) -> (&str, &str) {
    match name.rfind('.') {
        Some(dot) if dot > 0 => (&name[..dot], &name[dot..]),
        _ => (name, ""),
    }
}
