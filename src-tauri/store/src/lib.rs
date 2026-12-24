//! Every rule about records, documents, CSV, dates and backups lives here.
//! The app's commands call [`Store`] one to one, and the tests drive the same calls.

mod backups;
mod change;
mod checks;
mod dates;
mod earlier;
mod documents;
mod error;
mod export;
mod find;
mod folder;
mod import;
mod job_folder;
mod overview;
mod record;
mod schema;
mod store;

pub use backups::BackupState;
pub use checks::LIMITS;
pub use change::{ChangePreview, ChangeReport, How, Step};
pub use documents::{Changed, Document, KINDS};
pub use error::{Error, Result};
pub use find::{Counts, Found, Query, SORTS};
pub use folder::{Area, ExistingData, FolderPreview, Opened, Places, Sidebar, WindowPlace};
pub use import::{ImportReport, ToCheck};
pub use job_folder::{Connected, FolderFile, JobFolder};
pub use overview::{Answer, Day, Flow, Outlier, Overview, PerDay, Wait, NO_REPLY_DAYS};
pub use record::{Application, Event, Fields, STATUSES};
pub use store::{Clock, Outside, Recycler, Store, DATABASE_FILE};
