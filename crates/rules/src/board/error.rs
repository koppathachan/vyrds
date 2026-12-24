use std::error::Error;
use std::fmt;

use super::Cell;

/// Why a placement is refused.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PlacementError {
    /// The placement names no tile.
    NoTiles,
    /// A cell is outside the board.
    OffBoard { cell: Cell },
    /// A cell already holds a tile.
    Occupied { cell: Cell },
    /// The placement names one cell twice.
    DuplicateCell { cell: Cell },
    /// The tiles share neither a row nor a column.
    NotOneLine,
    /// A cell between the first and the last tile of the line is empty.
    Gap { cell: Cell },
    /// The board is empty and the placement does not cover the centre.
    MissesCentre { centre: Cell },
    /// The board is empty and the placement has fewer than two tiles.
    FirstMoveTooShort,
    /// No new tile is side by side with a tile on the board.
    NotConnected,
    /// A tile names a letter the ruleset lacks.
    UnknownLetter { letter: char },
    /// The placement forms no run of two or more tiles.
    NoWordFormed,
    /// A word the placement forms is missing from the lexicon.
    NotAWord { word: String },
}

impl fmt::Display for PlacementError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PlacementError::NoTiles => write!(f, "the placement has no tiles"),
            PlacementError::OffBoard { cell } => write!(f, "cell {cell} is not on the board"),
            PlacementError::Occupied { cell } => write!(f, "cell {cell} already holds a tile"),
            PlacementError::DuplicateCell { cell } => write!(f, "cell {cell} is named twice"),
            PlacementError::NotOneLine => {
                write!(f, "the tiles share neither a row nor a column")
            }
            PlacementError::Gap { cell } => write!(f, "cell {cell} is empty inside the line"),
            PlacementError::MissesCentre { centre } => {
                write!(f, "the first placement must cover {centre}")
            }
            PlacementError::FirstMoveTooShort => {
                write!(f, "the first placement needs at least two tiles")
            }
            PlacementError::NotConnected => {
                write!(f, "no tile is next to a tile on the board")
            }
            PlacementError::UnknownLetter { letter } => {
                write!(f, "{letter} is not a letter of the ruleset")
            }
            PlacementError::NoWordFormed => write!(f, "the placement forms no word"),
            PlacementError::NotAWord { word } => write!(f, "{word} is not in the lexicon"),
        }
    }
}

impl Error for PlacementError {}
