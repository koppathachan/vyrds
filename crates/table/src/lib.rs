//! The Vyrds table: the game as one seat, or a watcher, last saw it, and
//! the preview of a move.
//!
//! It is what the device core of a host uses, and what the Vyrds client
//! uses: a view goes in, as a message or as the bytes a channel carried,
//! and plain values come out. The crate has no transport: no gRPC, no TLS,
//! no async runtime and no key. It does no I/O and draws no random bytes;
//! one test scans its sources and another its dependency tree to keep it
//! so.
//!
//! - [`Table::read`] and [`Table::read_bytes`] turn a view into a
//!   [`Table`], with the game's id and its ruleset ([`read_ruleset`],
//!   [`read_ruleset_bytes`]). A view is untrusted input: one that cannot be
//!   the game is refused with a [`ViewError`], and nothing here panics on
//!   one.
//! - The caller gives the function that reads a seat's name from the bytes
//!   the view carries for it. The client's decrypts them; a host passes its
//!   own, or one that knows no name. A name the function does not know is
//!   unknown, never a refusal.
//! - [`Table::snapshot`] gives the [`Snapshot`]: plain values a screen can
//!   show. A view without a rack, as a host shows to someone who holds no
//!   seat, reads into a snapshot with an empty rack.
//! - [`Table::preview`] scores a placement with the rules crate before it
//!   is sent, or gives the [`Refusal`] the referee would give. The reason,
//!   the word, the cell and the sentence come from the wire contract's own
//!   table, the one the referee answers with.
//! - [`Table::preview_message`] gives the same preview as a `MovePreview`
//!   message, and [`Table::preview_bytes`] takes the bytes of a `Move` and
//!   gives the bytes of a `MovePreview`, so a host's bridge carries both
//!   without reading them.

mod error;
mod preview;
mod refusal;
mod snapshot;
mod view;

pub use error::ViewError;
pub use preview::Preview;
pub use refusal::{Refusal, RefusalReason};
pub use snapshot::{GAME_ID_LEN, GameId, LastMove, MoveKind, Phase, SeatSnapshot, Snapshot};
pub use view::{Table, read_ruleset, read_ruleset_bytes};
