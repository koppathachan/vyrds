use std::io;
use std::path::PathBuf;

use thiserror::Error;
use vyrds_rules::RulesetError;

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

/// What is wrong with the text of a ruleset file.
#[derive(Debug, Error)]
pub enum RulesetProblem {
    #[error("not a ruleset in JSON: {0}")]
    BadJson(serde_json::Error),
    #[error("format {found} is not supported, only format 1")]
    UnsupportedFormat { found: u64 },
    #[error("the legend symbol {symbol:?} is not one character")]
    LegendSymbol { symbol: String },
    /// A board row (zero-based) uses a symbol the legend does not explain.
    #[error(
        "board row {} uses the cell symbol {symbol:?}, which the legend lacks",
        .row.saturating_add(1)
    )]
    UnknownSymbol { symbol: char, row: usize },
    #[error("the letter {letter:?} is not one character")]
    Letter { letter: String },
    #[error(transparent)]
    Unplayable(#[from] RulesetError),
}
