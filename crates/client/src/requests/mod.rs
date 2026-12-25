//! The requests a seat makes, built and signed.
//!
//! Each is the bytes of the call's body message and the seat key's Ed25519
//! signature over the bytes the wire contract defines for that call. The
//! server verifies the signature over the bytes it receives and reads the
//! body from those same bytes, so nothing here is encoded twice.
//!
//! A join is signed by the key its own body names, which proves the joiner
//! holds it.
//!
//! This module does no I/O and draws no random bytes.

mod error;

use ed25519_dalek::{Signer, SigningKey};
use prost::Message;
use vyrds_proto::signing::{Call, signed_bytes};
use vyrds_proto::v1;
use vyrds_rules::Move;

use crate::invite::JOIN_SECRET_LEN;
use crate::keys::GameId;

pub use error::RequestError;

/// The request to take a seat, or to take again the seat this key already
/// holds. `name` is the player's name as the players encrypt it.
pub fn join(
    key: &SigningKey,
    game_id: &GameId,
    join_secret: &[u8; JOIN_SECRET_LEN],
    name: &[u8],
) -> v1::SignedPayload {
    let body = v1::JoinGameBody {
        game_id: game_id.to_vec(),
        join_secret: join_secret.to_vec(),
        public_key: key.verifying_key().to_bytes().to_vec(),
        name: name.to_vec(),
    };
    signed(key, Call::JoinGame, &body)
}

/// The request to play a move that follows `move_number` accepted moves.
pub fn make_move(
    key: &SigningKey,
    game_id: &GameId,
    seat: u32,
    move_number: u32,
    mv: &Move,
) -> Result<v1::SignedPayload, RequestError> {
    let body = v1::MakeMoveBody {
        game_id: game_id.to_vec(),
        seat,
        move_number,
        r#move: Some(v1::Move::try_from(mv)?),
    };
    Ok(signed(key, Call::MakeMove, &body))
}

/// The request for the game as the seat sees it.
pub fn sync(key: &SigningKey, game_id: &GameId, seat: u32) -> v1::SignedPayload {
    let body = v1::SyncGameBody {
        game_id: game_id.to_vec(),
        seat,
    };
    signed(key, Call::SyncGame, &body)
}

/// The request to follow the game.
pub fn watch(key: &SigningKey, game_id: &GameId, seat: u32) -> v1::SignedPayload {
    let body = v1::WatchGameBody {
        game_id: game_id.to_vec(),
        seat,
    };
    signed(key, Call::WatchGame, &body)
}

/// The request to register, replace or, with no bytes, clear the seat's
/// knock handle.
pub fn set_knock_handle(
    key: &SigningKey,
    game_id: &GameId,
    seat: u32,
    handle: &[u8],
) -> v1::SignedPayload {
    let body = v1::SetKnockHandleBody {
        game_id: game_id.to_vec(),
        seat,
        handle: handle.to_vec(),
    };
    signed(key, Call::SetKnockHandle, &body)
}

fn signed(key: &SigningKey, call: Call, body: &impl Message) -> v1::SignedPayload {
    let payload = body.encode_to_vec();
    let signature = key.sign(&signed_bytes(call, &payload));
    v1::SignedPayload {
        signature: signature.to_bytes().to_vec(),
        payload,
    }
}
