//! What a seat signs: the tag of the wire contract, a zero byte, the name
//! of the call, a zero byte, and the bytes of the call's body message.
//!
//! The name of the call is signed, so a payload signed for one call is not
//! a valid request for another. This module holds no key and checks no
//! signature; the client signs these bytes and the server verifies them.
//!
//! [`signed_payload`] builds the payload of a call with a signing function
//! the caller gives, so whoever holds a seat's key signs with the Ed25519
//! library it has.

use prost::Message;

use crate::v1;

/// The first bytes of everything a seat signs.
pub const TAG: &[u8] = b"vyrds.v1";

/// The bytes of a seat's Ed25519 signature.
pub const SIGNATURE_LEN: usize = 64;

const SEPARATOR: u8 = 0;

/// A call made for a seat, which carries a signed payload.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Call {
    JoinGame,
    MakeMove,
    SyncGame,
    WatchGame,
    SetKnockHandle,
}

impl Call {
    pub const ALL: [Call; 5] = [
        Call::JoinGame,
        Call::MakeMove,
        Call::SyncGame,
        Call::WatchGame,
        Call::SetKnockHandle,
    ];

    /// The name that is signed: the name of the call in `GameService`.
    pub const fn name(self) -> &'static str {
        match self {
            Call::JoinGame => "JoinGame",
            Call::MakeMove => "MakeMove",
            Call::SyncGame => "SyncGame",
            Call::WatchGame => "WatchGame",
            Call::SetKnockHandle => "SetKnockHandle",
        }
    }
}

/// The bytes a seat signs for a call: [`TAG`], a zero byte, the name of the
/// call, a zero byte, and `payload`, the bytes of the call's body message
/// exactly as they are sent.
pub fn signed_bytes(call: Call, payload: &[u8]) -> Vec<u8> {
    let name = call.name().as_bytes();
    let mut bytes = Vec::with_capacity(
        TAG.len()
            .saturating_add(name.len())
            .saturating_add(payload.len())
            .saturating_add(2),
    );
    bytes.extend_from_slice(TAG);
    bytes.push(SEPARATOR);
    bytes.extend_from_slice(name);
    bytes.push(SEPARATOR);
    bytes.extend_from_slice(payload);
    bytes
}

/// The signed payload of a call: the bytes of `body`, and the signature
/// `sign` gives over the [`signed_bytes`] of the call and those bytes.
///
/// `sign` is the seat key's Ed25519 signature of the bytes it is handed.
/// The key stays with the caller.
pub fn signed_payload<B: Message>(
    call: Call,
    body: &B,
    sign: impl FnOnce(&[u8]) -> [u8; SIGNATURE_LEN],
) -> v1::SignedPayload {
    let payload = body.encode_to_vec();
    let signature = sign(&signed_bytes(call, &payload));
    v1::SignedPayload {
        signature: signature.to_vec(),
        payload,
    }
}
