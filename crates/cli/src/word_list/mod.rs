//! The word list file: one word per line. Lines are trimmed and upper-cased,
//! and blank lines are skipped.

mod error;

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use vyrds_rules::Lexicon;

pub use error::{WordListError, WordListProblem};

/// The words of a word list file, as a lexicon for the rules crate.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct WordList {
    words: BTreeSet<String>,
}

impl WordList {
    /// Reads the text of a word list. A line that holds anything but one
    /// word of letters is refused with its one-based line number.
    pub fn parse(text: &str) -> Result<WordList, WordListProblem> {
        let mut words = BTreeSet::new();
        for (index, line) in text.lines().enumerate() {
            let word = line.trim();
            if word.is_empty() {
                continue;
            }
            if !word.chars().all(char::is_alphabetic) {
                return Err(WordListProblem::NotOneWord {
                    line: index.saturating_add(1),
                });
            }
            words.insert(word.to_uppercase());
        }
        Ok(WordList { words })
    }

    pub fn len(&self) -> usize {
        self.words.len()
    }

    pub fn is_empty(&self) -> bool {
        self.words.is_empty()
    }

    pub fn contains(&self, word: &str) -> bool {
        self.words.contains(word)
    }
}

impl Lexicon for WordList {
    fn contains(&self, word: &str) -> bool {
        self.words.contains(word)
    }
}

/// Reads a word list file.
pub fn load(path: &Path) -> Result<WordList, WordListError> {
    let text = fs::read_to_string(path).map_err(|cause| WordListError::Unreadable {
        path: path.to_owned(),
        cause,
    })?;
    WordList::parse(&text).map_err(|problem| WordListError::Invalid {
        path: path.to_owned(),
        problem,
    })
}
