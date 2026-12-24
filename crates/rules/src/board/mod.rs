//! The board: cells by coordinate, tiles, and the rules a placement must
//! meet before it can be scored.

mod cell;
mod error;
mod grid;
mod placement;
mod tile;

pub use cell::Cell;
pub use error::PlacementError;
pub use grid::Board;
pub use placement::{FormedWord, WordTile, words_formed};
pub use tile::{PlacedTile, Placement, Tile};
