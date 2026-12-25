mod support;

use support::{
    GAME_ID, across, active_view, blank, ended_view, letter, passed, rack, refused, sealed_name,
    small_ruleset, small_ruleset_message, small_words, table, view_after, wire_placements,
};
use vyrds_client::table::{LastMove, MoveKind, Phase, SeatSnapshot, ViewError, read_ruleset};
use vyrds_proto::convert::ConvertError;
use vyrds_proto::v1;
use vyrds_proto::v1::move_record::Kind;
use vyrds_rules::{Cell, GameResult, PlacementError, ScoredWord, Tile};

fn named(name: &str, score: i32) -> SeatSnapshot {
    SeatSnapshot {
        name: Some(name.to_owned()),
        score,
        joined: true,
    }
}

// spec: game-client/a-move-is-previewed-before-it-is-sent
#[test]
fn a_view_is_kept_as_plain_values() {
    let on_the_board = [letter(4, 4, 'C'), letter(4, 5, 'A'), blank(4, 6, 'T')];
    let mut view = view_after("EATS?XR", 3, &on_the_board);
    view.seats[0].score = 8;
    view.seats[1].score = -2;
    view.bag_count = 21;
    view.to_move = 1;

    let table = table(&view);
    let snapshot = table.snapshot();

    assert_eq!(snapshot.game_id, GAME_ID);
    assert_eq!(snapshot.ruleset, small_ruleset());
    assert_eq!(snapshot.phase, Phase::Active);
    assert_eq!(snapshot.seat, 0);
    assert_eq!(snapshot.seats, [named("Asha", 8), named("Ben", -2)]);
    assert_eq!(snapshot.board, on_the_board);
    assert_eq!(snapshot.rack, rack("EATS?XR"));
    assert_eq!(snapshot.rack[4], Tile::Blank);
    assert_eq!((snapshot.bag_count, snapshot.to_move), (21, 1));
    assert_eq!(snapshot.move_number, 3);
    assert_eq!((&snapshot.last_move, &snapshot.result), (&None, &None));
    assert_eq!(snapshot.word_list, small_words().id());
    assert!(!snapshot.is_my_turn());
}

// spec: game-client/names-are-encrypted-between-the-players
#[test]
fn a_name_that_does_not_decrypt_is_unknown_and_the_view_is_still_read() {
    let mut view = active_view("EATSCXR");
    view.seats[0].name = b"script seat 0".to_vec();
    view.seats[1].name = sealed_name("Ben", 9);
    view.seats[1].name[40] ^= 1;
    view.seats.push(v1::Seat {
        joined: true,
        name: vyrds_client::names::seal("Cy", &[0x99; 32], &GAME_ID, [3; 24]).unwrap(),
        score: 0,
    });
    view.seats.push(v1::Seat {
        joined: false,
        name: sealed_name("Nobody yet", 4),
        score: 0,
    });
    view.state = v1::GameState::Waiting.into();
    view.rack.clear();

    let table = table(&view);
    let seats = &table.snapshot().seats;

    assert_eq!(seats.len(), 4);
    assert!(seats.iter().all(|seat| seat.name.is_none()));
    assert_eq!(
        seats.iter().map(|seat| seat.joined).collect::<Vec<_>>(),
        [true, true, true, false]
    );
    assert_eq!(table.snapshot().phase, Phase::Waiting);
}

// spec: game-client/a-move-is-previewed-before-it-is-sent
#[test]
fn the_last_move_is_shown_as_every_seat_may_see_it() {
    let cat = across(4, 4, "CAT");
    let placed = v1::MoveRecord {
        seat: 1,
        kind: Some(Kind::Place(v1::PlaceRecord {
            placements: wire_placements(&cat),
            words: vec![v1::ScoredWord {
                word: "CAT".to_owned(),
                row: 4,
                col: 4,
                across: true,
                score: 14,
            }],
            score: 14,
        })),
    };
    let exchanged = v1::MoveRecord {
        seat: 0,
        kind: Some(Kind::Exchange(v1::ExchangeRecord { count: 3 })),
    };
    let resigned = v1::MoveRecord {
        seat: 1,
        kind: Some(Kind::Resign(v1::ResignMove {})),
    };
    let quiet = |seat: usize, kind: MoveKind| LastMove {
        seat,
        kind,
        placements: Vec::new(),
        words: Vec::new(),
        score: 0,
        exchanged: 0,
    };
    let last_after = |history: Vec<v1::MoveRecord>| {
        let mut view = view_after("EATSCXR", 4, &cat);
        view.history = history;
        table(&view).snapshot().last_move.clone()
    };

    assert_eq!(last_after(Vec::new()), None);
    assert_eq!(
        last_after(vec![passed(0), placed.clone()]),
        Some(LastMove {
            placements: cat.clone(),
            words: vec![ScoredWord {
                word: "CAT".to_owned(),
                start: Cell::new(4, 4),
                across: true,
                score: 14,
            }],
            score: 14,
            ..quiet(1, MoveKind::Place)
        })
    );
    assert_eq!(
        last_after(vec![placed.clone(), exchanged]),
        Some(LastMove {
            exchanged: 3,
            ..quiet(0, MoveKind::Exchange)
        })
    );
    assert_eq!(
        last_after(vec![placed.clone(), passed(1)]),
        Some(quiet(1, MoveKind::Pass))
    );
    assert_eq!(
        last_after(vec![placed, resigned]),
        Some(quiet(1, MoveKind::Resign))
    );
}

// spec: game-client/two-clients-finish-a-game-against-a-server
#[test]
fn an_ended_game_shows_its_result() {
    let table = table(&ended_view("EATSCXR", 6));
    let snapshot = table.snapshot();

    assert_eq!(snapshot.phase, Phase::Ended);
    assert_eq!(
        snapshot.result,
        Some(GameResult {
            final_scores: vec![-7, -9],
            winners: vec![0],
            went_out: None,
            resigned: Some(1),
        })
    );
    assert_eq!(
        snapshot.last_move.as_ref().map(|last| last.kind),
        Some(MoveKind::Resign)
    );
    assert!(!snapshot.is_my_turn());
}

// spec: game-client/a-move-is-previewed-before-it-is-sent
#[test]
fn a_view_that_cannot_be_the_game_is_refused() {
    let base = || view_after("EATSCXR", 2, &across(4, 4, "CAT"));
    let change = |edit: fn(&mut v1::GameView)| {
        let mut view = base();
        edit(&mut view);
        refused(&view)
    };
    let tile = |row, col, letter: &str| v1::Placement {
        row,
        col,
        letter: letter.to_owned(),
        blank: false,
    };

    assert_eq!(
        change(|view| view.game_id.truncate(15)),
        ViewError::GameIdLength { length: 15 }
    );
    assert_eq!(
        change(|view| view.game_id = vec![0x12; 16]),
        ViewError::AnotherGame
    );
    assert_eq!(
        change(|view| view.state = 0),
        ViewError::UnknownState { state: 0 }
    );
    assert_eq!(
        change(|view| view.state = 77),
        ViewError::UnknownState { state: 77 }
    );
    assert_eq!(
        change(|view| view.seats.truncate(1)),
        ViewError::SeatCount { seats: 1 }
    );
    assert_eq!(
        change(|view| view.seats = vec![v1::Seat::default(); 5]),
        ViewError::SeatCount { seats: 5 }
    );
    assert_eq!(
        change(|view| view.seat = 2),
        ViewError::NoSuchSeat {
            field: "seat",
            seat: 2,
            seats: 2
        }
    );
    assert_eq!(
        change(|view| view.to_move = 9),
        ViewError::NoSuchSeat {
            field: "to_move",
            seat: 9,
            seats: 2
        }
    );
    assert_eq!(change(|view| view.word_list = None), ViewError::NoWordList);
    assert_eq!(
        change(|view| view.word_list = Some(v1::WordListId {
            version: 1,
            hash: vec![0; 31]
        })),
        ViewError::Convert(ConvertError::HashLength { length: 31 })
    );

    let off_board = change(|view| view.board[0].col = 9);
    assert_eq!(
        off_board,
        ViewError::Board(PlacementError::OffBoard {
            cell: Cell::new(4, 9)
        })
    );
    let mut twice = base();
    twice.board.push(tile(4, 5, "E"));
    assert_eq!(
        refused(&twice),
        ViewError::Board(PlacementError::Occupied {
            cell: Cell::new(4, 5)
        })
    );
    let mut strange = base();
    strange.board.push(tile(0, 0, "Q"));
    assert_eq!(
        refused(&strange),
        ViewError::Board(PlacementError::UnknownLetter { letter: 'Q' })
    );
    let mut long_letter = base();
    long_letter.board.push(tile(0, 0, "AB"));
    assert_eq!(
        refused(&long_letter),
        ViewError::Convert(ConvertError::LongLetter { chars: 2 })
    );
    let mut no_letter = base();
    no_letter.board.push(tile(0, 0, ""));
    assert_eq!(
        refused(&no_letter),
        ViewError::Convert(ConvertError::EmptyLetter)
    );
}

// spec: game-client/a-move-is-previewed-before-it-is-sent
#[test]
fn a_rack_that_cannot_be_a_rack_is_refused() {
    let with_rack = |tiles: Vec<v1::Tile>| {
        let mut view = active_view("");
        view.rack = tiles;
        refused(&view)
    };
    let tile = |letter: &str, blank| v1::Tile {
        letter: letter.to_owned(),
        blank,
    };

    assert_eq!(
        with_rack(vec![tile("A", false); 8]),
        ViewError::RackTooLarge { tiles: 8, limit: 7 }
    );
    assert_eq!(
        with_rack(vec![tile("A", false), tile("Q", false)]),
        ViewError::UnknownRackLetter
    );
    assert_eq!(
        with_rack(vec![tile("A", true)]),
        ViewError::Convert(ConvertError::BlankWithLetter)
    );
    assert_eq!(
        with_rack(vec![tile("", false)]),
        ViewError::Convert(ConvertError::EmptyLetter)
    );
    assert!(
        !ViewError::UnknownRackLetter.to_string().contains('Q'),
        "a refusal names no tile of the rack"
    );
}

// spec: game-client/two-clients-finish-a-game-against-a-server
#[test]
fn a_result_that_does_not_fit_the_game_is_refused() {
    let change = |edit: fn(&mut v1::GameView)| {
        let mut view = ended_view("EATSCXR", 6);
        edit(&mut view);
        refused(&view)
    };
    assert_eq!(
        change(|view| view.result = None),
        ViewError::EndWithoutResult
    );
    assert_eq!(
        change(|view| view.state = v1::GameState::Active.into()),
        ViewError::ResultWithoutEnd
    );
    assert_eq!(
        change(|view| view.result.as_mut().unwrap().final_scores.push(1)),
        ViewError::ScoreCount {
            scores: 3,
            seats: 2
        }
    );
    assert_eq!(
        change(|view| view.result.as_mut().unwrap().winners = vec![0, 2]),
        ViewError::NoSuchSeat {
            field: "winners",
            seat: 2,
            seats: 2
        }
    );
    assert_eq!(
        change(|view| view.result.as_mut().unwrap().went_out = Some(4)),
        ViewError::NoSuchSeat {
            field: "went_out",
            seat: 4,
            seats: 2
        }
    );
    assert_eq!(
        change(|view| view.result.as_mut().unwrap().resigned = Some(2)),
        ViewError::NoSuchSeat {
            field: "resigned",
            seat: 2,
            seats: 2
        }
    );
    assert_eq!(
        change(|view| view.history = vec![v1::MoveRecord {
            seat: 1,
            kind: None
        }]),
        ViewError::MoveWithoutKind
    );
    assert_eq!(
        change(|view| view.history = vec![v1::MoveRecord {
            seat: 3,
            kind: Some(Kind::Pass(v1::PassMove {}))
        }]),
        ViewError::NoSuchSeat {
            field: "history",
            seat: 3,
            seats: 2
        }
    );
}

// spec: game-client/a-move-is-previewed-before-it-is-sent
#[test]
fn the_ruleset_of_an_answer_is_checked() {
    let sent = small_ruleset_message();
    let mut even = sent.clone();
    even.board.pop();

    assert_eq!(read_ruleset(Some(&sent)), Ok(small_ruleset()));
    assert_eq!(read_ruleset(None), Err(ViewError::NoRuleset));
    assert!(matches!(
        read_ruleset(Some(&even)),
        Err(ViewError::Convert(ConvertError::Unplayable(_)))
    ));
    assert!(matches!(
        read_ruleset(Some(&v1::Ruleset::default())),
        Err(ViewError::Convert(ConvertError::Unplayable(_)))
    ));
}

// spec: game-client/a-move-is-previewed-before-it-is-sent
#[test]
fn a_later_view_replaces_an_earlier_one_and_never_the_other_way() {
    let mut waiting = active_view("");
    waiting.state = v1::GameState::Waiting.into();
    waiting.seats[1] = v1::Seat::default();
    let started = table(&active_view("EATSCXR"));
    let waiting = table(&waiting);
    let moved = table(&view_after("EATSCXR", 1, &[]));

    assert!(started.is_current_after(&waiting));
    assert!(!waiting.is_current_after(&started));
    assert!(moved.is_current_after(&started));
    assert!(!started.is_current_after(&moved));
    assert!(started.is_current_after(&started.clone()));
}

// spec: game-client/a-move-is-previewed-before-it-is-sent
#[test]
fn a_snapshot_is_printed_without_names_or_tiles() {
    let view = view_after("EATSCXR", 2, &across(4, 4, "CAT"));

    let printed = format!("{:?}", table(&view).snapshot());

    assert!(!printed.contains("Asha"), "{printed}");
    assert!(!printed.contains("Letter"), "{printed}");
    assert!(printed.contains("rack_tiles: 7"), "{printed}");
    assert!(printed.contains("board_tiles: 3"), "{printed}");
}
