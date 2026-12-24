//! Every rule about records, documents, CSV, dates and backups lives here.
//! The app's commands call [`Store`] one to one, and the tests drive the same calls.

mod dates;
mod error;
mod folder;
mod record;
mod schema;
mod store;

pub use error::{Error, Result};
pub use folder::{ExistingData, FolderPreview, Opened, Places};
pub use record::{Application, NewApplication};
pub use store::{Clock, Store, DATABASE_FILE};
