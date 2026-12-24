//! The Templates folder: the user's own files in four categories, copied into a job when
//! ticked. Categories are groupings only; nothing else is recorded about a template.

use std::fs;
use std::path::{Component, Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::copy::copy_into;
use crate::folder::TEMPLATES;
use crate::{Added, Error, Result, Store};

/// Each category's key and its folder in `Templates`.
pub const CATEGORIES: [(&str, &str); 4] =
    [("resume", "Resume"), ("cover_letter", "Cover letter"), ("certificates", "Certificates"), ("other", "Other")];

#[derive(Debug, Serialize)]
pub struct Templates {
    pub path: PathBuf,
    pub groups: Vec<TemplateGroup>,
}

#[derive(Debug, Serialize)]
pub struct TemplateGroup {
    pub key: String,
    pub label: String,
    /// By name, ignoring case.
    pub files: Vec<TemplateFile>,
}

#[derive(Debug, Serialize)]
pub struct TemplateFile {
    pub name: String,
    pub size: u64,
}

/// One ticked template, by its category and file name.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TemplatePick {
    pub category: String,
    pub name: String,
}

impl Templates {
    /// The picks whose template is still there; one removed since simply drops out.
    pub fn still_there(&self, picks: &[TemplatePick]) -> Vec<TemplatePick> {
        let there = |pick: &&TemplatePick| {
            self.groups.iter().any(|g| g.key == pick.category && g.files.iter().any(|f| f.name == pick.name))
        };
        picks.iter().filter(there).cloned().collect()
    }
}

/// Makes `Templates` and its category folders in the working folder, empty, when missing.
pub(crate) fn make_templates(working: &Path) -> std::io::Result<PathBuf> {
    let path = working.join(TEMPLATES);
    for (_, folder) in CATEGORIES {
        fs::create_dir_all(path.join(folder))?;
    }
    Ok(path)
}

impl Store {
    /// The templates by category, making the folders first if they are missing.
    pub fn templates(&self) -> Result<Templates> {
        let path = self.templates_folder()?;
        let groups = CATEGORIES
            .iter()
            .map(|(key, label)| {
                let mut files: Vec<TemplateFile> = fs::read_dir(path.join(label))
                    .map(|entries| entries.filter_map(|e| e.ok()).collect::<Vec<_>>())
                    .unwrap_or_default()
                    .into_iter()
                    .filter_map(|entry| {
                        let meta = entry.metadata().ok().filter(|m| m.is_file())?;
                        let name = entry.file_name().to_string_lossy().into_owned();
                        (!name.eq_ignore_ascii_case("desktop.ini") && !name.starts_with("~$")).then_some(TemplateFile { name, size: meta.len() })
                    })
                    .collect();
                files.sort_by_key(|file| file.name.to_lowercase());
                TemplateGroup { key: key.to_string(), label: label.to_string(), files }
            })
            .collect();
        Ok(Templates { path, groups })
    }

    /// The `Templates` folder, made if it is missing.
    pub fn templates_folder(&self) -> Result<PathBuf> {
        let working = self.working().ok_or(Error::NoWorkingFolder)?;
        Ok(make_templates(working)?)
    }

    /// Copies files into a category; the originals stay where they are.
    pub fn add_templates(&self, category: &str, sources: &[PathBuf]) -> Result<Added> {
        let folder = self.category_folder(category)?;
        copy_into(&folder, sources)
    }

    /// Copies ticked templates into a job's folder under their own names; a name taken there is
    /// numbered. A template that is gone is left out and named.
    pub fn add_from_templates(&self, id: &str, picks: &[TemplatePick]) -> Result<Added> {
        let folder = self.job_folder(id)?;
        if !folder.there {
            return Err(Error::refused("This job's folder is not there any more"));
        }
        let mut sources = Vec::new();
        let mut gone = Vec::new();
        for pick in picks {
            match self.template_path(&pick.category, &pick.name) {
                Ok(path) => sources.push(path),
                Err(_) => gone.push(pick.name.clone()),
            }
        }
        let mut added = copy_into(&folder.path, &sources)?;
        added.skipped.extend(gone);
        Ok(added)
    }

    /// Sends one template to the Recycle Bin.
    pub fn remove_template(&self, category: &str, name: &str) -> Result<()> {
        let path = self.template_path(category, name)?;
        (self.outside.recycle)(&path)
            .map_err(|_| Error::refused(format!("{name} could not be moved to the Recycle Bin, so it was kept")))
    }

    /// One template's file, never anything outside its category.
    pub fn template_path(&self, category: &str, name: &str) -> Result<PathBuf> {
        let folder = self.category_folder(category)?;
        let mut parts = Path::new(name).components();
        let (Some(Component::Normal(part)), None) = (parts.next(), parts.next()) else {
            return Err(Error::refused("That file is not a template"));
        };
        let path = folder.join(part);
        if !path.is_file() {
            return Err(Error::refused("That template is not there any more"));
        }
        Ok(path)
    }

    fn category_folder(&self, category: &str) -> Result<PathBuf> {
        let (_, label) = CATEGORIES.iter().find(|(key, _)| *key == category).ok_or_else(|| Error::refused("No such template category"))?;
        Ok(self.templates_folder()?.join(label))
    }
}
