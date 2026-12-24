//! Every rule about records, documents, CSV, dates and backups lives here.
//! The app's commands call [`Store`] one to one, and the tests drive the same calls.

mod backups;
mod change;
mod checks;
mod dates;
mod earlier;
mod copy;
mod documents;
mod templates;
mod error;
mod export;
mod find;
mod folder;
mod job_folder;
mod overview;
mod posting;
mod record;
mod schema;
mod store;

pub use backups::BackupState;
pub use checks::LIMITS;
pub use change::{ChangePreview, ChangeReport, How, Step};
pub use copy::{Added, Copied};
pub use documents::Document;
pub use templates::{TemplateFile, TemplateGroup, TemplatePick, Templates, CATEGORIES};
pub use error::{Error, Result};
pub use find::{Counts, Found, Query, SORTS};
pub use folder::{Area, FolderPreview, Opened, Places, Sidebar, WindowPlace};
pub use job_folder::{Connected, FolderFile, JobFolder, SameNamed};
pub use posting::{clear_postings, Posting};
pub use overview::{Day, Outlier, Overview, PerDay};
pub use record::{Application, Event, Fields, STATUSES};
pub use store::{Outside, Store, DATABASE_FILE};
