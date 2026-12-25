mod support;

use prost::Message;
use support::Dice;
use vyrds_proto::v1;
use vyrds_proto::view::{UnreadableView, holds_rack, without_rack};

fn tile(letter: &str) -> v1::Tile {
    v1::Tile {
        letter: letter.to_owned(),
        blank: false,
    }
}

fn blank() -> v1::Tile {
    v1::Tile {
        letter: String::new(),
        blank: true,
    }
}

/// A view of a running game of two seats, made for seat 1, with one word
/// on the board and a rack of seven.
fn running_view() -> v1::GameView {
    let placed = |col, letter: &str| v1::Placement {
        row: 7,
        col,
        letter: letter.to_owned(),
        blank: false,
    };
    let board = vec![placed(7, "T"), placed(8, "E"), placed(9, "A")];
    v1::GameView {
        game_id: vec![0xA1; 16],
        state: v1::GameState::Active.into(),
        seat: 1,
        seats: vec![
            v1::Seat {
                joined: true,
                name: vec![1, 2, 3],
                score: 6,
            },
            v1::Seat {
                joined: true,
                name: vec![4, 5],
                score: 0,
            },
        ],
        board: board.clone(),
        rack: vec![
            tile("Q"),
            blank(),
            tile("E"),
            tile("R"),
            tile("T"),
            tile("Y"),
            tile("U"),
        ],
        bag_count: 83,
        to_move: 1,
        move_number: 1,
        history: vec![v1::MoveRecord {
            seat: 0,
            kind: Some(v1::move_record::Kind::Place(v1::PlaceRecord {
                placements: board,
                words: vec![v1::ScoredWord {
                    word: "TEA".to_owned(),
                    row: 7,
                    col: 7,
                    across: true,
                    score: 6,
                }],
                score: 6,
            })),
        }],
        result: None,
        word_list: Some(v1::WordListId {
            version: 1,
            hash: vec![0x11; 32],
        }),
        ruleset_hash: vec![0x22; 32],
    }
}

// spec: wire-contract/a-view-can-be-shown-without-its-rack
#[test]
fn the_rack_is_removed_and_nothing_else() {
    let view = running_view();
    assert_eq!(view.rack.len(), 7);

    let public = without_rack(view.clone());

    assert!(public.rack.is_empty());
    assert_eq!(public.seat, 1, "the seat the view was made for is kept");
    let mut expected = view.clone();
    expected.rack.clear();
    assert_eq!(public, expected);
    let v1::GameView {
        game_id,
        state,
        seat,
        seats,
        board,
        rack,
        bag_count,
        to_move,
        move_number,
        history,
        result,
        word_list,
        ruleset_hash,
    } = public.clone();
    assert_eq!(rack, Vec::new());
    assert_eq!(
        (game_id, state, seat, seats, board, bag_count),
        (
            view.game_id,
            view.state,
            view.seat,
            view.seats,
            view.board,
            view.bag_count
        )
    );
    assert_eq!(
        (
            to_move,
            move_number,
            history,
            result,
            word_list,
            ruleset_hash
        ),
        (
            view.to_move,
            view.move_number,
            view.history,
            view.result,
            view.word_list,
            view.ruleset_hash
        )
    );
    assert_eq!(without_rack(public.clone()), public);
}

// spec: wire-contract/a-view-can-be-shown-without-its-rack
#[test]
fn an_ended_view_keeps_its_result_without_its_rack() {
    let mut view = running_view();
    view.state = v1::GameState::Ended.into();
    view.result = Some(v1::GameResult {
        final_scores: vec![6, -9],
        winners: vec![0],
        went_out: None,
        resigned: Some(1),
    });

    let public = without_rack(view.clone());

    assert!(public.rack.is_empty());
    assert_eq!(public.result, view.result);
    assert_eq!(public.state, view.state);
}

// spec: wire-contract/a-view-can-be-shown-without-its-rack
#[test]
fn encoded_bytes_tell_whether_they_hold_a_rack() {
    let view = running_view();
    let with_rack = view.encode_to_vec();
    let without = without_rack(view).encode_to_vec();

    assert_eq!(holds_rack(&with_rack), Ok(true));
    assert_eq!(holds_rack(&without), Ok(false));
    assert!(without.len() < with_rack.len());
    assert_eq!(holds_rack(&[]), Ok(false), "an empty view has no rack");
}

// spec: wire-contract/a-view-can-be-shown-without-its-rack
#[test]
fn one_tile_is_a_rack() {
    let mut view = without_rack(running_view());
    view.rack = vec![blank()];

    assert_eq!(holds_rack(&view.encode_to_vec()), Ok(true));

    view.rack = vec![tile("Z")];
    assert_eq!(holds_rack(&view.encode_to_vec()), Ok(true));
}

// spec: wire-contract/a-view-can-be-shown-without-its-rack
#[test]
fn bytes_that_are_no_view_are_an_error() {
    let whole = running_view().encode_to_vec();
    let cut_inside_the_rack = &whole[..whole.len() - 40];

    for bytes in [
        &[0xFF, 0xFF, 0xFF][..],
        &[0x32][..],
        &[0x32, 0x05, 0x0A][..],
        cut_inside_the_rack,
    ] {
        let answer = holds_rack(bytes);
        assert!(
            matches!(answer, Err(UnreadableView { .. })),
            "{bytes:?}: {answer:?}"
        );
    }
    let error = holds_rack(&[0xFF]).unwrap_err();
    assert_eq!(error.to_string(), "the bytes are not a view of a game");
    assert!(std::error::Error::source(&error).is_some());
}

// spec: wire-contract/a-view-can-be-shown-without-its-rack
#[test]
fn damaged_bytes_are_an_answer_or_an_error_and_never_a_panic() {
    let whole = running_view().encode_to_vec();
    let mut dice = Dice::new(41);
    let mut errors = 0;

    for _ in 0..2000 {
        let damaged = dice.damaged(&whole);
        match holds_rack(&damaged) {
            Ok(held) => {
                let decoded = v1::GameView::decode(damaged.as_slice()).unwrap();
                assert_eq!(held, !decoded.rack.is_empty());
            }
            Err(_) => {
                assert!(v1::GameView::decode(damaged.as_slice()).is_err());
                errors += 1;
            }
        }
    }

    assert!(errors > 100, "only {errors} damaged views were unreadable");
}
