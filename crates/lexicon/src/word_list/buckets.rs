use std::cmp::Ordering;
use std::iter::Peekable;
use std::slice::ChunksExact;

use super::{MAX_WORD_LEN, MIN_WORD_LEN};

const BUCKETS: usize = MAX_WORD_LEN - MIN_WORD_LEN + 1;

/// The words in memory: one run of bytes per word length, each holding its
/// words back to back in sorted order. Only the letters `A` to `Z` are held.
#[derive(Clone, Default, PartialEq, Eq)]
pub(super) struct Buckets {
    by_length: [Vec<u8>; BUCKETS],
}

impl Buckets {
    fn bucket(&self, letters: usize) -> Option<&Vec<u8>> {
        self.by_length.get(letters.checked_sub(MIN_WORD_LEN)?)
    }

    /// Adds a word of 2 to 15 letters that sorts after every word of its
    /// length already held.
    pub(super) fn push(&mut self, word: &[u8]) {
        let bucket = word
            .len()
            .checked_sub(MIN_WORD_LEN)
            .and_then(|index| self.by_length.get_mut(index));
        if let Some(bucket) = bucket {
            bucket.extend_from_slice(word);
        }
    }

    pub(super) fn len(&self) -> usize {
        self.by_length
            .iter()
            .zip(MIN_WORD_LEN..)
            .map(|(bucket, letters)| bucket.len() / letters)
            .sum()
    }

    pub(super) fn contains(&self, word: &[u8]) -> bool {
        let letters = word.len();
        let Some(bucket) = self.bucket(letters) else {
            return false;
        };
        let mut low = 0;
        let mut high = bucket.len() / letters;
        while low < high {
            let middle = low + (high - low) / 2;
            let Some(held) = bucket.get(middle * letters..(middle + 1) * letters) else {
                return false;
            };
            match held.cmp(word) {
                Ordering::Less => low = middle + 1,
                Ordering::Greater => high = middle,
                Ordering::Equal => return true,
            }
        }
        false
    }

    pub(super) fn words(&self) -> Words<'_> {
        Words {
            heads: self
                .by_length
                .iter()
                .zip(MIN_WORD_LEN..)
                .map(|(bucket, letters)| bucket.chunks_exact(letters).peekable())
                .collect(),
        }
    }
}

/// The words of a list in sorted order, whatever their length.
#[derive(Clone, Debug)]
pub struct Words<'a> {
    heads: Vec<Peekable<ChunksExact<'a, u8>>>,
}

impl<'a> Iterator for Words<'a> {
    type Item = &'a str;

    fn next(&mut self) -> Option<&'a str> {
        let mut least: Option<(usize, &'a [u8])> = None;
        for (index, head) in self.heads.iter_mut().enumerate() {
            if let Some(&word) = head.peek()
                && least.is_none_or(|(_, held)| word < held)
            {
                least = Some((index, word));
            }
        }
        let (index, _) = least?;
        let word = self.heads.get_mut(index)?.next()?;
        std::str::from_utf8(word).ok()
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let left = self.heads.iter().map(ExactSizeIterator::len).sum();
        (left, Some(left))
    }
}

impl ExactSizeIterator for Words<'_> {}
