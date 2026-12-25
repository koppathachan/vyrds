use thiserror::Error;
use vyrds_proto::convert::ConvertError;
use vyrds_rules::PlacementError;

/// Why a view, or the answer that should carry one, is not a game that can
/// be shown. A view is untrusted input: each of these is a refusal, and
/// none is a panic.
///
/// No message names a tile of the rack.
#[derive(Clone, Debug, PartialEq, Eq, Error)]
pub enum ViewError {
    #[error("the view cannot be read: the bytes are not a view of a game")]
    UnreadableView,
    #[error("the ruleset cannot be read: the bytes are not a ruleset")]
    UnreadableRuleset,
    #[error("the answer carries no view of the game")]
    NoView,
    #[error("the answer carries no ruleset")]
    NoRuleset,
    #[error("a game id is 16 bytes, and the view's has {length}")]
    GameIdLength { length: usize },
    #[error("the view is of another game")]
    AnotherGame,
    #[error("the view was made for seat {found}, and this seat is {expected}")]
    AnotherSeat { expected: usize, found: usize },
    #[error("the view names the unknown state {state}")]
    UnknownState { state: i32 },
    #[error("a game has two to four seats, and the view shows {seats}")]
    SeatCount { seats: usize },
    #[error("the view names seat {seat} in {field}, and the game has {seats} seats")]
    NoSuchSeat {
        field: &'static str,
        seat: usize,
        seats: usize,
    },
    #[error("the board of the view cannot be laid out: {0}")]
    Board(#[from] PlacementError),
    #[error("the rack of the view holds {tiles} tiles, and a full rack has {limit}")]
    RackTooLarge { tiles: usize, limit: usize },
    #[error("the rack of the view holds a letter the ruleset lacks")]
    UnknownRackLetter,
    #[error("the view names no word list")]
    NoWordList,
    #[error("the view shows an ended game with no result")]
    EndWithoutResult,
    #[error("the view shows a result for a game that has not ended")]
    ResultWithoutEnd,
    #[error("the result holds {scores} final scores, and the game has {seats} seats")]
    ScoreCount { scores: usize, seats: usize },
    #[error("the last move of the view has no kind")]
    MoveWithoutKind,
    #[error(transparent)]
    Convert(#[from] ConvertError),
}
