//! From the three source texts to the words of a list.
//!
//! The base list is taken as published: each line is a word, in any case,
//! with or without one pair of double quotes, and a word that cannot be
//! played is dropped and counted. The additions and the removals are
//! Vyrds's own files and are held to stricter rules, so they cannot rot: a
//! line there either changes the list or stops the build.
//!
//! Nothing here reads a file. A source is a text and the label its errors
//! name it by.

mod error;

use std::collections::{BTreeMap, BTreeSet};

use vyrds_lexicon::word_list::{MAX_WORD_LEN, MIN_WORD_LEN};

pub use error::{SourceError, SourceProblem};

/// The text of one source file and the name its errors carry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Source<'a> {
    pub label: &'a str,
    pub text: &'a str,
}

/// The words the sources make.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Words {
    /// Base plus additions minus removals: upper case, sorted, each once.
    pub words: Vec<String>,
    /// How many base lines held a word of fewer than 2 or more than 15
    /// letters.
    pub dropped: usize,
}

/// Reads the base list, then the additions, then the removals, and stops at
/// the first line that breaks a rule.
pub fn read(
    base: Source<'_>,
    additions: Source<'_>,
    removals: Source<'_>,
) -> Result<Words, SourceError> {
    let mut words = BTreeSet::new();
    let mut dropped = 0usize;
    for (line, text) in numbered(base.text) {
        let word = letters(unquoted(text.trim())).map_err(|problem| base.error(line, problem))?;
        if playable(&word) {
            words.insert(word);
        } else {
            dropped = dropped.saturating_add(1);
        }
    }

    let mut added: BTreeMap<String, usize> = BTreeMap::new();
    for (line, text) in own_lines(additions.text) {
        let word = letters(text).map_err(|problem| additions.error(line, problem))?;
        let problem = if let Some(&first_line) = added.get(&word) {
            SourceProblem::Repeated {
                word: word.clone(),
                first_line,
            }
        } else if !playable(&word) {
            SourceProblem::AdditionLength {
                word: word.clone(),
                letters: word.len(),
            }
        } else if words.contains(&word) {
            SourceProblem::AdditionInBase { word: word.clone() }
        } else {
            added.insert(word, line);
            continue;
        };
        return Err(additions.error(line, problem));
    }

    let mut removed: BTreeMap<String, usize> = BTreeMap::new();
    for (line, text) in own_lines(removals.text) {
        let word = letters(text).map_err(|problem| removals.error(line, problem))?;
        let problem = if let Some(&first_line) = removed.get(&word) {
            SourceProblem::Repeated {
                word: word.clone(),
                first_line,
            }
        } else if added.contains_key(&word) {
            SourceProblem::InBothFiles { word: word.clone() }
        } else if !words.contains(&word) {
            SourceProblem::RemovalUnknown { word: word.clone() }
        } else {
            removed.insert(word, line);
            continue;
        };
        return Err(removals.error(line, problem));
    }

    words.extend(added.into_keys());
    for word in removed.keys() {
        words.remove(word);
    }
    Ok(Words {
        words: words.into_iter().collect(),
        dropped,
    })
}

impl Source<'_> {
    fn error(&self, line: usize, problem: SourceProblem) -> SourceError {
        SourceError {
            file: self.label.to_owned(),
            line,
            problem,
        }
    }
}

fn numbered(text: &str) -> impl Iterator<Item = (usize, &str)> {
    text.lines()
        .enumerate()
        .map(|(index, line)| (index.saturating_add(1), line))
}

/// The lines of a Vyrds file that hold a word: trimmed, without the empty
/// ones and without the comments.
fn own_lines(text: &str) -> impl Iterator<Item = (usize, &str)> {
    numbered(text)
        .map(|(line, text)| (line, text.trim()))
        .filter(|(_, text)| !text.is_empty() && !text.starts_with('#'))
}

/// A base line without its one pair of double quotes, if it has one.
fn unquoted(text: &str) -> &str {
    text.strip_prefix('"')
        .and_then(|rest| rest.strip_suffix('"'))
        .unwrap_or(text)
}

fn letters(text: &str) -> Result<String, SourceProblem> {
    if text.is_empty() || !text.bytes().all(|byte| byte.is_ascii_alphabetic()) {
        return Err(SourceProblem::NotAWord {
            text: text.to_owned(),
        });
    }
    Ok(text.to_ascii_uppercase())
}

fn playable(word: &str) -> bool {
    (MIN_WORD_LEN..=MAX_WORD_LEN).contains(&word.len())
}
