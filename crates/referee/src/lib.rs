//! The Vyrds referee: every decision about a game, with no I/O.
//!
//! Any program that judges a game uses it: the Vyrds server behind its
//! gRPC service, or a host that carries views and moves over a channel of
//! its own. The referee is given a stored game and a request and gives back
//! plain values: what to store, what to answer, and whom to knock. The
//! caller stores and sends. The referee reads no clock, no file, no socket
//! and no database, and it draws no random bytes; a test scans its sources
//! to keep it so, and another keeps gRPC, TLS, SQLite and async runtimes
//! out of its dependency tree.
//!
//! - [`open`] makes the record of a new game from bytes the caller drew
//!   ([`OpeningBytes`]). It takes the count of games the caller stores and
//!   a cap; a host with no cap passes `u64::MAX`.
//! - [`read_join`] and [`read_seat_request`] check lengths and read a
//!   signed payload from the bytes that were signed.
//! - [`join`], [`make_move`], [`sync`], [`watch`], [`view`] and
//!   [`set_knock_handle`] decide. A [`Decision`] holds the [`Change`] to
//!   store, if any; [`Change::apply_to`] makes it on a record in memory.
//! - [`StoredGame`] is all a game is rebuilt from: its [`GameRecord`] and
//!   the bytes of its ruleset ([`ruleset_message`]). [`Table`] is a stored
//!   game folded through the rules crate; every answer is built from one.
//! - [`Knock`] names the seat to wake after a change. A game whose seats
//!   set no handle never asks for one.
//! - [`refusal_for`] maps a refusal of the rules crate to its wire reason;
//!   it is the wire contract's table, which a preview uses too.
//!
//! Every request for a seat is signed with that seat's key, and the
//! referee checks every signature: it has one way in. A host that already
//! knows who sent a move still signs for that seat with the key it made
//! for it, with `vyrds_proto::signing::signed_payload` and the Ed25519
//! library it has.
//!
//! Mapping a [`RefereeError`] to an answer of a transport belongs to the
//! caller.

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
