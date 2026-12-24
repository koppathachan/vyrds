//! The client's values as the values of [`crate::api`], and the values
//! Dart sends as the client's.
//!
//! Nothing here judges a move or changes a value: a count becomes a `u32`,
//! a letter becomes a text of one character, a cell becomes a row and a
//! column. This module does no I/O; it is public so that the crate's tests
//! reach it, and it is not part of what Dart calls.

mod error;

use vyrds_client as client;
use vyrds_client::RootSecret;
use vyrds_rules as rules;

use crate::api::values::{
    BoardTile, CellBonus, GameResult, LastMove, LetterPoints, MoveKind, MoveResult, Phase,
    Placement, Preview, RackTile, Refusal, RefusalReason, Ruleset, ScoredWord, SeatSnapshot,
    Snapshot,
};

pub use error::InputError;

/// A count or an index as Dart takes it. Nothing in a game comes near the
/// limit; a value beyond it is given as the limit.
fn number(value: usize) -> u32 {
    u32::try_from(value).unwrap_or(u32::MAX)
}

fn index(value: u32) -> usize {
    usize::try_from(value).unwrap_or(usize::MAX)
}

pub fn snapshot(from: &client::Snapshot) -> Snapshot {
    Snapshot {
        ruleset: ruleset(&from.ruleset),
        phase: match from.phase {
            client::Phase::Waiting => Phase::Waiting,
            client::Phase::Active => Phase::Active,
            client::Phase::Ended => Phase::Ended,
        },
        seat: number(from.seat),
        seats: from
            .seats
            .iter()
            .map(|seat| SeatSnapshot {
                name: seat.name.clone(),
                score: seat.score,
                joined: seat.joined,
            })
            .collect(),
        board: from
            .board
            .iter()
            .map(|tile| BoardTile {
                row: number(tile.cell.row),
                col: number(tile.cell.col),
                letter: tile.tile.letter().to_string(),
                is_blank: tile.tile.is_blank(),
            })
            .collect(),
        rack: from.rack.iter().map(rack_tile).collect(),
        bag_count: number(from.bag_count),
        to_move: number(from.to_move),
        move_number: from.move_number,
        last_move: from.last_move.as_ref().map(last_move),
        result: from.result.as_ref().map(game_result),
    }
}

pub fn ruleset(from: &rules::Ruleset) -> Ruleset {
    let cells = (0..from.rows())
        .flat_map(|row| (0..from.cols()).map(move |col| rules::Cell::new(row, col)))
        .filter_map(|cell| from.bonus(cell))
        .map(|bonus| CellBonus {
            letter: bonus.letter,
            word: bonus.word,
        })
        .collect();
    Ruleset {
        cols: number(from.cols()),
        cells,
        letters: from
            .letters()
            .iter()
            .map(|spec| LetterPoints {
                letter: spec.letter.to_string(),
                points: spec.points,
            })
            .collect(),
        rack_size: number(from.rack_size()),
        all_tiles_bonus: from.all_tiles_bonus(),
    }
}

fn rack_tile(from: &rules::Tile) -> RackTile {
    RackTile {
        letter: match from {
            rules::Tile::Letter(letter) => Some(letter.to_string()),
            rules::Tile::Blank => None,
        },
    }
}

fn placement(from: &rules::Placement) -> Placement {
    Placement {
        row: number(from.cell.row),
        col: number(from.cell.col),
        letter: from.tile.letter().to_string(),
        is_blank: from.tile.is_blank(),
    }
}

fn scored_word(from: &rules::ScoredWord) -> ScoredWord {
    ScoredWord {
        word: from.word.clone(),
        score: from.score,
    }
}

fn last_move(from: &client::LastMove) -> LastMove {
    LastMove {
        seat: number(from.seat),
        kind: match from.kind {
            client::MoveKind::Place => MoveKind::Place,
            client::MoveKind::Exchange => MoveKind::Exchange,
            client::MoveKind::Pass => MoveKind::Pass,
            client::MoveKind::Resign => MoveKind::Resign,
        },
        placements: from.placements.iter().map(placement).collect(),
        words: from.words.iter().map(scored_word).collect(),
        score: from.score,
        exchanged: number(from.exchanged),
    }
}

fn game_result(from: &rules::GameResult) -> GameResult {
    GameResult {
        final_scores: from.final_scores.clone(),
        winners: from.winners.iter().copied().map(number).collect(),
        went_out: from.went_out.map(number),
        resigned: from.resigned.map(number),
    }
}

pub fn refusal_reason(from: client::RefusalReason) -> RefusalReason {
    match from {
        client::RefusalReason::Unspecified => RefusalReason::Unspecified,
        client::RefusalReason::NotStarted => RefusalReason::NotStarted,
        client::RefusalReason::GameOver => RefusalReason::GameOver,
        client::RefusalReason::NotYourTurn => RefusalReason::NotYourTurn,
        client::RefusalReason::Stale => RefusalReason::Stale,
        client::RefusalReason::NoTiles => RefusalReason::NoTiles,
        client::RefusalReason::OffBoard => RefusalReason::OffBoard,
        client::RefusalReason::Occupied => RefusalReason::Occupied,
        client::RefusalReason::DuplicateCell => RefusalReason::DuplicateCell,
        client::RefusalReason::NotOneLine => RefusalReason::NotOneLine,
        client::RefusalReason::Gap => RefusalReason::Gap,
        client::RefusalReason::MissesCentre => RefusalReason::MissesCentre,
        client::RefusalReason::FirstMoveTooShort => RefusalReason::FirstMoveTooShort,
        client::RefusalReason::NotConnected => RefusalReason::NotConnected,
        client::RefusalReason::UnknownLetter => RefusalReason::UnknownLetter,
        client::RefusalReason::NoWordFormed => RefusalReason::NoWordFormed,
        client::RefusalReason::NotAWord => RefusalReason::NotAWord,
        client::RefusalReason::TooManyTiles => RefusalReason::TooManyTiles,
        client::RefusalReason::NotInRack => RefusalReason::NotInRack,
        client::RefusalReason::ExchangeEmpty => RefusalReason::ExchangeEmpty,
        client::RefusalReason::BagTooLow => RefusalReason::BagTooLow,
        client::RefusalReason::Malformed => RefusalReason::Malformed,
    }
}

pub fn refusal(from: &client::Refusal) -> Refusal {
    Refusal {
        reason: refusal_reason(from.reason),
        word: from.word.clone(),
        row: from.cell.map(|cell| number(cell.row)),
        col: from.cell.map(|cell| number(cell.col)),
        detail: from.detail.clone(),
    }
}

/// The answer of the client's preview as one value: the words and the
/// score, or the refusal.
pub fn preview(from: Result<client::Preview, client::Refusal>) -> Preview {
    match from {
        Ok(preview) => Preview {
            score: Some(preview.score),
            words: preview.words.iter().map(scored_word).collect(),
            words_checked: preview.words_checked,
            refusal: None,
        },
        Err(refused) => Preview {
            score: None,
            words: Vec::new(),
            words_checked: true,
            refusal: Some(refusal(&refused)),
        },
    }
}

pub fn move_result(from: &client::MoveOutcome) -> MoveResult {
    MoveResult {
        refusal: from.refusal().map(refusal),
        snapshot: snapshot(from.snapshot()),
    }
}

/// The letter a text of one character holds.
fn letter(text: &str) -> Result<char, InputError> {
    let mut characters = text.chars();
    match (characters.next(), characters.next()) {
        (Some(letter), None) => Ok(letter),
        _ => Err(InputError::Letter {
            characters: text.chars().count(),
        }),
    }
}

/// The placements Dart sends as the rules crate's. Whether they can be
/// played is for the client and the server to say.
pub fn placements(from: &[Placement]) -> Result<Vec<rules::Placement>, InputError> {
    from.iter()
        .map(|placement| {
            let letter = letter(&placement.letter)?;
            Ok(rules::Placement {
                cell: rules::Cell::new(index(placement.row), index(placement.col)),
                tile: if placement.is_blank {
                    rules::PlacedTile::Blank(letter)
                } else {
                    rules::PlacedTile::Letter(letter)
                },
            })
        })
        .collect()
}

/// The rack tiles Dart sends as the rules crate's.
pub fn tiles(from: &[RackTile]) -> Result<Vec<rules::Tile>, InputError> {
    from.iter()
        .map(|tile| match &tile.letter {
            Some(text) => letter(text).map(rules::Tile::Letter),
            None => Ok(rules::Tile::Blank),
        })
        .collect()
}

/// The root secret the app keeps as 32 bytes.
pub fn root_secret(bytes: &[u8]) -> Result<RootSecret, InputError> {
    let bytes = bytes.try_into().map_err(|_| InputError::RootSecretLength {
        length: bytes.len(),
    })?;
    Ok(RootSecret::from_bytes(bytes))
}
