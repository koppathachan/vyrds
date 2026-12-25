//! The names of the players, encrypted between them so that the server
//! holds bytes it cannot read.
//!
//! A name is UTF-8 of at most 48 bytes. It is written as one length byte,
//! the name, and zero bytes up to 49 bytes, then encrypted with
//! XChaCha20-Poly1305 under the invite's name key, with a random 24-byte
//! nonce and the game id as associated data. The wire form is the nonce
//! followed by the ciphertext: 24 + 49 + 16 = 89 bytes for every name, so
//! the size says nothing about the name.
//!
//! Bytes that do not decrypt, because the key is another one, the bytes
//! were changed or they were made for another game, are an unknown name and
//! never an error.
//!
//! This module does no I/O and draws no random bytes: the nonce is given.

mod error;

use chacha20poly1305::aead::{Aead, KeyInit, Payload};
use chacha20poly1305::{Key, XChaCha20Poly1305, XNonce};
use zeroize::Zeroizing;

use crate::keys::GameId;

pub use error::NameError;

/// The bytes of a name key.
pub const NAME_KEY_LEN: usize = 32;

/// The most bytes of a name, as UTF-8.
pub const MAX_NAME_LEN: usize = 48;

/// The bytes of the nonce a name is encrypted with.
pub const NONCE_LEN: usize = 24;

/// The bytes of every encrypted name.
pub const SEALED_NAME_LEN: usize = NONCE_LEN + PADDED_LEN + TAG_LEN;

const PADDED_LEN: usize = 1 + MAX_NAME_LEN;
const TAG_LEN: usize = 16;

/// The key the players of one game encrypt their names with. It travels in
/// the invite and never reaches the server.
pub type NameKey = [u8; NAME_KEY_LEN];

/// Encrypts a name for the players of a game. The nonce must be 24 fresh
/// random bytes, never used before with this key.
pub fn seal(
    name: &str,
    key: &NameKey,
    game_id: &GameId,
    nonce: [u8; NONCE_LEN],
) -> Result<Vec<u8>, NameError> {
    let too_long = NameError::TooLong {
        bytes: name.len(),
        limit: MAX_NAME_LEN,
    };
    if name.len() > MAX_NAME_LEN {
        return Err(too_long);
    }
    let mut padded = Zeroizing::new(Vec::with_capacity(PADDED_LEN));
    padded.push(u8::try_from(name.len()).map_err(|_| too_long)?);
    padded.extend_from_slice(name.as_bytes());
    padded.resize(PADDED_LEN, 0);

    let ciphertext = XChaCha20Poly1305::new(&Key::from(*key))
        .encrypt(
            &XNonce::from(nonce),
            Payload {
                msg: padded.as_slice(),
                aad: game_id,
            },
        )
        .map_err(|_| NameError::Cipher)?;
    let mut sealed = Vec::with_capacity(SEALED_NAME_LEN);
    sealed.extend_from_slice(&nonce);
    sealed.extend_from_slice(&ciphertext);
    Ok(sealed)
}

/// Decrypts a name another holder of the invite encrypted for this game.
/// `None` is an unknown name: bytes of another size, bytes that do not
/// decrypt, or a plaintext that is not a padded name.
pub fn open(sealed: &[u8], key: &NameKey, game_id: &GameId) -> Option<String> {
    if sealed.len() != SEALED_NAME_LEN {
        return None;
    }
    let (nonce, ciphertext) = sealed.split_first_chunk::<NONCE_LEN>()?;
    let padded = Zeroizing::new(
        XChaCha20Poly1305::new(&Key::from(*key))
            .decrypt(
                &XNonce::from(*nonce),
                Payload {
                    msg: ciphertext,
                    aad: game_id,
                },
            )
            .ok()?,
    );
    if padded.len() != PADDED_LEN {
        return None;
    }
    let (length, rest) = padded.split_first()?;
    let (name, padding) = rest.split_at_checked(usize::from(*length))?;
    if padding.iter().any(|byte| *byte != 0) {
        return None;
    }
    String::from_utf8(name.to_vec()).ok()
}
