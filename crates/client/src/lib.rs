//! The Vyrds game client: what an app puts behind its own bridge to play
//! on a Vyrds server.
//!
//! What an app uses:
//!
//! - [`RootSecret`]: the 32 bytes a player's seats come from. The app keeps
//!   it; it is never sent.
//! - [`Connection`]: the link to a server over TLS that trusts one given
//!   certificate. It opens games.
//! - [`Invite`]: what one player gives another, as a short text.
//! - [`Session`]: one seat in one game: join, sync, watch, preview, place,
//!   exchange, pass, resign, the knock handle and the word list.
//! - [`Snapshot`], [`Preview`], [`Refusal`] and [`MoveOutcome`]: the game
//!   and the answers as plain values.
//!
//! The crate is a pure core and a thin transport. [`keys`], [`invite`],
//! [`names`] and [`requests`] do no I/O, read no clock and draw no random
//! bytes; a test scans their sources to keep it so. [`transport`] is the
//! only module that does I/O, and [`session`] ties the others together and
//! is the only one that asks the operating system for random bytes.
//!
//! The snapshot and the preview are the crate `vyrds-table`, which this
//! crate holds no copy of; [`table`] is that crate under its old path. A
//! program that reads views it carried over its own channel uses that
//! crate alone and builds no transport.

pub mod invite;
pub mod keys;
pub mod names;
pub mod requests;
pub mod session;
pub mod transport;

pub use vyrds_table as table;

pub use invite::{Invite, InviteError};
pub use keys::{GameId, KeyError, RootSecret, seat_key};
pub use names::{NameError, NameKey};
pub use requests::RequestError;
pub use session::{Connection, MoveOutcome, Session, SessionError, Watch};
pub use table::{
    LastMove, MoveKind, Phase, Preview, Refusal, RefusalReason, SeatSnapshot, Snapshot, Table,
    ViewError,
};
pub use transport::{LinkError, StatusKind, TlsTransport, Transport, ViewStream};
