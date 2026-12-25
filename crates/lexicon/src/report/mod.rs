//! The record a "report this word" action writes: one line of text with
//! four fields, `1<TAB>add<TAB>ZEN<TAB>1`.
//!
//! A report holds a word and the list it was judged by, and nothing that
//! could connect the word to a person or to a game.

mod error;

use std::fmt;

use crate::identity::version_from_text;
use crate::word_list::check_word;

pub use error::ReportError;

/// The record format number this crate writes and reads.
pub const RECORD_FORMAT: &str = "1";

/// What a report asks for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ReportRequest {
    /// The list lacks this word and should have it.
    Add,
    /// The list has this word and should not.
    Remove,
}

impl ReportRequest {
    fn as_str(self) -> &'static str {
        match self {
            ReportRequest::Add => "add",
            ReportRequest::Remove => "remove",
        }
    }

    fn from_field(field: &str) -> Option<ReportRequest> {
        match field {
            "add" => Some(ReportRequest::Add),
            "remove" => Some(ReportRequest::Remove),
            _ => None,
        }
    }
}

impl fmt::Display for ReportRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// One report: a request, a word, and the version of the word list the word
/// was judged by.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct WordReport {
    request: ReportRequest,
    word: String,
    list_version: u32,
}

impl WordReport {
    /// Makes a report. The word must have 2 to 15 letters, `A` to `Z` in
    /// upper case only, so it can carry no other text.
    pub fn new(
        request: ReportRequest,
        word: &str,
        list_version: u32,
    ) -> Result<WordReport, ReportError> {
        check_word(word)?;
        Ok(WordReport {
            request,
            word: word.to_owned(),
            list_version,
        })
    }

    pub fn request(&self) -> ReportRequest {
        self.request
    }

    pub fn word(&self) -> &str {
        &self.word
    }

    pub fn list_version(&self) -> u32 {
        self.list_version
    }

    /// The report as one line, without a line end.
    pub fn to_line(&self) -> String {
        format!(
            "{RECORD_FORMAT}\t{}\t{}\t{}",
            self.request, self.word, self.list_version
        )
    }

    /// Reads a line without its line end. Only the exact shape that
    /// [`to_line`](Self::to_line) writes is taken.
    pub fn from_line(line: &str) -> Result<WordReport, ReportError> {
        let fields: Vec<&str> = line.split('\t').collect();
        let &[format, request, word, version] = fields.as_slice() else {
            return Err(ReportError::FieldCount {
                found: fields.len(),
            });
        };
        if format != RECORD_FORMAT {
            return Err(ReportError::UnknownFormat {
                found: format.to_owned(),
            });
        }
        let request =
            ReportRequest::from_field(request).ok_or_else(|| ReportError::UnknownRequest {
                found: request.to_owned(),
            })?;
        let list_version = version_from_text(version).ok_or_else(|| ReportError::BadVersion {
            found: version.to_owned(),
        })?;
        WordReport::new(request, word, list_version)
    }
}
