use crate::board::{Placement, Tile};
use crate::scoring::Play;

/// What a player does with a turn.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Move {
    /// Put tiles from the rack on the board.
    Place(Vec<Placement>),
    /// Swap tiles of the rack for tiles from the bag.
    Exchange(Vec<Tile>),
    Pass,
    /// Give up the game. It needs no turn, and it ends the game for
    /// every player.
    Resign,
}

/// What an accepted move did.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    Placed {
        play: Play,
        /// How many tiles the mover drew afterwards.
        drawn: usize,
    },
    Exchanged {
        count: usize,
    },
    Passed,
    Resigned,
}
