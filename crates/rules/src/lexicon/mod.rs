//! The word list, as the rules see it: something that can be asked whether
//! a word is in it. The rules crate ships no words of its own.

use std::collections::{BTreeSet, HashSet};
use std::hash::BuildHasher;

/// The caller's word list.
///
/// A word is asked for as it reads on the board: the letters of the ruleset,
/// which are upper-case in the classic tile set.
pub trait Lexicon {
    fn contains(&self, word: &str) -> bool;
}

impl Lexicon for BTreeSet<String> {
    fn contains(&self, word: &str) -> bool {
        BTreeSet::contains(self, word)
    }
}

impl<S: BuildHasher> Lexicon for HashSet<String, S> {
    fn contains(&self, word: &str) -> bool {
        HashSet::contains(self, word)
    }
}
