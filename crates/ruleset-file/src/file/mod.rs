//! A ruleset file on disk: read, parsed and validated in one step.

mod error;

use std::fs;
use std::path::Path;

use vyrds_rules::Ruleset;

use crate::format::parse;

pub use error::RulesetFileError;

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
