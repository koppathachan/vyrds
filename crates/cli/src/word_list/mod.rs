//! The word list file. It is either a compiled word list, which starts
//! with the magic of the lexicon crate, or text with one word per line.
//! Lines of text are trimmed and upper-cased, and blank lines are skipped.

mod error;

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use vyrds_lexicon::ListId;
use vyrds_lexicon::word_list::MAGIC;
use vyrds_rules::Lexicon;

pub use error::{WordListError, WordListProblem};

/// The words of a plain text word list, as a lexicon for the rules crate.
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

/// The words a game is judged by, from either kind of file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Words {
    /// A compiled word list, which has a version and a hash.
    Compiled(Box<vyrds_lexicon::WordList>),
    /// A plain text word list, which has neither.
    Text(WordList),
}

impl Words {
    /// Reads the bytes of a word list file. They are a compiled list when
    /// they start with its magic, and text otherwise.
    pub fn parse(bytes: &[u8]) -> Result<Words, WordListProblem> {
        if bytes.starts_with(&MAGIC) {
            let list = vyrds_lexicon::WordList::from_bytes(bytes)?;
            return Ok(Words::Compiled(Box::new(list)));
        }
        let text = std::str::from_utf8(bytes).map_err(|_| WordListProblem::NotText)?;
        Ok(Words::Text(WordList::parse(text)?))
    }

    /// The version and the hash of a compiled list; a plain text list has
    /// none.
    pub fn identity(&self) -> Option<ListId> {
        match self {
            Words::Compiled(list) => Some(list.id()),
            Words::Text(_) => None,
        }
    }

    pub fn len(&self) -> usize {
        match self {
            Words::Compiled(list) => list.len(),
            Words::Text(list) => list.len(),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn contains(&self, word: &str) -> bool {
        match self {
            Words::Compiled(list) => list.contains(word),
            Words::Text(list) => list.contains(word),
        }
    }
}

impl Lexicon for Words {
    fn contains(&self, word: &str) -> bool {
        Words::contains(self, word)
    }
}

/// Reads a word list file of either kind.
pub fn load(path: &Path) -> Result<Words, WordListError> {
    let bytes = fs::read(path).map_err(|cause| WordListError::Unreadable {
        path: path.to_owned(),
        cause,
    })?;
    Words::parse(&bytes).map_err(|problem| WordListError::Invalid {
        path: path.to_owned(),
        problem,
    })
}
