use std::io;

use thiserror::Error;

use crate::identity::ListId;

/// Why a word cannot go into a word list, or why the list cannot be written.
#[derive(Clone, Debug, PartialEq, Eq, Error)]
pub enum WordError {
    #[error("{word:?} is not made of the letters A to Z in upper case only")]
    NotLetters { word: String },
    #[error("{word} has {letters} letters; a word has 2 to 15")]
    BadLength { word: String, letters: usize },
    #[error("the words take {bytes} bytes before compression; a word list file holds {limit}")]
    TooLarge { bytes: usize, limit: usize },
    #[error("the word list cannot be compressed: {kind}")]
    Compression { kind: io::ErrorKind },
}

/// Why bytes are not a compiled word list.
///
/// Words are counted from 1 in the order of the file. Positions in the body
/// count its decompressed bytes from 0.
#[derive(Clone, Debug, PartialEq, Eq, Error)]
pub enum FormatError {
    #[error("the magic is wrong: this is not a compiled word list")]
    BadMagic,
    #[error("the header is cut short: it takes {need} bytes and {have} are there")]
    TruncatedHeader { need: usize, have: usize },
    #[error("format {found} is not supported, only format 1")]
    UnsupportedFormat { found: u8 },
    #[error("the body is cut short")]
    TruncatedBody,
    #[error("the body does not decompress")]
    BadCompression,
    #[error("{count} bytes follow the end of the body")]
    TrailingBytes { count: usize },
    #[error("the body decompresses to more than {limit} bytes")]
    BodyTooLarge { limit: usize },
    #[error(
        "byte {byte:#04x} at position {position} of the body is neither a prefix count nor a letter"
    )]
    BadByte { position: usize, byte: u8 },
    #[error("the body starts with a letter, not with a prefix count")]
    NoPrefix,
    #[error(
        "word {index} takes {prefix} letters from the word before it, which has only {previous}"
    )]
    PrefixTooLong {
        index: usize,
        prefix: usize,
        previous: usize,
    },
    #[error("word {index} has {letters} letters; a word has at least 2")]
    WordTooShort { index: usize, letters: usize },
    #[error("word {index} has more than 15 letters")]
    WordTooLong { index: usize },
    #[error("the words are out of order: word {index} sorts before the word before it")]
    OutOfOrder { index: usize },
    #[error("word {index} repeats the word before it")]
    Repeated { index: usize },
    #[error("the header says {header} words and the body holds {body}")]
    CountMismatch { header: u32, body: usize },
}

/// Why bytes are not the word list a pin names.
#[derive(Clone, Debug, PartialEq, Eq, Error)]
pub enum PinError {
    #[error(transparent)]
    Format(#[from] FormatError),
    #[error("the bytes are the list {found}, and the pin names {pinned}")]
    Mismatch { pinned: ListId, found: ListId },
}
