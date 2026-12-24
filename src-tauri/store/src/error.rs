use std::fmt;

/// Every error carries a message a person can act on.
#[derive(Debug)]
pub enum Error {
    /// The request was refused and nothing changed.
    Refused(String),
    /// Saving needs a working folder to make the job's folder in. Nothing was saved.
    NoWorkingFolder,
    /// A folder with the job's name is there and belongs to no job, relative to the working
    /// folder. Nothing was saved: the user decides whether to use it.
    SameNamed(Box<crate::SameNamed>),
    /// Windows refused to make the job's folder, for this reason. Nothing was saved.
    FolderNotMade(String),
    /// The database file cannot be read. It was not touched.
    Damaged,
    Database(rusqlite::Error),
    Io(std::io::Error),
}

pub type Result<T> = std::result::Result<T, Error>;

impl Error {
    pub(crate) fn refused(message: impl Into<String>) -> Self {
        Error::Refused(message.into())
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Refused(message) => f.write_str(message),
            Error::NoWorkingFolder => f.write_str("Choose your working folder first"),
            Error::FolderNotMade(reason) => write!(f, "The job folder could not be made, so nothing was saved. Windows said: {reason}"),
            Error::SameNamed(same) => write!(f, "{} belongs to no job", same.folder.replace('/', "\\")),
            Error::Damaged => f.write_str("The database can’t be read. Nothing was changed."),
            Error::Database(e) => write!(f, "The database could not be used: {e}"),
            Error::Io(e) => write!(f, "A file could not be used: {e}"),
        }
    }
}

impl std::error::Error for Error {}

impl From<rusqlite::Error> for Error {
    fn from(e: rusqlite::Error) -> Self {
        Error::Database(e)
    }
}

impl From<std::io::Error> for Error {
    fn from(e: std::io::Error) -> Self {
        Error::Io(e)
    }
}
