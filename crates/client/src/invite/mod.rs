//! The invite to a game: what one player gives another so that they can
//! take a seat and read each other's names.
//!
//! Its text is `vyrds1.` followed by 80 bytes in URL-safe base64 without
//! padding: the game id (16), the join secret (32) and the name key (32).
//! The join secret comes from the server. The name key is made by the
//! client that opened the game and never reaches the server. The server's
//! address is not in an invite: it is a setting of the app.
//!
//! This module does no I/O and draws no random bytes.

mod error;

use std::fmt;
use std::str::FromStr;

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;

use crate::keys::{GAME_ID_LEN, GameId};
use crate::names::{NAME_KEY_LEN, NameKey};

pub use error::InviteError;

/// The first characters of every invite text.
pub const PREFIX: &str = "vyrds1.";

/// The bytes of a join secret.
pub const JOIN_SECRET_LEN: usize = 32;

/// The bytes an invite text carries after its prefix.
pub const INVITE_LEN: usize = GAME_ID_LEN + JOIN_SECRET_LEN + NAME_KEY_LEN;

/// What a player needs to take a seat in a game and to read the names.
///
/// The debug output shows no field: the join secret and the name key are
/// secrets of the players.
#[derive(Clone, PartialEq, Eq)]
pub struct Invite {
    pub game_id: GameId,
    pub join_secret: [u8; JOIN_SECRET_LEN],
    pub name_key: NameKey,
}

impl fmt::Debug for Invite {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Invite").finish_non_exhaustive()
    }
}

impl fmt::Display for Invite {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut bytes = Vec::with_capacity(INVITE_LEN);
        bytes.extend_from_slice(&self.game_id);
        bytes.extend_from_slice(&self.join_secret);
        bytes.extend_from_slice(&self.name_key);
        write!(f, "{PREFIX}{}", URL_SAFE_NO_PAD.encode(bytes))
    }
}

impl FromStr for Invite {
    type Err = InviteError;

    /// Reads what `Display` writes. Spaces and line ends around the text
    /// are dropped, as a pasted text often has them.
    fn from_str(text: &str) -> Result<Invite, InviteError> {
        let encoded = text
            .trim()
            .strip_prefix(PREFIX)
            .ok_or(InviteError::Prefix)?;
        let bytes = URL_SAFE_NO_PAD
            .decode(encoded)
            .map_err(|_| InviteError::NotBase64)?;
        let wrong_length = InviteError::Length { bytes: bytes.len() };
        let (game_id, rest) = bytes
            .split_first_chunk::<GAME_ID_LEN>()
            .ok_or(wrong_length)?;
        let (join_secret, rest) = rest
            .split_first_chunk::<JOIN_SECRET_LEN>()
            .ok_or(wrong_length)?;
        let name_key = <&NameKey>::try_from(rest).map_err(|_| wrong_length)?;
        Ok(Invite {
            game_id: *game_id,
            join_secret: *join_secret,
            name_key: *name_key,
        })
    }
}
