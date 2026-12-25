use std::io;
use std::path::PathBuf;

use thiserror::Error;

use crate::format::RulesetProblem;

/// Why a ruleset file cannot be used. The message names the file.
#[derive(Debug, Error)]
pub enum RulesetFileError {
    #[error("cannot read {}: {cause}", .path.display())]
    Unreadable { path: PathBuf, cause: io::Error },
    #[error("{}: {problem}", .path.display())]
    Invalid {
        path: PathBuf,
        problem: RulesetProblem,
    },
}
