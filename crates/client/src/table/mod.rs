//! The table: the game as the seat last saw it, and the preview of a move.
//!
//! - [`Table::read`] turns a view the server sent into a [`Table`]. The
//!   server's bytes are untrusted: a view that cannot be the game is
//!   refused with a [`ViewError`], and nothing here panics on one.
//! - [`Table::snapshot`] gives the [`Snapshot`]: plain values an app can
//!   show, with the names already decrypted, or unknown.
//! - [`Table::preview`] scores a placement with the rules crate before it
//!   is sent, or gives the [`Refusal`] the server would give. The reason,
//!   the word, the cell and the sentence come from the wire contract's own
//!   table, the one the server answers with.
//!
//! This module does no I/O and draws no random bytes.

mod error;
mod preview;
mod refusal;
mod snapshot;
mod view;

pub use error::ViewError;
pub use preview::Preview;
pub use refusal::{Refusal, RefusalReason};
pub use snapshot::{LastMove, MoveKind, Phase, SeatSnapshot, Snapshot};
pub use view::{Table, read_ruleset};
