use std::io;
use std::path::PathBuf;

use thiserror::Error;
use vyrds_lexicon::WordError;

use crate::sources::SourceError;

/// Why the command line cannot be used.
#[derive(Clone, Debug, PartialEq, Eq, Error)]
pub enum OptionsError {
    #[error("no command was given; try --help")]
    NoCommand,
    #[error("{command} is not a command; try --help")]
    UnknownCommand { command: String },
    #[error("{option} is not an option of build; try --help")]
    UnknownOption { option: String },
    #[error("{option} needs a value after it")]
    MissingValue { option: &'static str },
    #[error("build needs {option}")]
    MissingOption { option: &'static str },
    #[error("--version needs a number from 0 to 4294967295 in plain digits, not {value}")]
    BadVersion { value: String },
}

/// Why no word list was built.
#[derive(Debug, Error)]
pub enum BuildError {
    #[error(transparent)]
    Options(#[from] OptionsError),
    #[error("cannot read {}: {cause}", .path.display())]
    Unreadable { path: PathBuf, cause: io::Error },
    #[error(transparent)]
    Source(#[from] SourceError),
    #[error(transparent)]
    Words(#[from] WordError),
    #[error("{} does not end in a file name that is text", .path.display())]
    OutName { path: PathBuf },
    #[error("cannot write {}: {cause}", .path.display())]
    Unwritable { path: PathBuf, cause: io::Error },
    #[error("the result cannot be printed: {0}")]
    Output(io::Error),
}
