//! The root secret of a player and the key of one seat.
//!
//! A root secret is 32 random bytes that stay on the player's devices. Each
//! game gets its own Ed25519 key, worked out from the root secret and the
//! game id:
//!
//! ```text
//! seat seed = HKDF-SHA256(key = root secret, salt = none,
//!                         info = "vyrds seat key v1" || game id), 32 bytes
//! seat key  = the Ed25519 key with that seed
//! ```
//!
//! The same root secret and game id always give the same key, so any device
//! that holds the root secret can go on with a game. The formula is frozen:
//! changing it would lock every player out of their running games.
//!
//! This module does no I/O and draws no random bytes.

mod error;

use std::fmt;

use ed25519_dalek::SigningKey;
use hkdf::Hkdf;
use sha2::Sha256;
use zeroize::{Zeroize, Zeroizing};

pub use error::KeyError;

/// The bytes of a game id.
pub const GAME_ID_LEN: usize = 16;

/// The bytes of a root secret.
pub const ROOT_SECRET_LEN: usize = 32;

/// The first bytes of the info a seat key is derived with; the game id
/// follows them.
pub const SEAT_KEY_INFO: &[u8] = b"vyrds seat key v1";

const SEED_LEN: usize = 32;

/// Which game: the 16 random bytes the server drew for it.
pub type GameId = [u8; GAME_ID_LEN];

/// A player's root secret. It is never sent anywhere; only keys derived
/// from it leave this module.
///
/// The debug output never shows the bytes, and they are overwritten when
/// the value is dropped.
#[derive(Clone)]
pub struct RootSecret([u8; ROOT_SECRET_LEN]);

impl RootSecret {
    /// A root secret from 32 bytes that came from a good random source, or
    /// from where the app keeps it.
    pub fn from_bytes(bytes: [u8; ROOT_SECRET_LEN]) -> RootSecret {
        RootSecret(bytes)
    }

    /// The bytes, for the app to keep in its key store.
    pub fn to_bytes(&self) -> [u8; ROOT_SECRET_LEN] {
        self.0
    }
}

impl fmt::Debug for RootSecret {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("RootSecret").finish_non_exhaustive()
    }
}

impl Drop for RootSecret {
    fn drop(&mut self) {
        self.0.zeroize();
    }
}

/// The key of the seat this root secret holds in a game.
pub fn seat_key(root: &RootSecret, game_id: &GameId) -> Result<SigningKey, KeyError> {
    let mut seed = Zeroizing::new([0u8; SEED_LEN]);
    Hkdf::<Sha256>::new(None, &root.0)
        .expand_multi_info(&[SEAT_KEY_INFO, game_id], seed.as_mut_slice())
        .map_err(|_| KeyError::SeedLength { length: SEED_LEN })?;
    Ok(SigningKey::from_bytes(&seed))
}
