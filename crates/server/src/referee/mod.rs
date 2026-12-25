//! The referee: every decision of the server, with no I/O.
//!
//! It is given a stored game and a request and gives back plain values:
//! what to store, what to answer, and whom to knock. It reads no clock, no
//! file, no socket and no database, and it draws no random bytes; a test
//! scans this folder to keep it so.
//!
//! - [`read_join`] and [`read_seat_request`] check lengths and read a
//!   signed payload from the bytes that were signed.
//! - [`open`], [`join`], [`make_move`], [`sync`], [`watch`], [`view`] and
//!   [`set_knock_handle`] decide.
//! - [`Table`] is a stored game folded through the rules crate; every
//!   answer is built from one.
//! - [`refusal_for`] maps a refusal of the rules crate to its wire reason;
//!   it is the wire contract's table, which the client previews with too.
//!
//! Mapping a [`RefereeError`] to a transport status belongs to the service.

mod decide;
mod error;
mod record;
mod request;
mod table;

pub use decide::{
    Decision, Opened, OpeningBytes, Watched, join, make_move, open, ruleset_message,
    set_knock_handle, sync, view, watch,
};
pub use error::RefereeError;
pub use record::{
    Change, GAME_ID_LEN, GameId, GameRecord, HASH_LEN, JOIN_SECRET_LEN, MAX_HANDLE_LEN,
    MAX_NAME_LEN, PUBLIC_KEY_LEN, SEED_LEN, SIGNATURE_LEN, SeatRecord, StoredGame, StoredMove,
};
pub use request::{JoinRequest, SeatBody, SeatRequest, read_join, read_seat_request, sha256};
pub use table::{Knock, Table};
pub use vyrds_proto::refusal::{malformed, not_started, refusal_for, stale};
