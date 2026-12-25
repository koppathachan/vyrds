//! The identity of a word list: its version and the SHA-256 of its file.
//!
//! The text form is `<version>:<64 lower-case hex digits>`. It is what a
//! game is pinned to and what a download is checked against.

mod error;

use std::fmt;
use std::str::FromStr;

use sha2::{Digest, Sha256};

pub use error::ListIdError;

/// Which word list: the version its builder gave it and the SHA-256 of every
/// byte of its compiled file, header included.
///
/// Two lists with one version and two hashes are two lists; the hash decides.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ListId {
    pub version: u32,
    pub hash: [u8; 32],
}

impl ListId {
    /// The identity of a compiled file that says it holds `version`.
    pub fn of_file(version: u32, file: &[u8]) -> ListId {
        ListId {
            version,
            hash: Sha256::digest(file).into(),
        }
    }

    /// The hash alone, as 64 lower-case hex digits.
    pub fn hash_hex(&self) -> String {
        hash_hex(&self.hash)
    }
}

/// A hash as 64 lower-case hex digits.
pub fn hash_hex(hash: &[u8; 32]) -> String {
    hash.iter().map(|byte| format!("{byte:02x}")).collect()
}

/// Reads 64 lower-case hex digits back into a hash.
pub fn hash_from_hex(text: &str) -> Option<[u8; 32]> {
    let mut hash = [0u8; 32];
    let (pairs, rest) = text.as_bytes().as_chunks::<2>();
    if pairs.len() != hash.len() || !rest.is_empty() {
        return None;
    }
    for (byte, pair) in hash.iter_mut().zip(pairs) {
        let [high, low] = pair.map(lower_hex_digit);
        *byte = high? << 4 | low?;
    }
    Some(hash)
}

fn lower_hex_digit(digit: u8) -> Option<u8> {
    match digit {
        b'0'..=b'9' => Some(digit - b'0'),
        b'a'..=b'f' => Some(digit - b'a' + 10),
        _ => None,
    }
}

impl fmt::Display for ListId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}:{}", self.version, self.hash_hex())
    }
}

impl FromStr for ListId {
    type Err = ListIdError;

    /// Reads exactly what `Display` writes: the version in plain digits with
    /// no sign and no leading zero, and the hash in lower case. So one
    /// identity has one text, and texts can be compared as they are.
    fn from_str(text: &str) -> Result<ListId, ListIdError> {
        let (version, hash) = text.split_once(':').ok_or(ListIdError::NoColon)?;
        let version = version_from_text(version).ok_or_else(|| ListIdError::BadVersion {
            found: version.to_owned(),
        })?;
        let hash = hash_from_hex(hash).ok_or(ListIdError::BadHash {
            length: hash.chars().count(),
        })?;
        Ok(ListId { version, hash })
    }
}

/// Reads a list version written in plain digits: no sign, no space and no
/// leading zero.
pub fn version_from_text(text: &str) -> Option<u32> {
    let digits_only = !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit());
    let leading_zero = text.len() > 1 && text.starts_with('0');
    if !digits_only || leading_zero {
        return None;
    }
    text.parse().ok()
}
