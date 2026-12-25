mod support;

use support::small_ruleset;
use vyrds_bridge::api::values::{
    BoardTile, CellBonus, GameResult, LastMove, LetterPoints, MoveKind, Phase, Placement, Preview,
    RackTile, Refusal, RefusalReason, ScoredWord, SeatSnapshot,
};
use vyrds_bridge::api::{BridgeError, BridgeErrorKind};
use vyrds_bridge::mapping::{self, InputError};
use vyrds_client as client;
use vyrds_client::{InviteError, LinkError, NameError, SessionError, StatusKind};
use vyrds_lexicon::ListId;
use vyrds_rules as rules;
use vyrds_rules::{Cell, PlacedTile, Tile};

fn seat(name: Option<&str>, score: i32) -> client::SeatSnapshot {
    client::SeatSnapshot {
        name: name.map(str::to_owned),
        score,
        joined: true,
    }
}

fn ended_game() -> client::Snapshot {
    let placed = rules::Placement {
        cell: Cell::new(1, 2),
        tile: PlacedTile::Letter('A'),
    };
    let blank = rules::Placement {
        cell: Cell::new(1, 3),
        tile: PlacedTile::Blank('X'),
    };
    client::Snapshot {
        game_id: [7; 16],
        ruleset: small_ruleset(),
        phase: client::Phase::Ended,
        seat: 1,
        seats: vec![seat(Some("Asha"), 31), seat(None, -4)],
        board: vec![placed, blank],
        rack: vec![Tile::Letter('X'), Tile::Blank],
        bag_count: 12,
        to_move: 0,
        move_number: 9,
        last_move: Some(client::LastMove {
            seat: 0,
            kind: client::MoveKind::Place,
            placements: vec![blank],
            words: vec![rules::ScoredWord {
                word: "AX".to_owned(),
                start: Cell::new(1, 2),
                across: true,
                score: 2,
            }],
            score: 2,
            exchanged: 0,
        }),
        result: Some(rules::GameResult {
            final_scores: vec![31, -4],
            winners: vec![0],
            went_out: Some(0),
            resigned: None,
        }),
        word_list: ListId {
            version: 1,
            hash: [9; 32],
        },
    }
}

// spec: example-app/the-example-app-implements-gamebackend-through-the-bridge
#[test]
fn a_client_snapshot_crosses_with_its_tile_its_rack_its_seats_and_its_result() {
    let crossed = mapping::snapshot(&ended_game());

    assert_eq!(crossed.phase, Phase::Ended);
    assert_eq!((crossed.seat, crossed.to_move), (1, 0));
    assert_eq!((crossed.bag_count, crossed.move_number), (12, 9));
    assert_eq!(
        crossed.seats,
        [
            SeatSnapshot {
                name: Some("Asha".to_owned()),
                score: 31,
                joined: true
            },
            SeatSnapshot {
                name: None,
                score: -4,
                joined: true
            },
        ]
    );
    assert_eq!(
        crossed.board,
        [
            BoardTile {
                row: 1,
                col: 2,
                letter: "A".to_owned(),
                is_blank: false
            },
            BoardTile {
                row: 1,
                col: 3,
                letter: "X".to_owned(),
                is_blank: true
            },
        ]
    );
    assert_eq!(
        crossed.rack,
        [
            RackTile {
                letter: Some("X".to_owned())
            },
            RackTile { letter: None },
        ]
    );
    assert_eq!(
        crossed.last_move,
        Some(LastMove {
            seat: 0,
            kind: MoveKind::Place,
            placements: vec![Placement {
                row: 1,
                col: 3,
                letter: "X".to_owned(),
                is_blank: true
            }],
            words: vec![ScoredWord {
                word: "AX".to_owned(),
                score: 2
            }],
            score: 2,
            exchanged: 0,
        })
    );
    assert_eq!(
        crossed.result,
        Some(GameResult {
            final_scores: vec![31, -4],
            winners: vec![0],
            went_out: Some(0),
            resigned: None,
        })
    );
}

// spec: example-app/the-example-app-implements-gamebackend-through-the-bridge
#[test]
fn a_snapshot_of_a_waiting_game_crosses_with_a_free_seat_and_no_result() {
    let mut waiting = ended_game();
    waiting.phase = client::Phase::Waiting;
    waiting.seats[1].joined = false;
    waiting.board.clear();
    waiting.rack.clear();
    waiting.last_move = None;
    waiting.result = None;

    let crossed = mapping::snapshot(&waiting);

    assert_eq!(crossed.phase, Phase::Waiting);
    assert!(!crossed.seats[1].joined);
    assert!(crossed.board.is_empty() && crossed.rack.is_empty());
    assert_eq!((crossed.last_move, crossed.result), (None, None));
}

// spec: example-app/the-example-app-implements-gamebackend-through-the-bridge
#[test]
fn a_ruleset_crosses_cell_by_cell_from_the_top_row() {
    let crossed = mapping::ruleset(&small_ruleset());

    assert_eq!(crossed.cols, 5);
    assert_eq!(crossed.cells.len(), 15);
    let plain = CellBonus { letter: 1, word: 1 };
    for (place, cell) in crossed.cells.iter().enumerate() {
        let expected = match place {
            7 => CellBonus { letter: 1, word: 2 },
            14 => CellBonus { letter: 3, word: 1 },
            _ => plain,
        };
        assert_eq!(*cell, expected, "cell {place}");
    }
    assert_eq!(
        crossed.letters,
        [
            LetterPoints {
                letter: "A".to_owned(),
                points: 1
            },
            LetterPoints {
                letter: "X".to_owned(),
                points: 8
            },
        ]
    );
    assert_eq!((crossed.rack_size, crossed.all_tiles_bonus), (7, 50));
}

// spec: example-app/the-bridge-holds-glue-only
#[test]
fn a_refusal_crosses_with_its_reason_its_word_and_its_cell() {
    let refused = client::Refusal {
        reason: client::RefusalReason::NotAWord,
        word: Some("AXA".to_owned()),
        cell: Some(Cell::new(1, 2)),
        detail: "AXA is not a word".to_owned(),
    };

    assert_eq!(
        mapping::refusal(&refused),
        Refusal {
            reason: RefusalReason::NotAWord,
            word: Some("AXA".to_owned()),
            row: Some(1),
            col: Some(2),
            detail: "AXA is not a word".to_owned(),
        }
    );

    let bare = client::Refusal {
        reason: client::RefusalReason::NotYourTurn,
        word: None,
        cell: None,
        detail: String::new(),
    };
    let crossed = mapping::refusal(&bare);
    assert_eq!(crossed.reason, RefusalReason::NotYourTurn);
    assert_eq!((crossed.word, crossed.row, crossed.col), (None, None, None));
}

// spec: example-app/the-bridge-holds-glue-only
#[test]
fn every_reason_of_the_client_crosses_under_its_own_name() {
    let mut crossed = 0;
    for number in 0..64 {
        let Ok(reason) = client::RefusalReason::try_from(number) else {
            continue;
        };
        let theirs = format!("{reason:?}");
        let ours = format!("{:?}", mapping::refusal_reason(reason));
        assert_eq!(ours, theirs);
        crossed += 1;
    }
    assert_eq!(crossed, 22);
}

// spec: example-app/the-bridge-holds-glue-only
#[test]
fn a_preview_crosses_as_its_words_and_score_or_as_its_refusal() {
    let accepted = client::Preview {
        words: vec![rules::ScoredWord {
            word: "AX".to_owned(),
            start: Cell::new(1, 2),
            across: true,
            score: 18,
        }],
        score: 18,
        words_checked: false,
    };
    assert_eq!(
        mapping::preview(Ok(accepted)),
        Preview {
            score: Some(18),
            words: vec![ScoredWord {
                word: "AX".to_owned(),
                score: 18
            }],
            words_checked: false,
            refusal: None,
        }
    );

    let refused = client::Refusal {
        reason: client::RefusalReason::MissesCentre,
        word: None,
        cell: None,
        detail: "the first move must cover the centre".to_owned(),
    };
    let crossed = mapping::preview(Err(refused.clone()));
    assert_eq!((crossed.score, crossed.words.len()), (None, 0));
    assert_eq!(crossed.refusal, Some(mapping::refusal(&refused)));
}

// spec: example-app/the-bridge-holds-glue-only
#[test]
fn a_move_outcome_crosses_with_its_refusal_and_the_game_after_it() {
    let game = ended_game();
    let accepted = client::MoveOutcome::Accepted {
        snapshot: game.clone(),
    };
    let crossed = mapping::move_result(&accepted);
    assert_eq!(crossed.refusal, None);
    assert_eq!(crossed.snapshot, mapping::snapshot(&game));

    let refusal = client::Refusal {
        reason: client::RefusalReason::GameOver,
        word: None,
        cell: None,
        detail: "the game is over".to_owned(),
    };
    let refused = client::MoveOutcome::Refused {
        refusal: refusal.clone(),
        snapshot: game.clone(),
    };
    let crossed = mapping::move_result(&refused);
    assert_eq!(crossed.refusal, Some(mapping::refusal(&refusal)));
    assert_eq!(crossed.snapshot, mapping::snapshot(&game));
}

// spec: example-app/the-bridge-holds-glue-only
#[test]
fn what_dart_sends_becomes_the_clients_placements_and_tiles() {
    let sent = [
        Placement {
            row: 7,
            col: 8,
            letter: "Q".to_owned(),
            is_blank: false,
        },
        Placement {
            row: 7,
            col: 9,
            letter: "I".to_owned(),
            is_blank: true,
        },
    ];
    assert_eq!(
        mapping::placements(&sent),
        Ok(vec![
            rules::Placement {
                cell: Cell::new(7, 8),
                tile: PlacedTile::Letter('Q')
            },
            rules::Placement {
                cell: Cell::new(7, 9),
                tile: PlacedTile::Blank('I')
            },
        ])
    );

    let rack = [
        RackTile {
            letter: Some("Q".to_owned()),
        },
        RackTile { letter: None },
    ];
    assert_eq!(
        mapping::tiles(&rack),
        Ok(vec![Tile::Letter('Q'), Tile::Blank])
    );
}

// spec: example-app/the-bridge-holds-glue-only
#[test]
fn a_letter_that_is_not_one_character_and_a_short_root_secret_are_bad_input() {
    for (text, characters) in [("", 0), ("QU", 2)] {
        let placement = Placement {
            row: 0,
            col: 0,
            letter: text.to_owned(),
            is_blank: false,
        };
        let expected = InputError::Letter { characters };
        assert_eq!(mapping::placements(&[placement]), Err(expected));
        let tile = RackTile {
            letter: Some(text.to_owned()),
        };
        assert_eq!(mapping::tiles(&[tile]), Err(expected));
    }

    let short = mapping::root_secret(&[1; 31]).unwrap_err();
    assert_eq!(short, InputError::RootSecretLength { length: 31 });
    assert_eq!(mapping::root_secret(&[5; 32]).unwrap().to_bytes(), [5; 32]);

    let crossed = BridgeError::from(short);
    assert_eq!(crossed.kind, BridgeErrorKind::BadInput);
    assert_eq!(
        crossed.message,
        "a root secret is 32 bytes, and this one has 31"
    );
}

// spec: example-app/the-bridge-holds-glue-only
#[test]
fn a_failed_link_and_a_bad_input_cross_as_two_kinds_of_one_error() {
    let unavailable = LinkError::Status {
        kind: StatusKind::Unavailable,
        message: "the server is stopping".to_owned(),
    };
    let crossed = BridgeError::from(SessionError::from(unavailable));
    assert_eq!(crossed.kind, BridgeErrorKind::LinkFailed);
    assert!(crossed.message.contains("the server is stopping"));

    let not_https = LinkError::NotHttps {
        address: "plain".to_owned(),
    };
    assert_eq!(BridgeError::from(not_https).kind, BridgeErrorKind::BadInput);

    let invite = BridgeError::from(InviteError::Prefix);
    assert_eq!(invite.kind, BridgeErrorKind::BadInput);
    assert_eq!(invite.message, InviteError::Prefix.to_string());

    let name = SessionError::from(NameError::TooLong {
        bytes: 49,
        limit: 48,
    });
    assert_eq!(BridgeError::from(name).kind, BridgeErrorKind::BadInput);
}
