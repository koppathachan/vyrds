//! The refusal of a move as the wire carries it: the one table from a
//! refusal of the rules crate to its reason, the word or the cell at fault,
//! and the rules crate's sentence.
//!
//! The server answers a refused move with it, and the client previews a
//! move with it, so the two can never disagree about why a move is refused.

use vyrds_rules::{Cell, MoveError, PlacementError};

use crate::convert::ConvertError;
use crate::v1;
use crate::v1::MoveRefusalReason as Reason;

/// The refusal for a move the rules crate refused: its reason, the word or
/// the cell at fault where the rules name one, and the rules crate's
/// sentence.
///
/// A seat is checked before the rules see its move, so the rules never
/// report a player the game lacks; that refusal is given as `MALFORMED`.
pub fn refusal_for(error: &MoveError) -> v1::MoveRefusal {
    let (reason, word, cell) = match error {
        MoveError::GameOver => (Reason::GameOver, None, None),
        MoveError::NoSuchPlayer { .. } => (Reason::Malformed, None, None),
        MoveError::NotYourTurn { .. } => (Reason::NotYourTurn, None, None),
        MoveError::Placement(placement) => placement_parts(placement),
        MoveError::TooManyTiles => (Reason::TooManyTiles, None, None),
        MoveError::NotInRack { .. } => (Reason::NotInRack, None, None),
        MoveError::ExchangeEmpty => (Reason::ExchangeEmpty, None, None),
        MoveError::BagTooLow { .. } => (Reason::BagTooLow, None, None),
    };
    refusal(reason, word, cell, error.to_string())
}

/// The refusal for a move sent before every seat is taken.
pub fn not_started() -> v1::MoveRefusal {
    refusal(
        Reason::NotStarted,
        None,
        None,
        "the game has not started: a seat is still free".to_owned(),
    )
}

/// The refusal for a move whose number is not the game's count of moves.
pub fn stale(sent: u32, moves: usize) -> v1::MoveRefusal {
    refusal(
        Reason::Stale,
        None,
        None,
        format!("the move follows move {sent}, and the game has {moves} moves"),
    )
}

/// The refusal for a move message that is no move.
pub fn malformed(error: &ConvertError) -> v1::MoveRefusal {
    refusal(Reason::Malformed, None, None, error.to_string())
}

fn placement_parts(error: &PlacementError) -> (Reason, Option<&str>, Option<Cell>) {
    match error {
        PlacementError::NoTiles => (Reason::NoTiles, None, None),
        PlacementError::OffBoard { cell } => (Reason::OffBoard, None, Some(*cell)),
        PlacementError::Occupied { cell } => (Reason::Occupied, None, Some(*cell)),
        PlacementError::DuplicateCell { cell } => (Reason::DuplicateCell, None, Some(*cell)),
        PlacementError::NotOneLine => (Reason::NotOneLine, None, None),
        PlacementError::Gap { cell } => (Reason::Gap, None, Some(*cell)),
        PlacementError::MissesCentre { centre } => (Reason::MissesCentre, None, Some(*centre)),
        PlacementError::FirstMoveTooShort => (Reason::FirstMoveTooShort, None, None),
        PlacementError::NotConnected => (Reason::NotConnected, None, None),
        PlacementError::UnknownLetter { .. } => (Reason::UnknownLetter, None, None),
        PlacementError::NoWordFormed => (Reason::NoWordFormed, None, None),
        PlacementError::NotAWord { word } => (Reason::NotAWord, Some(word.as_str()), None),
    }
}

fn refusal(
    reason: Reason,
    word: Option<&str>,
    cell: Option<Cell>,
    detail: String,
) -> v1::MoveRefusal {
    v1::MoveRefusal {
        reason: reason.into(),
        word: word.unwrap_or_default().to_owned(),
        row: cell.and_then(|cell| u32::try_from(cell.row).ok()),
        col: cell.and_then(|cell| u32::try_from(cell.col).ok()),
        detail,
    }
}
