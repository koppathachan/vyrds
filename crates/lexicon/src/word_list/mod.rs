//! The word list: its words in memory, and the one file they are written to
//! and read from.
//!
//! The file is a 17-byte header and a Brotli stream:
//!
//! | Bytes | Field |
//! |---|---|
//! | 8 | [`MAGIC`] |
//! | 1 | The format number, [`FORMAT`] |
//! | 4 | The list version, little-endian |
//! | 4 | The word count, little-endian |
//! | rest | The body, compressed |
//!
//! The body, decompressed, is the sorted words with shared prefixes removed:
//! for each word one byte that says how many leading letters it takes from
//! the word before it (0 to 14), then its other letters as `A` to `Z`.

mod buckets;
mod error;
mod format;

use std::fmt;

use vyrds_rules::Lexicon;

use crate::identity::ListId;
use buckets::Buckets;

pub use buckets::Words;
pub use error::{FormatError, PinError, WordError};

/// The first eight bytes of every compiled word list.
pub const MAGIC: [u8; 8] = *b"VYRDSWL\0";

/// The format number this crate writes and reads.
pub const FORMAT: u8 = 1;

/// The bytes before the compressed body.
pub const HEADER_LEN: usize = 17;

/// The most bytes a body may decompress to.
pub const MAX_BODY_BYTES: usize = 16 * 1024 * 1024;

/// The fewest letters of a word: the rules never ask about a single letter.
pub const MIN_WORD_LEN: usize = 2;

/// The most letters of a word: no play forms a longer one on a 15-wide board.
pub const MAX_WORD_LEN: usize = 15;

/// Checks that a word can be in a word list: 2 to 15 letters, `A` to `Z` in
/// upper case only.
pub fn check_word(word: &str) -> Result<(), WordError> {
    if !word.bytes().all(|byte| byte.is_ascii_uppercase()) {
        return Err(WordError::NotLetters {
            word: word.to_owned(),
        });
    }
    if !(MIN_WORD_LEN..=MAX_WORD_LEN).contains(&word.len()) {
        return Err(WordError::BadLength {
            word: word.to_owned(),
            letters: word.len(),
        });
    }
    Ok(())
}

/// A word list with its version, its words and the bytes of its file.
///
/// Two lists are equal when their files are equal byte for byte.
#[derive(Clone, PartialEq, Eq)]
pub struct WordList {
    id: ListId,
    buckets: Buckets,
    file: Vec<u8>,
}

impl WordList {
    /// Makes a list from words that are already in upper case, in any
    /// order. A word given more than once is kept once. A word that
    /// [`check_word`] refuses stops the whole list.
    ///
    /// The file of the list is written here, with fixed compression
    /// settings: the same words and version give the same bytes every time.
    pub fn from_words<I, S>(version: u32, words: I) -> Result<WordList, WordError>
    where
        I: IntoIterator<Item = S>,
        S: AsRef<str>,
    {
        let mut words: Vec<S> = words.into_iter().collect();
        for word in &words {
            check_word(word.as_ref())?;
        }
        words.sort_unstable_by(|one, other| one.as_ref().cmp(other.as_ref()));
        words.dedup_by(|one, other| one.as_ref() == other.as_ref());

        let mut buckets = Buckets::default();
        let mut body = Vec::new();
        let mut previous: &[u8] = &[];
        for word in &words {
            let word = word.as_ref().as_bytes();
            buckets.push(word);
            format::write_word(&mut body, previous, word);
            previous = word;
        }
        let too_large = WordError::TooLarge {
            bytes: body.len(),
            limit: MAX_BODY_BYTES,
        };
        if body.len() > MAX_BODY_BYTES {
            return Err(too_large);
        }
        let count = u32::try_from(words.len()).map_err(|_| too_large)?;
        let file = format::write_file(version, count, &body)
            .map_err(|kind| WordError::Compression { kind })?;
        Ok(WordList {
            id: ListId::of_file(version, &file),
            buckets,
            file,
        })
    }

    /// Reads a compiled word list. Any bytes that are not a well-formed
    /// list are refused with the reason; none makes this panic.
    pub fn from_bytes(bytes: &[u8]) -> Result<WordList, FormatError> {
        let (header, body) = format::read_header(bytes)?;
        WordList::read(bytes, &header, body)
    }

    /// Reads a compiled word list that must be the one a pin names: the
    /// check for a download. The hash is compared before the body is opened.
    pub fn from_bytes_pinned(bytes: &[u8], pin: &ListId) -> Result<WordList, PinError> {
        let (header, body) = format::read_header(bytes)?;
        let found = ListId::of_file(header.version, bytes);
        if found != *pin {
            return Err(PinError::Mismatch {
                pinned: *pin,
                found,
            });
        }
        Ok(WordList::read(bytes, &header, body)?)
    }

    fn read(file: &[u8], header: &format::Header, body: &[u8]) -> Result<WordList, FormatError> {
        let buckets = format::read_body(body)?;
        let held = buckets.len();
        if u32::try_from(held) != Ok(header.count) {
            return Err(FormatError::CountMismatch {
                header: header.count,
                body: held,
            });
        }
        Ok(WordList {
            id: ListId::of_file(header.version, file),
            buckets,
            file: file.to_vec(),
        })
    }

    /// The file of this list: for a list that was read, the bytes read; for
    /// a list made from words, the bytes written then. Their SHA-256 is the
    /// hash of [`id`](Self::id).
    pub fn to_bytes(&self) -> Vec<u8> {
        self.file.clone()
    }

    /// The file of this list, without a copy.
    pub fn as_bytes(&self) -> &[u8] {
        &self.file
    }

    /// The version and the SHA-256 of the file.
    pub fn id(&self) -> ListId {
        self.id
    }

    pub fn version(&self) -> u32 {
        self.id.version
    }

    pub fn len(&self) -> usize {
        self.buckets.len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// True for a listed word asked in upper case. Lower case is not folded,
    /// and a word of another length or with any other character is not here.
    pub fn contains(&self, word: &str) -> bool {
        self.buckets.contains(word.as_bytes())
    }

    /// The words in sorted order, as the file holds them.
    pub fn words(&self) -> Words<'_> {
        self.buckets.words()
    }
}

impl Lexicon for WordList {
    fn contains(&self, word: &str) -> bool {
        WordList::contains(self, word)
    }
}

impl fmt::Debug for WordList {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("WordList")
            .field("id", &self.id.to_string())
            .field("words", &self.len())
            .field("bytes", &self.file.len())
            .finish()
    }
}
