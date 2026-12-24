use std::error::Error;
use std::fmt;

use crate::board::{PlacementError, Tile};

/// Why a game cannot start.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StartError {
    /// A game needs two to four players.
    PlayerCount { players: usize },
    /// The ruleset has too few tiles to fill every rack.
    TooFewTiles { tiles: usize, needed: usize },
}

impl fmt::Display for StartError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            StartError::PlayerCount { players } => {
                write!(f, "a game needs two to four players, not {players}")
            }
            StartError::TooFewTiles { tiles, needed } => write!(
                f,
                "the ruleset has {tiles} tiles, and full racks need {needed}"
            ),
        }
    }
}

impl Error for StartError {}

/// Why a move is refused. The game is left exactly as it was.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MoveError {
    /// The game has ended.
    GameOver,
    /// The game has no player with this index.
    NoSuchPlayer { player: usize },
    /// It is another player's turn.
    NotYourTurn { to_move: usize },
    /// The placement breaks a board rule or forms a word the lexicon lacks.
    Placement(PlacementError),
    /// The move names more tiles than the mover's rack holds.
    TooManyTiles,
    /// The mover's rack does not hold this tile, or not as often as the move
    /// uses it.
    NotInRack { tile: Tile },
    /// An exchange names no tile.
    ExchangeEmpty,
    /// The bag holds fewer tiles than an exchange needs.
    BagTooLow { bag: usize, needed: usize },
}

impl fmt::Display for MoveError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            MoveError::GameOver => write!(f, "the game is over"),
            MoveError::NoSuchPlayer { player } => write!(f, "the game has no player {player}"),
            MoveError::NotYourTurn { to_move } => write!(f, "it is player {to_move}'s turn"),
            MoveError::Placement(error) => write!(f, "{error}"),
            MoveError::TooManyTiles => {
                write!(f, "the move names more tiles than the rack holds")
            }
            MoveError::NotInRack { tile } => write!(f, "the rack lacks {tile} for this move"),
            MoveError::ExchangeEmpty => write!(f, "an exchange needs at least one tile"),
            MoveError::BagTooLow { bag, needed } => write!(
                f,
                "the bag holds {bag} tiles, and an exchange needs {needed}"
            ),
        }
    }
}

impl Error for MoveError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            MoveError::Placement(error) => Some(error),
            _ => None,
        }
    }
}

impl From<PlacementError> for MoveError {
    fn from(error: PlacementError) -> MoveError {
        MoveError::Placement(error)
    }
}

/// Why a stored game cannot be replayed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReplayError {
    /// The game could not start.
    Start(StartError),
    /// The move at this zero-based position in the list was refused.
    Move { index: usize, error: MoveError },
}

impl fmt::Display for ReplayError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ReplayError::Start(error) => write!(f, "{error}"),
            ReplayError::Move { index, error } => {
                write!(f, "move {} is refused: {error}", index.saturating_add(1))
            }
        }
    }
}

impl Error for ReplayError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            ReplayError::Start(error) => Some(error),
            ReplayError::Move { error, .. } => Some(error),
        }
    }
}

impl From<StartError> for ReplayError {
    fn from(error: StartError) -> ReplayError {
        ReplayError::Start(error)
    }
}
