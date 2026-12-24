use std::io;

use thiserror::Error;

use crate::ruleset_file::RulesetFileError;
use crate::table::TableError;
use crate::word_list::WordListError;

/// Why the options on the command line cannot be used.
#[derive(Clone, Debug, PartialEq, Eq, Error)]
pub enum OptionsError {
    #[error("{option} is not an option; try --help")]
    UnknownOption { option: String },
    #[error("{option} needs a value after it")]
    MissingValue { option: &'static str },
    #[error("--seed needs 64 hex digits")]
    BadSeed,
    #[error("--players needs 2, 3 or 4, not {value}")]
    BadPlayers { value: String },
}

/// Why the terminal game ended without a game played to the end of input.
#[derive(Debug, Error)]
pub enum LaunchError {
    #[error(transparent)]
    Options(#[from] OptionsError),
    #[error(transparent)]
    Ruleset(#[from] RulesetFileError),
    #[error(transparent)]
    Words(#[from] WordListError),
    #[error("the operating system gave no random seed: {0}")]
    Seed(getrandom::Error),
    #[error("the usage text cannot be written: {0}")]
    Output(io::Error),
    #[error(transparent)]
    Table(#[from] TableError),
}
