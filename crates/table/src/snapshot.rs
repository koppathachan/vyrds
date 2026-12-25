use std::fmt;
use std::sync::Arc;

use vyrds_lexicon::ListId;
use vyrds_rules::{GameResult, Placement, Ruleset, ScoredWord, Tile};

/// The bytes of a game id.
pub const GAME_ID_LEN: usize = 16;

/// Which game: the 16 random bytes drawn for it when it was opened.
pub type GameId = [u8; GAME_ID_LEN];

/// Where a game stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Phase {
    /// A seat is still free; no one can move.
    Waiting,
    Active,
    Ended,
}

/// What every seat may know of a seat.
///
/// The debug output says whether there is a name, never the name.
#[derive(Clone, PartialEq, Eq)]
pub struct SeatSnapshot {
    /// The player's name, or `None` when it is unknown: the seat is free,
    /// or the function the view was read with does not know its name.
    pub name: Option<String>,
    pub score: i32,
    pub joined: bool,
}

impl fmt::Debug for SeatSnapshot {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SeatSnapshot")
            .field("named", &self.name.is_some())
            .field("score", &self.score)
            .field("joined", &self.joined)
            .finish()
    }
}

/// What a seat did with a turn.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MoveKind {
    Place,
    Exchange,
    Pass,
    Resign,
}

/// The move that led to the snapshot it comes with, as every seat may see
/// it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LastMove {
    pub seat: usize,
    pub kind: MoveKind,
    /// The tiles put down, for a placement.
    pub placements: Vec<Placement>,
    /// The words formed, for a placement: the word along its line first.
    pub words: Vec<ScoredWord>,
    /// The points gained, for a placement.
    pub score: u32,
    /// The number of tiles swapped, for an exchange; never which.
    pub exchanged: usize,
}

/// The whole game as one seat last saw it, in plain values an app can show.
///
/// The debug output shows counts only: no name and no tile of the rack.
#[derive(Clone, PartialEq, Eq)]
pub struct Snapshot {
    pub game_id: GameId,
    /// The board's cells, the tile set, the rack size and the all-tiles
    /// bonus of this game.
    pub ruleset: Arc<Ruleset>,
    pub phase: Phase,
    /// The seat the view was made for. A view without a rack keeps the
    /// seat of the view it came from: who watches is for the caller to say.
    pub seat: usize,
    /// Every seat of the game, taken or free, in seat order.
    pub seats: Vec<SeatSnapshot>,
    /// Every tile on the board, row by row.
    pub board: Vec<Placement>,
    /// This seat's rack. It is empty while the game waits, and in a view
    /// that was made without one.
    pub rack: Vec<Tile>,
    pub bag_count: usize,
    /// The seat whose turn it is. It means nothing once the game has ended.
    pub to_move: usize,
    /// The number of moves accepted so far.
    pub move_number: u32,
    pub last_move: Option<LastMove>,
    /// How the game came out, once it has ended.
    pub result: Option<GameResult>,
    /// The word list the game is pinned to.
    pub word_list: ListId,
}

impl Snapshot {
    /// True when it is this seat's turn in a running game.
    pub fn is_my_turn(&self) -> bool {
        self.phase == Phase::Active && self.to_move == self.seat
    }

    /// How far the game has come: the moves accepted, then the seats
    /// taken. A later view of one game never has less of either.
    pub(crate) fn progress(&self) -> (u32, usize) {
        let joined = self.seats.iter().filter(|seat| seat.joined).count();
        (self.move_number, joined)
    }
}

impl fmt::Debug for Snapshot {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Snapshot")
            .field("phase", &self.phase)
            .field("seat", &self.seat)
            .field("seats", &self.seats)
            .field("board_tiles", &self.board.len())
            .field("rack_tiles", &self.rack.len())
            .field("bag_count", &self.bag_count)
            .field("to_move", &self.to_move)
            .field("move_number", &self.move_number)
            .field("ended", &self.result.is_some())
            .finish_non_exhaustive()
    }
}
