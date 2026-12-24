use std::error::Error;
use std::fmt;

use crate::board::Cell;

/// Why a set of values cannot be played as a ruleset.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RulesetError {
    /// The board has no rows, or its first row has no cells.
    EmptyBoard,
    /// A row (zero-based) is not as long as the first row.
    UnevenRow {
        row: usize,
        len: usize,
        expected: usize,
    },
    /// The number of rows or of columns is even, so no cell is the centre.
    NoCentre { rows: usize, cols: usize },
    /// A cell has a letter multiplier or a word multiplier of zero.
    MultiplierBelowOne { cell: Cell },
    /// A letter appears more than once in the tile set.
    DuplicateLetter { letter: char },
    /// A letter is listed with no tiles.
    ZeroCount { letter: char },
    /// A rack would hold no tiles.
    ZeroRackSize,
}

impl fmt::Display for RulesetError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RulesetError::EmptyBoard => write!(f, "the board has no cells"),
            RulesetError::UnevenRow { row, len, expected } => write!(
                f,
                "row {} has {len} cells, expected {expected}",
                row.saturating_add(1)
            ),
            RulesetError::NoCentre { rows, cols } => write!(
                f,
                "a board of {rows} rows and {cols} columns has no centre cell"
            ),
            RulesetError::MultiplierBelowOne { cell } => {
                write!(f, "cell {cell} has a multiplier below one")
            }
            RulesetError::DuplicateLetter { letter } => {
                write!(f, "letter {letter} is listed twice")
            }
            RulesetError::ZeroCount { letter } => {
                write!(f, "letter {letter} has a count of zero")
            }
            RulesetError::ZeroRackSize => write!(f, "the rack size is zero"),
        }
    }
}

impl Error for RulesetError {}
