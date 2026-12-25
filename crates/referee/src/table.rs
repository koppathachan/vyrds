use std::fmt;

use prost::Message;
use vyrds_lexicon::{Library, WordList};
use vyrds_proto::convert::ConvertError;
use vyrds_proto::v1;
use vyrds_rules::{Game, Move, MoveError, Outcome, ReplayError, Ruleset};

use crate::error::RefereeError;
use crate::record::{Change, GameRecord, StoredGame};

/// A turn that has just begun for a seat with a knock handle: the handle to
/// knock, and the game's count of moves for the log.
///
/// The debug output shows the size of the handle, never its bytes.
#[derive(Clone, PartialEq, Eq)]
pub struct Knock {
    pub handle: Vec<u8>,
    pub move_number: usize,
}

impl fmt::Debug for Knock {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Knock")
            .field("handle_bytes", &self.handle.len())
            .field("move_number", &self.move_number)
            .finish()
    }
}

/// What became of a move the rules were asked to play.
pub(crate) enum Played {
    /// The move is in the game held by the table; this is what to store.
    Accepted(Change),
    Refused(MoveError),
}

/// A stored game folded through the rules crate: the record, the game its
/// seed and moves give, and the history every seat may see.
///
/// It has no debug output: the game inside holds every rack and the bag.
#[derive(Clone)]
pub struct Table<'a> {
    record: GameRecord,
    ruleset: v1::Ruleset,
    words: &'a WordList,
    game: Game,
    history: Vec<v1::MoveRecord>,
}

impl<'a> Table<'a> {
    /// Replays a stored game with its pinned ruleset and the word list of
    /// its identity from the library.
    pub fn replay(stored: StoredGame, library: &'a Library) -> Result<Table<'a>, RefereeError> {
        let StoredGame { record, ruleset } = stored;
        let ruleset =
            v1::Ruleset::decode(ruleset.as_slice()).map_err(|_| RefereeError::RulesetGone)?;
        let rules = Ruleset::try_from(&ruleset).map_err(|_| RefereeError::RulesetGone)?;
        let words = library
            .get(&record.word_list)
            .ok_or(RefereeError::WordListGone {
                id: record.word_list,
            })?;
        let mut game = Game::new(rules, record.players, record.seed).map_err(ReplayError::from)?;
        let mut history = Vec::with_capacity(record.moves.len());
        for (index, stored) in record.moves.iter().enumerate() {
            let unreadable = RefereeError::StoredMove { number: index };
            let message =
                v1::Move::decode(stored.message.as_slice()).map_err(|_| unreadable.clone())?;
            let mv = Move::try_from(&message).map_err(|_| unreadable)?;
            let outcome = game
                .apply(stored.seat, &mv, words)
                .map_err(|error| ReplayError::Move { index, error })?;
            history.push(move_record(stored.seat, &mv, &outcome)?);
        }
        Ok(Table {
            record,
            ruleset,
            words,
            game,
            history,
        })
    }

    pub fn record(&self) -> &GameRecord {
        &self.record
    }

    /// The game the stored seed and moves give.
    pub fn game(&self) -> &Game {
        &self.game
    }

    /// The `Ruleset` message the game is pinned to.
    pub fn ruleset(&self) -> &v1::Ruleset {
        &self.ruleset
    }

    /// Waiting until every seat is taken, then active, and ended once the
    /// rules give a result.
    pub fn state(&self) -> v1::GameState {
        if !self.record.is_full() {
            v1::GameState::Waiting
        } else if self.game.result().is_some() {
            v1::GameState::Ended
        } else {
            v1::GameState::Active
        }
    }

    /// The game as one seat may see it: the whole table and that seat's
    /// rack. A waiting game shows no rack.
    pub fn view(&self, seat: usize) -> Result<v1::GameView, RefereeError> {
        let state = self.state();
        let seats = (0..self.record.players)
            .map(|index| {
                let taken = self.record.seats.get(index);
                v1::Seat {
                    joined: taken.is_some(),
                    name: taken.map(|taken| taken.name.clone()).unwrap_or_default(),
                    score: self.game.scores().get(index).copied().unwrap_or_default(),
                }
            })
            .collect();
        let rack = match state {
            v1::GameState::Active | v1::GameState::Ended => self.game.rack(seat).unwrap_or(&[]),
            v1::GameState::Waiting | v1::GameState::Unspecified => &[],
        };
        Ok(v1::GameView {
            game_id: self.record.id.0.to_vec(),
            state: state.into(),
            seat: wire_number(seat, "seat")?,
            seats,
            board: self
                .game
                .board()
                .tiles()
                .map(v1::Placement::try_from)
                .collect::<Result<_, _>>()?,
            rack: rack.iter().copied().map(v1::Tile::from).collect(),
            bag_count: wire_number(self.game.bag().len(), "bag_count")?,
            to_move: wire_number(self.game.to_move(), "to_move")?,
            move_number: wire_number(self.record.moves.len(), "move_number")?,
            history: self.history.clone(),
            result: self
                .game
                .result()
                .map(v1::GameResult::try_from)
                .transpose()?,
            word_list: Some(v1::WordListId::from(self.record.word_list)),
            ruleset_hash: self.record.ruleset_hash.to_vec(),
        })
    }

    /// The handle to knock now that `actor` has changed the game: the
    /// handle of the seat whose turn has begun, when the game is active,
    /// that seat is another one, and it has a handle.
    pub fn turn_knock(&self, actor: usize) -> Option<Knock> {
        if self.state() != v1::GameState::Active {
            return None;
        }
        let next = self.game.to_move();
        if next == actor {
            return None;
        }
        let handle = &self.record.seats.get(next)?.knock_handle;
        (!handle.is_empty()).then(|| Knock {
            handle: handle.clone(),
            move_number: self.record.moves.len(),
        })
    }

    /// Makes a change of seats or handles on the record held here.
    pub(crate) fn record_changed(&mut self, change: &Change) {
        change.apply_to(&mut self.record);
    }

    /// Plays a move for a seat in the game held here. A refused move
    /// changes nothing.
    pub(crate) fn play(
        &mut self,
        seat: usize,
        message: &v1::Move,
        mv: &Move,
    ) -> Result<Played, RefereeError> {
        let outcome = match self.game.apply(seat, mv, self.words) {
            Ok(outcome) => outcome,
            Err(refused) => return Ok(Played::Refused(refused)),
        };
        let change = Change::AppendMove {
            number: self.record.moves.len(),
            seat,
            message: message.encode_to_vec(),
        };
        self.history.push(move_record(seat, mv, &outcome)?);
        change.apply_to(&mut self.record);
        Ok(Played::Accepted(change))
    }
}

/// An accepted move as every seat may see it. An exchange is a count.
fn move_record(seat: usize, mv: &Move, outcome: &Outcome) -> Result<v1::MoveRecord, ConvertError> {
    use v1::move_record::Kind;

    let kind = match outcome {
        Outcome::Placed { play, .. } => {
            let placements = match mv {
                Move::Place(placements) => placements.as_slice(),
                Move::Exchange(_) | Move::Pass | Move::Resign => &[],
            };
            Kind::Place(v1::PlaceRecord {
                placements: placements
                    .iter()
                    .copied()
                    .map(v1::Placement::try_from)
                    .collect::<Result<_, _>>()?,
                words: play
                    .words
                    .iter()
                    .map(v1::ScoredWord::try_from)
                    .collect::<Result<_, _>>()?,
                score: play.score,
            })
        }
        Outcome::Exchanged { count } => Kind::Exchange(v1::ExchangeRecord {
            count: wire_number(*count, "count")?,
        }),
        Outcome::Passed => Kind::Pass(v1::PassMove {}),
        Outcome::Resigned => Kind::Resign(v1::ResignMove {}),
    };
    Ok(v1::MoveRecord {
        seat: wire_number(seat, "seat")?,
        kind: Some(kind),
    })
}

fn wire_number(number: usize, field: &'static str) -> Result<u32, ConvertError> {
    u32::try_from(number).map_err(|_| ConvertError::NumberTooLarge { field })
}
