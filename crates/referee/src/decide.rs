use std::fmt;

use prost::Message;
use vyrds_lexicon::{Library, ListId};
use vyrds_proto::convert::ConvertError;
use vyrds_proto::refusal;
use vyrds_proto::v1;
use vyrds_rules::{Move, Ruleset, Seed};

use crate::error::RefereeError;
use crate::record::{
    Change, GAME_ID_LEN, GameId, GameRecord, HASH_LEN, JOIN_SECRET_LEN, SEED_LEN, StoredGame,
};
use crate::request::{JoinRequest, SeatRequest, sha256};
use crate::table::{Knock, Played, Table};

const MIN_PLAYERS: u32 = 2;
const MAX_PLAYERS: u32 = 4;

/// What the referee decided for one request: what to store, what to
/// answer, and whom to knock once the change is stored. The referee stores
/// and sends nothing itself.
///
/// The debug output leaves the answer out: it holds a rack.
#[derive(Clone, PartialEq)]
pub struct Decision<A> {
    pub change: Option<Change>,
    pub answer: A,
    pub knock: Option<Knock>,
}

impl<A> fmt::Debug for Decision<A> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Decision")
            .field("change", &self.change)
            .field("knock", &self.knock)
            .finish_non_exhaustive()
    }
}

impl<A> Decision<A> {
    fn unchanged(answer: A) -> Decision<A> {
        Decision {
            change: None,
            answer,
            knock: None,
        }
    }
}

/// The random bytes a new game is made of. The caller draws them; the
/// referee draws nothing.
#[derive(Clone)]
pub struct OpeningBytes {
    pub game_id: [u8; GAME_ID_LEN],
    pub join_secret: [u8; JOIN_SECRET_LEN],
    pub seed: [u8; SEED_LEN],
}

/// A game to store and the answer to whoever asked for it.
///
/// The debug output leaves the answer out: it holds the join secret.
#[derive(Clone, PartialEq)]
pub struct Opened {
    pub record: GameRecord,
    pub answer: v1::CreateGameResponse,
}

impl fmt::Debug for Opened {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Opened")
            .field("record", &self.record)
            .finish_non_exhaustive()
    }
}

/// The bytes a ruleset is stored as: its `Ruleset` message.
pub fn ruleset_message(ruleset: &Ruleset) -> Result<Vec<u8>, RefereeError> {
    Ok(v1::Ruleset::try_from(ruleset)?.encode_to_vec())
}

/// Opens a game of two to four seats from the bytes drawn for it, pinned
/// to a ruleset and a word list, unless the server already stores
/// `max_games` games. Only the hash of the join secret goes into the
/// record.
pub fn open(
    players: u32,
    stored_games: u64,
    max_games: u64,
    drawn: &OpeningBytes,
    ruleset_hash: [u8; HASH_LEN],
    word_list: ListId,
) -> Result<Opened, RefereeError> {
    if !(MIN_PLAYERS..=MAX_PLAYERS).contains(&players) {
        return Err(RefereeError::PlayerCount { players });
    }
    let seats = usize::try_from(players).map_err(|_| RefereeError::PlayerCount { players })?;
    if stored_games >= max_games {
        return Err(RefereeError::GameCapReached { limit: max_games });
    }
    Ok(Opened {
        record: GameRecord {
            id: GameId(drawn.game_id),
            players: seats,
            seed: Seed(drawn.seed),
            join_secret_hash: sha256(&drawn.join_secret),
            ruleset_hash,
            word_list,
            seats: Vec::new(),
            moves: Vec::new(),
        },
        answer: v1::CreateGameResponse {
            game_id: drawn.game_id.to_vec(),
            join_secret: drawn.join_secret.to_vec(),
        },
    })
}

/// Gives the joiner the next free seat when the secret is the game's. A
/// key that already holds a seat gets that seat again and nothing changes.
/// When the last seat is taken the game starts, and seat 0 is knocked if
/// it has a handle.
pub fn join(
    stored: Option<StoredGame>,
    library: &Library,
    request: &JoinRequest,
) -> Result<Decision<v1::JoinGameResponse>, RefereeError> {
    let stored = stored.ok_or(RefereeError::NoSuchGame)?;
    if !same_bytes(
        &sha256(&request.join_secret),
        &stored.record.join_secret_hash,
    ) {
        return Err(RefereeError::WrongJoinSecret);
    }
    let held = stored.record.seat_of_key(&request.public_key);
    if held.is_none() && stored.record.is_full() {
        return Err(RefereeError::GameFull);
    }
    let mut table = Table::replay(stored, library)?;
    if let Some(seat) = held {
        return Ok(Decision::unchanged(joined(&table, seat)?));
    }
    let seat = table.record().seats.len();
    let change = Change::TakeSeat {
        seat,
        public_key: request.public_key,
        name: request.name.clone(),
    };
    table.record_changed(&change);
    Ok(Decision {
        answer: joined(&table, seat)?,
        knock: table.turn_knock(seat),
        change: Some(change),
    })
}

fn joined(table: &Table<'_>, seat: usize) -> Result<v1::JoinGameResponse, RefereeError> {
    Ok(v1::JoinGameResponse {
        view: Some(table.view(seat)?),
        ruleset: Some(table.ruleset().clone()),
    })
}

/// Judges a move. A move numbered with the game's count of moves is played
/// by the rules; the same move sent again by the seat that made the last
/// one is answered with the present view; any other number is stale. A
/// refused move stores nothing and is answered with the unchanged view and
/// the refusal.
pub fn make_move(
    stored: Option<StoredGame>,
    library: &Library,
    request: &SeatRequest<v1::MakeMoveBody>,
) -> Result<Decision<v1::MakeMoveResponse>, RefereeError> {
    let stored = stored.ok_or(RefereeError::NoSuchGame)?;
    let seat = request.verify(&stored.record)?;
    let mut table = Table::replay(stored, library)?;
    if table.state() == v1::GameState::Waiting {
        return unchanged(&table, seat, Some(refusal::not_started()));
    }
    let moves = table.record().moves.len();
    let sent = request.body.move_number;
    let follows = usize::try_from(sent).ok();
    if follows != Some(moves) {
        let refusal = if is_retry(&table, seat, follows, request.body.r#move.as_ref()) {
            None
        } else {
            Some(refusal::stale(sent, moves))
        };
        return unchanged(&table, seat, refusal);
    }
    let Some(message) = request.body.r#move.as_ref() else {
        let refusal = refusal::malformed(&ConvertError::MoveWithoutKind);
        return unchanged(&table, seat, Some(refusal));
    };
    let mv = match Move::try_from(message) {
        Ok(mv) => mv,
        Err(error) => return unchanged(&table, seat, Some(refusal::malformed(&error))),
    };
    match table.play(seat, message, &mv)? {
        Played::Refused(error) => unchanged(&table, seat, Some(refusal::refusal_for(&error))),
        Played::Accepted(change) => Ok(Decision {
            answer: v1::MakeMoveResponse {
                view: Some(table.view(seat)?),
                refusal: None,
            },
            knock: table.turn_knock(seat),
            change: Some(change),
        }),
    }
}

/// The answer to a move that stores nothing: the view as it is and, unless
/// the move is a retry of the last one, the refusal.
fn unchanged(
    table: &Table<'_>,
    seat: usize,
    refusal: Option<v1::MoveRefusal>,
) -> Result<Decision<v1::MakeMoveResponse>, RefereeError> {
    Ok(Decision::unchanged(v1::MakeMoveResponse {
        view: Some(table.view(seat)?),
        refusal,
    }))
}

/// The game as the seat sees it, with the ruleset it is pinned to.
pub fn sync(
    stored: Option<StoredGame>,
    library: &Library,
    request: &SeatRequest<v1::SyncGameBody>,
) -> Result<v1::SyncGameResponse, RefereeError> {
    let stored = stored.ok_or(RefereeError::NoSuchGame)?;
    let seat = request.verify(&stored.record)?;
    let table = Table::replay(stored, library)?;
    Ok(v1::SyncGameResponse {
        view: Some(table.view(seat)?),
        ruleset: Some(table.ruleset().clone()),
    })
}

/// A seat that may follow its game, and the view to send it first.
#[derive(Clone, Debug, PartialEq)]
pub struct Watched {
    pub seat: usize,
    pub view: v1::GameView,
}

/// Checks a request to follow a game and gives the seat its present view.
pub fn watch(
    stored: Option<StoredGame>,
    library: &Library,
    request: &SeatRequest<v1::WatchGameBody>,
) -> Result<Watched, RefereeError> {
    let stored = stored.ok_or(RefereeError::NoSuchGame)?;
    let seat = request.verify(&stored.record)?;
    let view = Table::replay(stored, library)?.view(seat)?;
    Ok(Watched { seat, view })
}

/// The present view of a seat that was already checked: what a watcher is
/// sent after a change.
pub fn view(
    stored: Option<StoredGame>,
    library: &Library,
    seat: usize,
) -> Result<v1::GameView, RefereeError> {
    let stored = stored.ok_or(RefereeError::NoSuchGame)?;
    Table::replay(stored, library)?.view(seat)
}

/// Stores, replaces or, with no bytes, clears the seat's knock handle.
pub fn set_knock_handle(
    stored: Option<StoredGame>,
    request: &SeatRequest<v1::SetKnockHandleBody>,
) -> Result<Decision<v1::SetKnockHandleResponse>, RefereeError> {
    let stored = stored.ok_or(RefereeError::NoSuchGame)?;
    let seat = request.verify(&stored.record)?;
    Ok(Decision {
        change: Some(Change::SetKnockHandle {
            seat,
            handle: request.body.handle.clone(),
        }),
        answer: v1::SetKnockHandleResponse {},
        knock: None,
    })
}

/// True when the move sent is the last stored move over again: it follows
/// the move before it, the same seat made it, and its bytes are the same.
fn is_retry(
    table: &Table<'_>,
    seat: usize,
    follows: Option<usize>,
    sent: Option<&v1::Move>,
) -> bool {
    let moves = &table.record().moves;
    let (Some(follows), Some(sent), Some(last)) = (follows, sent, moves.last()) else {
        return false;
    };
    follows.checked_add(1) == Some(moves.len())
        && last.seat == seat
        && last.message == sent.encode_to_vec()
}

/// Compares two hashes without stopping at the first byte that differs.
fn same_bytes(one: &[u8; HASH_LEN], other: &[u8; HASH_LEN]) -> bool {
    one.iter()
        .zip(other)
        .fold(0u8, |differing, (a, b)| differing | (a ^ b))
        == 0
}
