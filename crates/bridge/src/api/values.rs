//! The game and the answers as plain data. Every field is public and holds
//! only numbers, texts, lists and these types, so each crosses to Dart as a
//! plain class. A letter is a text of one character.

/// The multipliers of one board cell. A plain cell has 1 and 1.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CellBonus {
    pub letter: u32,
    pub word: u32,
}

/// The points of one letter of the tile set.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LetterPoints {
    pub letter: String,
    pub points: u32,
}

/// The numbers of a game: the board's cells, the points of each letter, the
/// size of a rack and the all-tiles bonus.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ruleset {
    /// The cells of one row.
    pub cols: u32,
    /// Every cell, row by row from the top; `cols` of them make a row.
    pub cells: Vec<CellBonus>,
    pub letters: Vec<LetterPoints>,
    pub rack_size: u32,
    pub all_tiles_bonus: u32,
}

/// Where a game stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Waiting,
    Active,
    Ended,
}

/// What every seat may know of a seat. A name of none is unknown.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SeatSnapshot {
    pub name: Option<String>,
    pub score: i32,
    pub joined: bool,
}

/// A tile on the board. A blank carries the letter it stands for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BoardTile {
    pub row: u32,
    pub col: u32,
    pub letter: String,
    pub is_blank: bool,
}

/// A tile of a rack. A letter of none is a blank.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RackTile {
    pub letter: Option<String>,
}

/// One tile of a move: the cell it goes to and the letter it shows there.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Placement {
    pub row: u32,
    pub col: u32,
    pub letter: String,
    pub is_blank: bool,
}

/// What a seat did with a turn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MoveKind {
    Place,
    Exchange,
    Pass,
    Resign,
}

/// One word a move forms, with its score.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScoredWord {
    pub word: String,
    pub score: u32,
}

/// The move that led to the snapshot it comes with.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LastMove {
    pub seat: u32,
    pub kind: MoveKind,
    pub placements: Vec<Placement>,
    pub words: Vec<ScoredWord>,
    pub score: u32,
    /// The number of tiles swapped, for an exchange.
    pub exchanged: u32,
}

/// How an ended game came out.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GameResult {
    /// One score per seat, in seat order.
    pub final_scores: Vec<i32>,
    pub winners: Vec<u32>,
    pub went_out: Option<u32>,
    pub resigned: Option<u32>,
}

/// The whole game as one seat last saw it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Snapshot {
    pub ruleset: Ruleset,
    pub phase: Phase,
    /// The seat this snapshot was made for.
    pub seat: u32,
    pub seats: Vec<SeatSnapshot>,
    pub board: Vec<BoardTile>,
    pub rack: Vec<RackTile>,
    pub bag_count: u32,
    pub to_move: u32,
    pub move_number: u32,
    pub last_move: Option<LastMove>,
    pub result: Option<GameResult>,
}

/// The reasons a move is refused for: the client's list, value for value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RefusalReason {
    Unspecified,
    NotStarted,
    GameOver,
    NotYourTurn,
    Stale,
    NoTiles,
    OffBoard,
    Occupied,
    DuplicateCell,
    NotOneLine,
    Gap,
    MissesCentre,
    FirstMoveTooShort,
    NotConnected,
    UnknownLetter,
    NoWordFormed,
    NotAWord,
    TooManyTiles,
    NotInRack,
    ExchangeEmpty,
    BagTooLow,
    Malformed,
}

/// Why a move was refused, or would be.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refusal {
    pub reason: RefusalReason,
    pub word: Option<String>,
    pub row: Option<u32>,
    pub col: Option<u32>,
    /// The reason as an English sentence.
    pub detail: String,
}

/// What a placement would give if it were played now. A refusal of none
/// means it would be accepted.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Preview {
    pub score: Option<u32>,
    pub words: Vec<ScoredWord>,
    /// False when the placement would be accepted and the seat holds no
    /// word list, so that no word was looked up.
    pub words_checked: bool,
    pub refusal: Option<Refusal>,
}

/// The answer to a move, with the game as the seat sees it afterwards. A
/// refusal of none means the move was accepted.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MoveResult {
    pub refusal: Option<Refusal>,
    pub snapshot: Snapshot,
}
