use std::io;
use std::path::PathBuf;

use thiserror::Error;

/// Why the store cannot be opened, read or written.
#[derive(Debug, Error)]
pub enum StoreError {
    #[error("the data folder {} cannot be made: {cause}", .path.display())]
    Folder { path: PathBuf, cause: io::Error },
    #[error("the database {} cannot be opened: {cause}", .path.display())]
    Open {
        path: PathBuf,
        cause: rusqlite::Error,
    },
    #[error(
        "the database {} has schema version {found}, and this server reads version {supported}",
        .path.display()
    )]
    NewerSchema {
        path: PathBuf,
        found: i64,
        supported: u32,
    },
    #[error(
        "the database {} has the unknown schema version {found}; this server reads version {supported}",
        .path.display()
    )]
    UnknownSchema {
        path: PathBuf,
        found: i64,
        supported: u32,
    },
    #[error("the database refused a statement: {0}")]
    Sqlite(#[from] rusqlite::Error),
    /// A stored value is not what the schema promises.
    #[error("the stored {what} cannot be read")]
    Corrupt { what: &'static str },
    #[error("the database connection was left unusable by an earlier failure")]
    Poisoned,
}
