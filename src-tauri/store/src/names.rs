//! What a job's folder is called, and making it under `Job`.

use std::fs;
use std::io::ErrorKind;
use std::path::Path;

use crate::folder::JOB;
use crate::Application;

const COMPANY_CHARS: usize = 50;
const JOB_CHARS: usize = 80;
/// The longest folder path made, so a file name still fits under Word's limit of 218.
const LONGEST_PATH: usize = 160;
/// Words Windows keeps for devices, which cannot name a folder.
const RESERVED: [&str; 22] = [
    "CON", "PRN", "AUX", "NUL", "COM1", "COM2", "COM3", "COM4", "COM5", "COM6", "COM7", "COM8", "COM9", "LPT1",
    "LPT2", "LPT3", "LPT4", "LPT5", "LPT6", "LPT7", "LPT8", "LPT9",
];
/// What to do when a folder with the job's name is already there.
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum IfThere {
    /// Leave it to be offered, unless another job has it; then make one marked with the date.
    Offer,
    /// Make one marked with the date.
    New,
}

/// The company folder to use: one already there in any case, or the safe name.
pub(crate) fn company_folder(working: &Path, app: &Application) -> String {
    let wanted = safe(&app.company, COMPANY_CHARS);
    fs::read_dir(working.join(JOB))
        .ok()
        .and_then(|entries| {
            entries
                .filter_map(|entry| entry.ok())
                .map(|entry| entry.file_name().to_string_lossy().into_owned())
                .find(|name| name.to_lowercase() == wanted.to_lowercase())
        })
        .unwrap_or(wanted)
}

/// `[City] Job name`, cut to `most` characters before `suffix`.
pub(crate) fn job_name(app: &Application, most: usize, suffix: &str) -> String {
    let named = if app.city.is_empty() { app.job_title.clone() } else { format!("[{}] {}", app.city, app.job_title) };
    format!("{}{suffix}", safe(&named, most.saturating_sub(suffix.chars().count()).max(8)))
}

/// How long the job's folder name may be in this company folder.
pub(crate) fn room(working: &Path, company: &str) -> usize {
    let base = working.join(JOB).join(company);
    LONGEST_PATH.saturating_sub(base.to_string_lossy().chars().count() + 1).clamp(16, JOB_CHARS)
}

/// The job's folder without a date mark, relative to the working folder.
pub(crate) fn plain(working: &Path, app: &Application) -> String {
    let company = company_folder(working, app);
    format!("{JOB}/{company}/{}", job_name(app, room(working, &company), ""))
}

/// The end of the `n`th folder with one name: none, then " (DD-MM-YYYY)", then with " 2" and on.
pub(crate) fn suffix(n: usize, mark: &str) -> String {
    match n {
        0 => String::new(),
        1 => format!(" ({mark})"),
        n => format!(" ({mark}) {n}"),
    }
}

/// Makes `Job/company/[City] Job name`, or with " (DD-MM-YYYY)", then " 2", when that is taken,
/// and returns it relative to the working folder. Never takes over a folder already there.
pub(crate) fn make(working: &Path, app: &Application, mark: &str, used: &[String], if_there: IfThere) -> std::io::Result<Option<String>> {
    let company = company_folder(working, app);
    let most = room(working, &company);
    let base = working.join(JOB).join(&company);
    fs::create_dir_all(&base)?;
    for n in 0..100 {
        let job = job_name(app, most, &suffix(n, mark));
        let relative = format!("{JOB}/{company}/{job}");
        match fs::create_dir(base.join(&job)) {
            Ok(()) => return Ok(Some(relative)),
            Err(error) if error.kind() == ErrorKind::AlreadyExists => {
                // A folder with this name that is nobody's is offered, not passed over.
                if n == 0 && if_there == IfThere::Offer && !used.contains(&relative.to_lowercase()) {
                    return Ok(None);
                }
            }
            Err(error) => return Err(error),
        }
    }
    Ok(None)
}

/// A name Windows accepts: forbidden characters become "_", no trailing dot or space, no
/// device name, at most `most` characters.
fn safe(name: &str, most: usize) -> String {
    let replaced: String =
        name.chars().map(|c| if c.is_control() || r#"<>:"/\|?*"#.contains(c) { '_' } else { c }).collect();
    let cut: String = replaced.trim().chars().take(most).collect();
    let mut cut = cut.trim_end_matches([' ', '.']).to_string();
    if cut.is_empty() {
        cut = "_".into();
    }
    let stem = cut.split('.').next().unwrap_or_default().trim_end();
    if RESERVED.iter().any(|word| word.eq_ignore_ascii_case(stem)) {
        cut.push('_');
    }
    cut
}
