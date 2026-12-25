use std::sync::Arc;

use vyrds_lexicon::ListId;
use vyrds_proto::Message;
use vyrds_proto::convert::ConvertError;
use vyrds_proto::v1;
use vyrds_proto::v1::move_record::Kind;
use vyrds_rules::{Board, GameResult, Placement, Ruleset, ScoredWord, Tile};

use crate::error::ViewError;
use crate::snapshot::{GameId, LastMove, MoveKind, Phase, SeatSnapshot, Snapshot};

const MIN_SEATS: usize = 2;
const MAX_SEATS: usize = 4;

/// The ruleset of a game from the answer that carries it, checked for
/// being playable.
pub fn read_ruleset(message: Option<&v1::Ruleset>) -> Result<Arc<Ruleset>, ViewError> {
    let message = message.ok_or(ViewError::NoRuleset)?;
    Ok(Arc::new(Ruleset::try_from(message)?))
}

/// The ruleset of a game from the bytes of its `Ruleset` message, checked
/// for being playable.
pub fn read_ruleset_bytes(ruleset: &[u8]) -> Result<Arc<Ruleset>, ViewError> {
    let message = v1::Ruleset::decode(ruleset).map_err(|_| ViewError::UnreadableRuleset)?;
    read_ruleset(Some(&message))
}

/// The game as the seat last saw it: the snapshot an app shows, and the
/// board the next move is previewed on.
///
/// It has no debug output of its own; its snapshot's shows counts only.
#[derive(Clone, PartialEq, Eq)]
pub struct Table {
    snapshot: Snapshot,
    board: Board,
}

impl Table {
    /// Reads a view of the game `game_id`, with the game's ruleset and the
    /// function that reads a seat's name. A view that cannot be that game
    /// is refused: another game id, a state or a seat the game lacks, a
    /// tile off the board or on a taken cell, a letter the ruleset lacks, a
    /// result that does not fit the seats.
    ///
    /// `names` is called for each taken seat with the name bytes the view
    /// carries for it. `None` is an unknown name and no reason to refuse.
    pub fn read(
        view: &v1::GameView,
        game_id: &GameId,
        ruleset: &Arc<Ruleset>,
        names: &dyn Fn(&[u8]) -> Option<String>,
    ) -> Result<Table, ViewError> {
        let sent_id =
            <&GameId>::try_from(view.game_id.as_slice()).map_err(|_| ViewError::GameIdLength {
                length: view.game_id.len(),
            })?;
        if sent_id != game_id {
            return Err(ViewError::AnotherGame);
        }
        let phase = match v1::GameState::try_from(view.state) {
            Ok(v1::GameState::Waiting) => Phase::Waiting,
            Ok(v1::GameState::Active) => Phase::Active,
            Ok(v1::GameState::Ended) => Phase::Ended,
            Ok(v1::GameState::Unspecified) | Err(_) => {
                return Err(ViewError::UnknownState { state: view.state });
            }
        };
        let seats = view.seats.len();
        if !(MIN_SEATS..=MAX_SEATS).contains(&seats) {
            return Err(ViewError::SeatCount { seats });
        }
        let seat_of = |number: u32, field: &'static str| {
            let seat = index(number, field)?;
            if seat < seats {
                Ok(seat)
            } else {
                Err(ViewError::NoSuchSeat { field, seat, seats })
            }
        };

        let mut board = Board::empty(ruleset);
        let mut tiles = Vec::with_capacity(view.board.len());
        for message in &view.board {
            let placement = Placement::try_from(message)?;
            board.put(ruleset, placement)?;
            tiles.push(placement);
        }
        let rack = read_rack(&view.rack, ruleset)?;
        let last_move = view
            .history
            .last()
            .map(|record| read_move(record, &seat_of))
            .transpose()?;
        let result = match (phase, &view.result) {
            (Phase::Ended, Some(message)) => Some(read_result(message, seats, &seat_of)?),
            (Phase::Ended, None) => return Err(ViewError::EndWithoutResult),
            (Phase::Waiting | Phase::Active, Some(_)) => return Err(ViewError::ResultWithoutEnd),
            (Phase::Waiting | Phase::Active, None) => None,
        };
        let word_list = ListId::try_from(view.word_list.as_ref().ok_or(ViewError::NoWordList)?)?;

        let snapshot = Snapshot {
            game_id: *game_id,
            ruleset: Arc::clone(ruleset),
            phase,
            seat: seat_of(view.seat, "seat")?,
            seats: view
                .seats
                .iter()
                .map(|seat| SeatSnapshot {
                    name: seat.joined.then(|| names(&seat.name)).flatten(),
                    score: seat.score,
                    joined: seat.joined,
                })
                .collect(),
            board: tiles,
            rack,
            bag_count: index(view.bag_count, "bag_count")?,
            to_move: seat_of(view.to_move, "to_move")?,
            move_number: view.move_number,
            last_move,
            result,
            word_list,
        };
        Ok(Table { snapshot, board })
    }

    /// Reads a view from the bytes of its `GameView` message, as
    /// [`Table::read`] reads the message. Bytes that are no view are
    /// refused.
    pub fn read_bytes(
        view: &[u8],
        game_id: &GameId,
        ruleset: &Arc<Ruleset>,
        names: &dyn Fn(&[u8]) -> Option<String>,
    ) -> Result<Table, ViewError> {
        let view = v1::GameView::decode(view).map_err(|_| ViewError::UnreadableView)?;
        Table::read(&view, game_id, ruleset, names)
    }

    /// The plain values of the game, for an app to show.
    pub fn snapshot(&self) -> &Snapshot {
        &self.snapshot
    }

    /// True when this table shows the game at least as far on as `held`
    /// does: no fewer moves, and with as many moves no fewer seats taken.
    /// A view that arrives late, after a newer one, is not.
    pub fn is_current_after(&self, held: &Table) -> bool {
        self.snapshot.progress() >= held.snapshot.progress()
    }

    pub(crate) fn board(&self) -> &Board {
        &self.board
    }
}

fn index(number: u32, field: &'static str) -> Result<usize, ViewError> {
    usize::try_from(number).map_err(|_| ConvertError::NumberTooLarge { field }.into())
}

fn read_rack(rack: &[v1::Tile], ruleset: &Ruleset) -> Result<Vec<Tile>, ViewError> {
    if rack.len() > ruleset.rack_size() {
        return Err(ViewError::RackTooLarge {
            tiles: rack.len(),
            limit: ruleset.rack_size(),
        });
    }
    rack.iter()
        .map(|message| match Tile::try_from(message)? {
            Tile::Letter(letter) if !ruleset.has_letter(letter) => {
                Err(ViewError::UnknownRackLetter)
            }
            tile => Ok(tile),
        })
        .collect()
}

fn read_move(
    record: &v1::MoveRecord,
    seat_of: &impl Fn(u32, &'static str) -> Result<usize, ViewError>,
) -> Result<LastMove, ViewError> {
    let mut last = LastMove {
        seat: seat_of(record.seat, "history")?,
        kind: MoveKind::Pass,
        placements: Vec::new(),
        words: Vec::new(),
        score: 0,
        exchanged: 0,
    };
    match record.kind.as_ref().ok_or(ViewError::MoveWithoutKind)? {
        Kind::Place(place) => {
            last.kind = MoveKind::Place;
            last.placements = place
                .placements
                .iter()
                .map(Placement::try_from)
                .collect::<Result<_, _>>()?;
            last.words = place
                .words
                .iter()
                .map(ScoredWord::try_from)
                .collect::<Result<_, _>>()?;
            last.score = place.score;
        }
        Kind::Exchange(exchange) => {
            last.kind = MoveKind::Exchange;
            last.exchanged = index(exchange.count, "count")?;
        }
        Kind::Pass(_) => {}
        Kind::Resign(_) => last.kind = MoveKind::Resign,
    }
    Ok(last)
}

fn read_result(
    message: &v1::GameResult,
    seats: usize,
    seat_of: &impl Fn(u32, &'static str) -> Result<usize, ViewError>,
) -> Result<GameResult, ViewError> {
    if message.final_scores.len() != seats {
        return Err(ViewError::ScoreCount {
            scores: message.final_scores.len(),
            seats,
        });
    }
    for winner in &message.winners {
        seat_of(*winner, "winners")?;
    }
    if let Some(seat) = message.went_out {
        seat_of(seat, "went_out")?;
    }
    if let Some(seat) = message.resigned {
        seat_of(seat, "resigned")?;
    }
    Ok(GameResult::try_from(message)?)
}
