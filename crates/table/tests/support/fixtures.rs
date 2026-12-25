//! The wire fixtures: a fixed set of messages, each as the bytes the Rust
//! code encodes for it. The Dart tests of the widget read the same bytes
//! from the files a test of this crate keeps current.

use vyrds_proto::Message;
use vyrds_proto::refusal::{refusal_for, stale};
use vyrds_proto::v1;
use vyrds_proto::view::without_rack;
use vyrds_rules::{Cell, Move, MoveError, PlacedTile, Placement, PlacementError, Tile};
use vyrds_table::GameId;

use super::{classic, move_bytes};

pub const GAME_ID: GameId = [0xA1; 16];

fn seat(name: &[u8], joined: bool, score: i32) -> v1::Seat {
    v1::Seat {
        joined,
        name: name.to_vec(),
        score,
    }
}

fn tile(letter: &str) -> v1::Tile {
    v1::Tile {
        letter: letter.to_owned(),
        blank: false,
    }
}

fn a_blank() -> v1::Tile {
    v1::Tile {
        letter: String::new(),
        blank: true,
    }
}

fn word(text: &str, row: u32, col: u32, across: bool, score: u32) -> v1::ScoredWord {
    v1::ScoredWord {
        word: text.to_owned(),
        row,
        col,
        across,
        score,
    }
}

/// `HEL` along row 7 from column 6, its `L` played from a blank.
fn board() -> Vec<v1::Placement> {
    [(6, "H", false), (7, "E", false), (8, "L", true)]
        .into_iter()
        .map(|(col, letter, blank)| v1::Placement {
            row: 7,
            col,
            letter: letter.to_owned(),
            blank,
        })
        .collect()
}

/// The two moves of the running game: seat 0 placed the board's tiles,
/// seat 1 exchanged three.
fn history() -> Vec<v1::MoveRecord> {
    use v1::move_record::Kind;
    vec![
        v1::MoveRecord {
            seat: 0,
            kind: Some(Kind::Place(v1::PlaceRecord {
                placements: board(),
                words: vec![word("HEL", 7, 6, true, 10)],
                score: 10,
            })),
        },
        v1::MoveRecord {
            seat: 1,
            kind: Some(Kind::Exchange(v1::ExchangeRecord { count: 3 })),
        },
    ]
}

/// A view with the fields every fixture view shares.
fn view(state: v1::GameState, seat: u32, seats: Vec<v1::Seat>) -> v1::GameView {
    v1::GameView {
        game_id: GAME_ID.to_vec(),
        state: state.into(),
        seat,
        seats,
        board: Vec::new(),
        rack: Vec::new(),
        bag_count: 0,
        to_move: 0,
        move_number: 0,
        history: Vec::new(),
        result: None,
        word_list: Some(v1::WordListId {
            version: 1,
            hash: vec![0x11; 32],
        }),
        ruleset_hash: vec![0x22; 32],
    }
}

fn view_waiting() -> v1::GameView {
    v1::GameView {
        bag_count: 100,
        ..view(
            v1::GameState::Waiting,
            0,
            vec![seat(b"Asha", true, 0), seat(b"", false, 0)],
        )
    }
}

fn view_active() -> v1::GameView {
    v1::GameView {
        board: board(),
        rack: vec![
            tile("Q"),
            a_blank(),
            tile("E"),
            tile("R"),
            tile("T"),
            tile("Y"),
            tile("U"),
        ],
        bag_count: 83,
        move_number: 2,
        history: history(),
        ..view(
            v1::GameState::Active,
            0,
            vec![seat(b"Asha", true, 10), seat(b"Ben", true, 0)],
        )
    }
}

fn view_ended() -> v1::GameView {
    let mut history = history();
    history.push(v1::MoveRecord {
        seat: 1,
        kind: Some(v1::move_record::Kind::Resign(v1::ResignMove {})),
    });
    v1::GameView {
        board: board(),
        rack: vec![tile("Z")],
        bag_count: 0,
        move_number: 3,
        history,
        result: Some(v1::GameResult {
            final_scores: vec![31, -4],
            winners: vec![0],
            went_out: None,
            resigned: Some(1),
        }),
        ..view(
            v1::GameState::Ended,
            1,
            vec![seat(b"Asha", true, 31), seat(b"Ben", true, -4)],
        )
    }
}

fn refusal_of(error: PlacementError) -> v1::MoveRefusal {
    refusal_for(&MoveError::Placement(error))
}

fn placed(row: usize, col: usize, tile: PlacedTile) -> Placement {
    Placement {
        cell: Cell::new(row, col),
        tile,
    }
}

/// Every fixture: its file name without the ending, and the bytes the Rust
/// code encodes for it.
pub fn fixtures() -> Vec<(&'static str, Vec<u8>)> {
    let preview_checked = v1::MovePreview {
        words: vec![word("HELLO", 7, 6, true, 16), word("OX", 7, 10, false, 9)],
        score: 25,
        words_checked: true,
        refusal: None,
    };
    let preview_unchecked = v1::MovePreview {
        words: vec![word("QZX", 7, 7, true, 29)],
        score: 29,
        words_checked: false,
        refusal: None,
    };
    let preview_refused = v1::MovePreview {
        refusal: Some(refusal_of(PlacementError::Gap {
            cell: Cell::new(7, 9),
        })),
        ..v1::MovePreview::default()
    };
    vec![
        (
            "ruleset",
            v1::Ruleset::try_from(&classic())
                .expect("the classic ruleset fits the wire")
                .encode_to_vec(),
        ),
        ("view_waiting", view_waiting().encode_to_vec()),
        ("view_active", view_active().encode_to_vec()),
        ("view_public", without_rack(view_active()).encode_to_vec()),
        ("view_ended", view_ended().encode_to_vec()),
        (
            "refusal_word",
            refusal_of(PlacementError::NotAWord {
                word: "QAT".to_owned(),
            })
            .encode_to_vec(),
        ),
        (
            "refusal_cell",
            refusal_of(PlacementError::Occupied {
                cell: Cell::new(7, 7),
            })
            .encode_to_vec(),
        ),
        ("refusal_stale", stale(1, 2).encode_to_vec()),
        ("preview_checked", preview_checked.encode_to_vec()),
        ("preview_unchecked", preview_unchecked.encode_to_vec()),
        ("preview_refused", preview_refused.encode_to_vec()),
        (
            "move_place",
            move_bytes(&Move::Place(vec![
                placed(7, 9, PlacedTile::Letter('L')),
                placed(7, 10, PlacedTile::Blank('O')),
            ])),
        ),
        (
            "move_place_corner",
            move_bytes(&Move::Place(vec![placed(0, 0, PlacedTile::Letter('A'))])),
        ),
        (
            "move_exchange",
            move_bytes(&Move::Exchange(vec![Tile::Letter('Q'), Tile::Blank])),
        ),
        ("move_pass", move_bytes(&Move::Pass)),
        ("move_resign", move_bytes(&Move::Resign)),
    ]
}
