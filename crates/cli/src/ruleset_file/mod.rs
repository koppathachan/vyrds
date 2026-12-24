//! The ruleset data file: JSON in format 1, described in `data/README.md`,
//! turned into the plain values the rules crate takes.

mod error;
mod format;

use std::fs;
use std::path::Path;

use vyrds_rules::Ruleset;

pub use error::{RulesetFileError, RulesetProblem};
pub use format::parse;

/// Reads and validates a ruleset file.
pub fn load(path: &Path) -> Result<Ruleset, RulesetFileError> {
    let text = fs::read_to_string(path).map_err(|cause| RulesetFileError::Unreadable {
        path: path.to_owned(),
        cause,
    })?;
    parse(&text)
        .and_then(|spec| Ok(Ruleset::new(spec)?))
        .map_err(|problem| RulesetFileError::Invalid {
            path: path.to_owned(),
            problem,
        })
}
