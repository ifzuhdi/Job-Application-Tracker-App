//! Changing the working folder. The old folder is only read, until a move has put
//! everything in place; then its files go to the Recycle Bin.

use std::fs;
use std::os::windows::fs::FileTimesExt;
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use serde::{Deserialize, Serialize};

use crate::{Error, FolderPreview, Outside, Places, Result};

/// What happens to the records when the folder changes.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum How {
    /// Everything is copied, then the old files go to the Recycle Bin.
    Move,
    /// Everything is copied; the old folder stays as it is.
    Copy,
    /// An empty list in the new folder. Nothing is copied or removed.
    Fresh,
}

/// What a change would do, shown before the user starts it.
#[derive(Debug, Serialize)]
pub struct ChangePreview {
    #[serde(flatten)]
    pub folder: FolderPreview,
    /// Files in the current folder, all of which a copy takes.
    pub files: usize,
    pub bytes: u64,
}

/// How far a change has got.
#[derive(Debug, Clone, Copy, Serialize)]
pub struct Step {
    pub done: usize,
    pub total: usize,
    /// The new folder is in use and the old files are being recycled; it cannot be stopped.
    pub recycling: bool,
}

#[derive(Debug, Serialize)]
pub struct ChangeReport {
    pub working_folder: PathBuf,
    /// Files copied and compared with their originals.
    pub copied: usize,
    /// Old files sent to the Recycle Bin by a move.
    pub recycled: usize,
    /// Starting fresh found records already there and opened them.
    pub found_existing: bool,
    /// What did not go along, and why.
    pub left: Vec<String>,
}

/// Path, size and time of last change.
type File = (PathBuf, u64, Option<SystemTime>);

/// Everything under a folder, as paths relative to it.
#[derive(Default, PartialEq)]
struct Contents {
    folders: Vec<PathBuf>,
    files: Vec<File>,
    links: Vec<PathBuf>,
}

const STOPPED: &str = "Stopped. Your current folder is still in use.";

impl Places {
    /// The preview of a change to `picked`, or the reason it cannot be done.
    pub fn check_change(&self, picked: &Path, how: How) -> Result<ChangePreview> {
        let (_, folder, contents) = self.plan(picked, how)?;
        Ok(ChangePreview {
            folder,
            files: contents.files.len(),
            bytes: contents.files.iter().map(|file| file.1).sum(),
        })
    }

    /// Changes the working folder. The records must be closed. `progress` is told how far
    /// it has got, and stops the copy by returning false. The new folder is only remembered
    /// once everything is in place; until then the old one stays in use, untouched.
    pub fn change(
        &self,
        picked: &Path,
        how: How,
        outside: Outside,
        progress: &mut dyn FnMut(Step) -> bool,
    ) -> Result<ChangeReport> {
        let (old, preview, contents) = self.plan(picked, how)?;
        let new = preview.working_folder;
        if how == How::Fresh {
            drop(self.choose(picked, outside)?);
            return Ok(ChangeReport {
                working_folder: new,
                copied: 0,
                recycled: 0,
                found_existing: preview.existing.is_some(),
                left: Vec::new(),
            });
        }

        let mut made = Made::default();
        let copied = copy(&old, &new, &contents, &mut made, progress).and_then(|done| {
            // Anything added or saved since the copy started would be missing from it.
            if list(&old)? != contents {
                return Err(Error::refused("Files changed while they were being copied. Try again."));
            }
            // Looking over the old folder takes a moment, in which Stop may have been pressed.
            if !progress(copying(contents.files.len(), contents.files.len())) {
                return Err(Error::refused(STOPPED));
            }
            self.remember(&new)?;
            Ok(done)
        });
        let copied = match copied {
            Ok(done) => done,
            Err(error) => {
                made.clear_away();
                return Err(error);
            }
        };
        let mut left: Vec<String> = contents
            .links
            .iter()
            .map(|link| format!("{} is a link to another place, so it was not copied", link.display()))
            .collect();
        let recycled = match how {
            How::Move => recycle(&old, &contents, &copied, &outside, &mut left, progress),
            _ => 0,
        };
        Ok(ChangeReport { working_folder: new, copied: copied.len(), recycled, found_existing: false, left })
    }

    fn plan(&self, picked: &Path, how: How) -> Result<(PathBuf, FolderPreview, Contents)> {
        let old = self.working_folder().ok_or_else(|| Error::refused("Choose a working folder first"))?;
        apart(picked, &old)?;
        let preview = self.preview(picked)?;
        let new = &preview.working_folder;
        apart(new, &old)?;
        // A picked folder around the current one is fine when the app makes its own folder
        // there, but the folder actually used must not contain the current one.
        if resolved(&old).starts_with(&resolved(new)) {
            return Err(Error::refused("Choose a folder that does not contain your current folder."));
        }
        // Starting fresh leaves the old files alone, so it does not depend on reading them.
        let contents = match how {
            How::Move | How::Copy => list(&old)?,
            How::Fresh => Contents::default(),
        };
        if how != How::Fresh {
            let taken: Vec<String> = fs::read_dir(&old)?
                .filter_map(|entry| Some(entry.ok()?.file_name()))
                .filter(|name| !name.eq_ignore_ascii_case("desktop.ini") && new.join(name).symlink_metadata().is_ok())
                .map(|name| name.to_string_lossy().into_owned())
                .collect();
            if !taken.is_empty() {
                let items = if taken.len() == 1 { "an item named" } else { "items named" };
                return Err(Error::refused(format!(
                    "This folder already has {items} {}. Nothing was changed. Choose an empty folder.",
                    taken.join(" and ")
                )));
            }
        }
        Ok((old, preview, contents))
    }
}

/// Refuses the current folder itself and anything inside it.
fn apart(new: &Path, old: &Path) -> Result<()> {
    let (new, old) = (resolved(new), resolved(old));
    if new == old {
        Err(Error::refused("That is the folder you already use."))
    } else if new.starts_with(&old) {
        Err(Error::refused("Choose a folder outside your current folder."))
    } else {
        Ok(())
    }
}

/// The parts of a path with links and short names followed, lowercased as Windows ignores case.
fn resolved(path: &Path) -> Vec<String> {
    let real = path.ancestors().find_map(|folder| {
        let rest = path.strip_prefix(folder).ok()?;
        Some(fs::canonicalize(folder).ok()?.join(rest))
    });
    real.unwrap_or_else(|| path.to_path_buf())
        .components()
        .map(|c| c.as_os_str().to_string_lossy().to_lowercase())
        .collect()
}

fn list(root: &Path) -> Result<Contents> {
    let mut found = Contents::default();
    let mut waiting = vec![PathBuf::new()];
    while let Some(folder) = waiting.pop() {
        for entry in fs::read_dir(root.join(&folder))? {
            let entry = entry?;
            let path = folder.join(entry.file_name());
            let kind = entry.file_type()?;
            if kind.is_symlink() {
                found.links.push(path);
            } else if kind.is_dir() {
                found.folders.push(path.clone());
                waiting.push(path);
            } else {
                let data = entry.metadata()?;
                found.files.push((path, data.len(), data.modified().ok()));
            }
        }
    }
    found.folders.sort();
    found.files.sort();
    found.links.sort();
    Ok(found)
}

/// What a copy has created, so a failed one can be taken away again. Nothing else is removed.
#[derive(Default)]
struct Made {
    folders: Vec<PathBuf>,
    files: Vec<PathBuf>,
}

impl Made {
    fn folder(&mut self, folder: &Path) -> io::Result<()> {
        let missing: Vec<&Path> = folder.ancestors().take_while(|f| !f.exists()).collect();
        for folder in missing.into_iter().rev() {
            fs::create_dir(folder)?;
            self.folders.push(folder.to_path_buf());
        }
        Ok(())
    }

    fn clear_away(self) {
        for file in self.files {
            let _ = fs::remove_file(file);
        }
        // Newest first; one that has gained something else stays.
        for folder in self.folders.into_iter().rev() {
            let _ = fs::remove_dir(folder);
        }
    }
}

fn copying(done: usize, total: usize) -> Step {
    Step { done, total, recycling: false }
}

/// Copies every file and compares it with its original; returns those copied.
fn copy<'a>(
    old: &Path,
    new: &Path,
    contents: &'a Contents,
    made: &mut Made,
    progress: &mut dyn FnMut(Step) -> bool,
) -> Result<Vec<&'a File>> {
    let mut copied = Vec::new();
    made.folder(new)?;
    for folder in &contents.folders {
        made.folder(&new.join(folder))?;
    }
    let total = contents.files.len();
    for (done, entry) in contents.files.iter().enumerate() {
        let (file, _, changed) = entry;
        if !progress(copying(done, total)) {
            return Err(Error::refused(STOPPED));
        }
        let target = new.join(file);
        if target.file_name().is_some_and(|name| name.eq_ignore_ascii_case("desktop.ini")) && target.exists() {
            continue;
        }
        copy_file(&old.join(file), &target, *changed, made)
            .map_err(|error| Error::refused(format!("{} could not be copied. {}", file.display(), why(&error))))?;
        copied.push(entry);
    }
    if !progress(copying(total, total)) {
        return Err(Error::refused(STOPPED));
    }
    Ok(copied)
}

/// Sends the copied files to the Recycle Bin and removes the folders that leaves empty.
/// What cannot go stays where it is and is named. Returns how many went.
fn recycle(
    old: &Path,
    contents: &Contents,
    copied: &[&File],
    outside: &Outside,
    left: &mut Vec<String>,
    progress: &mut dyn FnMut(Step) -> bool,
) -> usize {
    let mut recycled = 0;
    for (done, (file, size, changed)) in copied.iter().copied().enumerate() {
        progress(Step { done, total: copied.len(), recycling: true });
        let path = old.join(file);
        // Saved again since it was copied: the newer version must stay.
        let as_copied = path.symlink_metadata().is_ok_and(|now| now.len() == *size && now.modified().ok() == *changed);
        if !as_copied {
            left.push(format!("{} changed after it was copied, so it was left where it was", file.display()));
        } else if (outside.recycle)(&path).is_err() {
            left.push(format!("{} could not be moved to the Recycle Bin, so it was left where it was", file.display()));
        } else {
            recycled += 1;
        }
    }
    progress(Step { done: copied.len(), total: copied.len(), recycling: true });
    // Saved there after the copy: nothing else would say it is still in the old folder.
    for (file, ..) in list(old).map(|now| now.files).unwrap_or_default() {
        if !contents.files.iter().any(|(known, ..)| *known == file) {
            left.push(format!("{} was added after the copy, so it was left where it was", file.display()));
        }
    }
    // `remove_dir` only takes empty folders. A working folder that is itself a link stays.
    let folders = contents.folders.iter().rev().map(|folder| old.join(folder));
    for folder in folders.chain([old.to_path_buf()]) {
        if folder.symlink_metadata().is_ok_and(|data| data.is_dir()) {
            let _ = fs::remove_dir(folder);
        }
    }
    recycled
}

fn copy_file(source: &Path, target: &Path, changed: Option<SystemTime>, made: &mut Made) -> io::Result<()> {
    let mut from = fs::File::open(source)?;
    let mut to = fs::File::create_new(target)?;
    made.files.push(target.to_path_buf());
    io::copy(&mut from, &mut to)?;
    // A document keeps the dates it had, not the day it was copied.
    let mut times = fs::FileTimes::new();
    if let Ok(created) = from.metadata()?.created() {
        times = times.set_created(created);
    }
    if let Some(changed) = changed {
        times = times.set_modified(changed);
    }
    to.set_times(times)?;
    to.sync_all()?;
    drop(to);
    if !same_contents(source, target)? {
        return Err(io::Error::other("The copy does not match the original."));
    }
    Ok(())
}

fn same_contents(a: &Path, b: &Path) -> io::Result<bool> {
    let (mut a, mut b) = (fs::File::open(a)?, fs::File::open(b)?);
    let (mut left, mut right) = (vec![0; 64 * 1024], vec![0; 64 * 1024]);
    loop {
        let read = a.read(&mut left)?;
        if read == 0 {
            return Ok(b.read(&mut right[..1])? == 0);
        }
        if b.read_exact(&mut right[..read]).is_err() || left[..read] != right[..read] {
            return Ok(false);
        }
    }
}

fn why(error: &io::Error) -> String {
    // Windows: in use by another program, or part of it locked.
    match error.raw_os_error() {
        Some(32 | 33) => "Another program has it open. Close it and try again.".into(),
        _ => error.to_string(),
    }
}
