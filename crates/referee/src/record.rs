use std::fmt;

use vyrds_lexicon::ListId;
use vyrds_rules::Seed;

pub const GAME_ID_LEN: usize = 16;
pub const JOIN_SECRET_LEN: usize = 32;
pub const SEED_LEN: usize = 32;
pub const HASH_LEN: usize = 32;
pub const PUBLIC_KEY_LEN: usize = 32;
pub const SIGNATURE_LEN: usize = 64;

/// The most bytes of a seat's name. The bytes are opaque.
pub const MAX_NAME_LEN: usize = 256;

/// The most bytes of a seat's knock handle. The bytes are opaque.
pub const MAX_HANDLE_LEN: usize = 128;

/// Which game: 16 random bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct GameId(pub [u8; GAME_ID_LEN]);

/// A taken seat as it is stored. An empty knock handle is no handle.
///
/// The debug output shows sizes only: the name and the handle are never
/// printed.
#[derive(Clone, PartialEq, Eq)]
pub struct SeatRecord {
    pub public_key: [u8; PUBLIC_KEY_LEN],
    pub name: Vec<u8>,
    pub knock_handle: Vec<u8>,
}

impl fmt::Debug for SeatRecord {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SeatRecord")
            .field("name_bytes", &self.name.len())
            .field("knock_handle_bytes", &self.knock_handle.len())
            .finish_non_exhaustive()
    }
}

/// An accepted move as it is stored: the seat that made it and the bytes of
/// its `Move` message.
#[derive(Clone, PartialEq, Eq)]
pub struct StoredMove {
    pub seat: usize,
    pub message: Vec<u8>,
}

impl fmt::Debug for StoredMove {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("StoredMove")
            .field("seat", &self.seat)
            .field("message_bytes", &self.message.len())
            .finish()
    }
}

/// A game as it is stored: everything the game is rebuilt from.
///
/// The seats are the taken ones, in join order, so the position of a seat
/// is its number. The moves are in the order they were accepted.
#[derive(Clone, PartialEq, Eq)]
pub struct GameRecord {
    pub id: GameId,
    pub players: usize,
    pub seed: Seed,
    pub join_secret_hash: [u8; HASH_LEN],
    pub ruleset_hash: [u8; HASH_LEN],
    pub word_list: ListId,
    pub seats: Vec<SeatRecord>,
    pub moves: Vec<StoredMove>,
}

impl fmt::Debug for GameRecord {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("GameRecord")
            .field("players", &self.players)
            .field("seats_taken", &self.seats.len())
            .field("moves", &self.moves.len())
            .finish_non_exhaustive()
    }
}

impl GameRecord {
    /// True once every seat is taken.
    pub fn is_full(&self) -> bool {
        self.seats.len() >= self.players
    }

    /// The seat that joined with this public key, if any.
    pub fn seat_of_key(&self, public_key: &[u8; PUBLIC_KEY_LEN]) -> Option<usize> {
        self.seats
            .iter()
            .position(|seat| seat.public_key == *public_key)
    }
}

/// A stored game with the bytes of the `Ruleset` message it is pinned to.
#[derive(Clone, PartialEq, Eq)]
pub struct StoredGame {
    pub record: GameRecord,
    pub ruleset: Vec<u8>,
}

impl fmt::Debug for StoredGame {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("StoredGame")
            .field("record", &self.record)
            .field("ruleset_bytes", &self.ruleset.len())
            .finish()
    }
}

/// One thing to store for a game. The referee decides it and applies it to
/// its own copy of the record; the store writes it.
#[derive(Clone, PartialEq, Eq)]
pub enum Change {
    /// The next free seat is taken.
    TakeSeat {
        seat: usize,
        public_key: [u8; PUBLIC_KEY_LEN],
        name: Vec<u8>,
    },
    /// A move is accepted as the move with this zero-based number.
    AppendMove {
        number: usize,
        seat: usize,
        message: Vec<u8>,
    },
    /// A seat's knock handle is set, replaced or, with no bytes, cleared.
    SetKnockHandle { seat: usize, handle: Vec<u8> },
}

impl fmt::Debug for Change {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Change::TakeSeat { seat, name, .. } => f
                .debug_struct("TakeSeat")
                .field("seat", seat)
                .field("name_bytes", &name.len())
                .finish_non_exhaustive(),
            Change::AppendMove {
                number,
                seat,
                message,
            } => f
                .debug_struct("AppendMove")
                .field("number", number)
                .field("seat", seat)
                .field("message_bytes", &message.len())
                .finish(),
            Change::SetKnockHandle { seat, handle } => f
                .debug_struct("SetKnockHandle")
                .field("seat", seat)
                .field("handle_bytes", &handle.len())
                .finish(),
        }
    }
}

impl Change {
    /// True when the change shows in a view: a seat taken or a move
    /// accepted. A knock handle is in no view.
    pub fn shows_in_views(&self) -> bool {
        match self {
            Change::TakeSeat { .. } | Change::AppendMove { .. } => true,
            Change::SetKnockHandle { .. } => false,
        }
    }

    /// Makes the change on a record in memory, as the store makes it on
    /// disk.
    pub fn apply_to(&self, record: &mut GameRecord) {
        match self {
            Change::TakeSeat {
                public_key, name, ..
            } => record.seats.push(SeatRecord {
                public_key: *public_key,
                name: name.clone(),
                knock_handle: Vec::new(),
            }),
            Change::AppendMove { seat, message, .. } => record.moves.push(StoredMove {
                seat: *seat,
                message: message.clone(),
            }),
            Change::SetKnockHandle { seat, handle } => {
                if let Some(taken) = record.seats.get_mut(*seat) {
                    taken.knock_handle.clone_from(handle);
                }
            }
        }
    }
}
