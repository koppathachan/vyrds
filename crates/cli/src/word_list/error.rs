use std::io;
use std::path::PathBuf;

use thiserror::Error;

/// Why a word list file cannot be used. The message names the file.
#[derive(Debug, Error)]
pub enum WordListError {
    #[error("cannot read {}: {cause}", .path.display())]
    Unreadable { path: PathBuf, cause: io::Error },
    #[error("{}: {problem}", .path.display())]
    Invalid {
        path: PathBuf,
        problem: WordListProblem,
    },
}

/// What is wrong with the text of a word list.
#[derive(Clone, Debug, PartialEq, Eq, Error)]
pub enum WordListProblem {
    #[error("line {line} is not one word of letters")]
    NotOneWord { line: usize },
}
