//! What Dart can call. `flutter_rust_bridge` reads this module and writes
//! both sides of the binding from it.
//!
//! - [`link`]: connect to a server, make a root secret, read an invite,
//!   open a game and join one.
//! - [`seat`]: one seat in one game: its snapshot, the stream of snapshots,
//!   the preview and the four moves.
//! - [`values`]: the game and the answers as plain data.
//! - [`error`]: the one error that crosses to Dart.
//!
//! Every submodule is public because the generated code names each item by
//! its full path.

pub mod error;
pub mod link;
pub mod seat;
pub mod values;

pub use error::{BridgeError, BridgeErrorKind};
