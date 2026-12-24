//! The game: racks, turns, moves, replay and the end.
//!
//! A game is the fold of its seed and its moves. A refused move changes
//! nothing.

mod error;
mod moves;
mod result;
mod state;

pub use error::{MoveError, ReplayError, StartError};
pub use moves::{Move, Outcome};
pub use result::GameResult;
pub use state::Game;
