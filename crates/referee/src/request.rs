use ed25519_dalek::{Signature, VerifyingKey};
use prost::Message;
use sha2::{Digest, Sha256};
use vyrds_proto::signing::{Call, signed_bytes};
use vyrds_proto::v1;

use crate::error::RefereeError;
use crate::record::{
    GAME_ID_LEN, GameId, GameRecord, HASH_LEN, JOIN_SECRET_LEN, MAX_HANDLE_LEN, MAX_NAME_LEN,
    PUBLIC_KEY_LEN, SIGNATURE_LEN,
};

/// The SHA-256 of some bytes: how a join secret and a ruleset are stored.
pub fn sha256(bytes: &[u8]) -> [u8; HASH_LEN] {
    Sha256::digest(bytes).into()
}

/// The body of a call made for a seat that already exists.
pub trait SeatBody: Message + Default {
    /// The call whose name is signed with this body.
    const CALL: Call;

    fn game_id(&self) -> &[u8];

    fn seat(&self) -> u32;

    /// The limits of the body's own fields.
    fn check(&self) -> Result<(), RefereeError> {
        Ok(())
    }
}

impl SeatBody for v1::MakeMoveBody {
    const CALL: Call = Call::MakeMove;

    fn game_id(&self) -> &[u8] {
        &self.game_id
    }

    fn seat(&self) -> u32 {
        self.seat
    }
}

impl SeatBody for v1::SyncGameBody {
    const CALL: Call = Call::SyncGame;

    fn game_id(&self) -> &[u8] {
        &self.game_id
    }

    fn seat(&self) -> u32 {
        self.seat
    }
}

impl SeatBody for v1::WatchGameBody {
    const CALL: Call = Call::WatchGame;

    fn game_id(&self) -> &[u8] {
        &self.game_id
    }

    fn seat(&self) -> u32 {
        self.seat
    }
}

impl SeatBody for v1::SetKnockHandleBody {
    const CALL: Call = Call::SetKnockHandle;

    fn game_id(&self) -> &[u8] {
        &self.game_id
    }

    fn seat(&self) -> u32 {
        self.seat
    }

    fn check(&self) -> Result<(), RefereeError> {
        if self.handle.len() > MAX_HANDLE_LEN {
            return Err(RefereeError::HandleTooLong {
                length: self.handle.len(),
                limit: MAX_HANDLE_LEN,
            });
        }
        Ok(())
    }
}

/// A request for a seat whose lengths are checked and whose body is read,
/// from the very bytes that were signed. The signature is not yet checked:
/// that needs the seat's stored key.
#[derive(Clone)]
pub struct SeatRequest<B> {
    pub game: GameId,
    pub body: B,
    payload: Vec<u8>,
    signature: [u8; SIGNATURE_LEN],
}

impl<B: SeatBody> SeatRequest<B> {
    /// Checks the signature with the key stored for the seat the body
    /// names, and returns that seat.
    pub fn verify(&self, record: &GameRecord) -> Result<usize, RefereeError> {
        let no_seat = RefereeError::NoSuchSeat {
            seat: self.body.seat(),
        };
        let Ok(seat) = usize::try_from(self.body.seat()) else {
            return Err(no_seat);
        };
        let Some(taken) = record.seats.get(seat) else {
            return Err(no_seat);
        };
        verify(B::CALL, &taken.public_key, &self.payload, &self.signature)?;
        Ok(seat)
    }
}

/// Reads a request made for a seat: the signature must be 64 bytes, the
/// payload must be the call's body, and the body must name a game id of 16
/// bytes and keep its own limits. No game is looked up for this.
pub fn read_seat_request<B: SeatBody>(
    signed: Option<&v1::SignedPayload>,
) -> Result<SeatRequest<B>, RefereeError> {
    let (payload, signature) = lengths_checked(signed)?;
    let body = B::decode(payload).map_err(|_| RefereeError::UnreadableBody {
        call: B::CALL.name(),
    })?;
    let game = game_id(body.game_id())?;
    body.check()?;
    Ok(SeatRequest {
        game,
        body,
        payload: payload.to_vec(),
        signature,
    })
}

/// A request to take a seat, with its lengths checked and its signature
/// verified under the key it names.
#[derive(Clone)]
pub struct JoinRequest {
    pub game: GameId,
    pub join_secret: [u8; JOIN_SECRET_LEN],
    pub public_key: [u8; PUBLIC_KEY_LEN],
    pub name: Vec<u8>,
}

/// Reads a join request and proves that the joiner holds the key in its
/// body. No game is looked up for this.
pub fn read_join(signed: Option<&v1::SignedPayload>) -> Result<JoinRequest, RefereeError> {
    let (payload, signature) = lengths_checked(signed)?;
    let body = v1::JoinGameBody::decode(payload).map_err(|_| RefereeError::UnreadableBody {
        call: Call::JoinGame.name(),
    })?;
    let game = game_id(&body.game_id)?;
    let join_secret =
        <[u8; JOIN_SECRET_LEN]>::try_from(body.join_secret.as_slice()).map_err(|_| {
            RefereeError::JoinSecretLength {
                length: body.join_secret.len(),
            }
        })?;
    let public_key =
        <[u8; PUBLIC_KEY_LEN]>::try_from(body.public_key.as_slice()).map_err(|_| {
            RefereeError::KeyLength {
                length: body.public_key.len(),
            }
        })?;
    if body.name.len() > MAX_NAME_LEN {
        return Err(RefereeError::NameTooLong {
            length: body.name.len(),
            limit: MAX_NAME_LEN,
        });
    }
    verify(Call::JoinGame, &public_key, payload, &signature)?;
    Ok(JoinRequest {
        game,
        join_secret,
        public_key,
        name: body.name,
    })
}

fn lengths_checked(
    signed: Option<&v1::SignedPayload>,
) -> Result<(&[u8], [u8; SIGNATURE_LEN]), RefereeError> {
    let signed = signed.ok_or(RefereeError::NoPayload)?;
    let signature = <[u8; SIGNATURE_LEN]>::try_from(signed.signature.as_slice()).map_err(|_| {
        RefereeError::SignatureLength {
            length: signed.signature.len(),
        }
    })?;
    Ok((&signed.payload, signature))
}

fn game_id(bytes: &[u8]) -> Result<GameId, RefereeError> {
    <[u8; GAME_ID_LEN]>::try_from(bytes)
        .map(GameId)
        .map_err(|_| RefereeError::GameIdLength {
            length: bytes.len(),
        })
}

/// Strict Ed25519 verification of a call's signed bytes. Key bytes that are
/// no key at all fail like a signature that does not match.
fn verify(
    call: Call,
    public_key: &[u8; PUBLIC_KEY_LEN],
    payload: &[u8],
    signature: &[u8; SIGNATURE_LEN],
) -> Result<(), RefereeError> {
    let key = VerifyingKey::from_bytes(public_key).map_err(|_| RefereeError::BadSignature)?;
    key.verify_strict(
        &signed_bytes(call, payload),
        &Signature::from_bytes(signature),
    )
    .map_err(|_| RefereeError::BadSignature)
}
