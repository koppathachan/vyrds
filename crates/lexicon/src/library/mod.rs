//! The library: the word lists a program has loaded, so that a new game
//! gets the newest one and a stored game gets exactly the one it pinned.

mod error;

use std::collections::BTreeMap;

use crate::identity::ListId;
use crate::word_list::WordList;

pub use error::LibraryError;

/// Loaded word lists, one per version.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Library {
    by_version: BTreeMap<u32, WordList>,
}

impl Library {
    pub fn new() -> Library {
        Library::default()
    }

    /// Takes a list. A list that is already held changes nothing. A list
    /// with the version of a held list and another hash is refused, and the
    /// held list stays.
    pub fn add(&mut self, list: WordList) -> Result<(), LibraryError> {
        match self.by_version.get(&list.version()) {
            Some(held) if held.id() == list.id() => Ok(()),
            Some(held) => Err(LibraryError::VersionTaken {
                held: held.id(),
                offered: list.id(),
            }),
            None => {
                self.by_version.insert(list.version(), list);
                Ok(())
            }
        }
    }

    /// The list with the highest version: what a new game starts with.
    pub fn newest(&self) -> Option<&WordList> {
        self.by_version.values().next_back()
    }

    /// Exactly the list a pin names, or nothing. A list with the pin's
    /// version and another hash is not it.
    pub fn get(&self, pin: &ListId) -> Option<&WordList> {
        self.by_version
            .get(&pin.version)
            .filter(|list| list.id() == *pin)
    }

    pub fn len(&self) -> usize {
        self.by_version.len()
    }

    pub fn is_empty(&self) -> bool {
        self.by_version.is_empty()
    }
}
