use thiserror::Error;

use crate::word_list::WordError;

/// Why a line is not a word report, or why a report cannot be made.
#[derive(Clone, Debug, PartialEq, Eq, Error)]
pub enum ReportError {
    #[error("a word report has 4 fields with one tab between them; this line has {found}")]
    FieldCount { found: usize },
    #[error("record format {found:?} is not supported, only format 1")]
    UnknownFormat { found: String },
    #[error("the request {found:?} is neither add nor remove")]
    UnknownRequest { found: String },
    #[error("the word cannot be reported: {0}")]
    Word(#[from] WordError),
    #[error("the list version {found:?} is not a number from 0 to 4294967295 in plain digits")]
    BadVersion { found: String },
}
