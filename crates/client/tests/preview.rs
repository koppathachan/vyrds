mod support;

use support::{
    across, active_view, blank, ended_view, letter, small_ruleset, small_words, table, view_after,
};
use vyrds_client::table::{Preview, Refusal, RefusalReason};
use vyrds_lexicon::WordList;
use vyrds_proto::refusal::refusal_for;
use vyrds_proto::v1;
use vyrds_rules::{Board, Cell, MoveError, PlacementError, ScoredWord, Tile, evaluate};

fn word(text: &str, row: usize, col: usize, across: bool, score: u32) -> ScoredWord {
    ScoredWord {
        word: text.to_owned(),
        start: Cell::new(row, col),
        across,
        score,
    }
}

/// The refusal the server gives for this refusal of the rules.
fn as_the_server_says(error: MoveError) -> Refusal {
    Refusal::from(&refusal_for(&error))
}

// spec: game-client/a-move-is-previewed-before-it-is-sent
#[test]
fn with_the_word_list_a_preview_gives_the_words_and_the_score() {
    let words = small_words();
    let table = table(&active_view("CATSEXR"));

    let preview = table.preview(&across(4, 4, "CAT"), Some(&words));

    assert_eq!(
        preview,
        Ok(Preview {
            words: vec![word("CAT", 4, 4, true, 14)],
            score: 14,
            words_checked: true,
        })
    );
}

// spec: game-client/a-move-is-previewed-before-it-is-sent
#[test]
fn a_preview_scores_as_the_rules_do_on_the_board_of_the_view() {
    let words = small_words();
    let cat = across(4, 4, "CAT");
    let table = table(&view_after("SATEEXR", 2, &cat));
    let ruleset = small_ruleset();
    let mut board = Board::empty(&ruleset);
    for tile in &cat {
        board.put(&ruleset, *tile).unwrap();
    }

    let hooked = table.preview(&[letter(4, 7, 'S')], Some(&words)).unwrap();
    let crossed = table.preview(&[letter(3, 5, 'T')], Some(&words)).unwrap();
    let both_ways = table
        .preview(&[letter(5, 4, 'A'), letter(5, 5, 'T')], Some(&words))
        .unwrap_err();

    assert_eq!(hooked.words, [word("CATS", 4, 4, true, 6)]);
    assert_eq!(hooked.score, 6);
    assert_eq!(crossed.words, [word("TA", 3, 5, false, 2)]);
    for (placements, preview) in [
        (vec![letter(4, 7, 'S')], hooked),
        (vec![letter(3, 5, 'T')], crossed),
    ] {
        let play = evaluate(&board, &ruleset, &placements, &words).unwrap();
        assert_eq!((preview.words, preview.score), (play.words, play.score));
    }
    assert_eq!(both_ways.reason, RefusalReason::NotAWord);
    assert_eq!(both_ways.word.as_deref(), Some("CA"));
}

// spec: game-client/a-move-is-previewed-before-it-is-sent
#[test]
fn a_whole_rack_earns_the_all_tiles_bonus() {
    let table = table(&active_view("CASTERS"));

    let preview = table
        .preview(&across(4, 1, "CASTERS"), Some(&small_words()))
        .unwrap();

    assert_eq!(preview.words, [word("CASTERS", 4, 1, true, 22)]);
    assert_eq!(preview.score, 72);
}

// spec: game-client/a-move-is-previewed-before-it-is-sent
#[test]
fn a_bad_word_is_refused_and_named() {
    let table = table(&active_view("CATSEXR"));

    let refusal = table
        .preview(&across(4, 4, "XAT"), Some(&small_words()))
        .unwrap_err();

    assert_eq!(
        refusal,
        Refusal {
            reason: RefusalReason::NotAWord,
            word: Some("XAT".to_owned()),
            cell: None,
            detail: "XAT is not in the lexicon".to_owned(),
        }
    );
}

// spec: game-client/a-move-is-previewed-before-it-is-sent
#[test]
fn without_the_list_the_words_are_not_checked() {
    let table = table(&active_view("CATSEXR"));

    let preview = table.preview(&across(4, 4, "XAT"), None);

    assert_eq!(
        preview,
        Ok(Preview {
            words: vec![word("XAT", 4, 4, true, 24)],
            score: 24,
            words_checked: false,
        })
    );
}

// spec: game-client/a-fetched-word-list-is-checked-against-the-games-pin
#[test]
fn a_list_the_game_is_not_pinned_to_checks_no_word() {
    let table = table(&active_view("CATSEXR"));
    let newer = WordList::from_words(2, ["CAT"]).unwrap();
    let same_version = WordList::from_words(1, ["CAT"]).unwrap();

    for other in [newer, same_version] {
        let preview = table.preview(&across(4, 4, "XAT"), Some(&other)).unwrap();

        assert!(!preview.words_checked);
        assert_eq!(preview.score, 24);
    }
}

// spec: game-client/a-move-is-previewed-before-it-is-sent
#[test]
fn a_tile_the_rack_lacks_is_refused() {
    let words = small_words();
    let no_a = table(&active_view("CTSEXRR"));
    let one_e = table(&active_view("CATSEXR"));
    let two_tiles = table(&active_view("CA"));

    let lacking = no_a.preview(&across(4, 4, "CAT"), Some(&words));
    let used_twice = one_e.preview(&across(4, 4, "SEE"), None);
    let no_blank = one_e.preview(&[letter(4, 4, 'A'), blank(4, 5, 'T')], Some(&words));
    let too_many = two_tiles.preview(&across(4, 4, "CAT"), Some(&words));

    assert_eq!(
        lacking,
        Err(Refusal {
            reason: RefusalReason::NotInRack,
            word: None,
            cell: None,
            detail: "the rack lacks A for this move".to_owned(),
        })
    );
    assert_eq!(
        used_twice,
        Err(as_the_server_says(MoveError::NotInRack {
            tile: Tile::Letter('E')
        }))
    );
    assert_eq!(
        no_blank,
        Err(as_the_server_says(MoveError::NotInRack {
            tile: Tile::Blank
        }))
    );
    assert_eq!(
        too_many,
        Err(Refusal {
            reason: RefusalReason::TooManyTiles,
            word: None,
            cell: None,
            detail: "the move names more tiles than the rack holds".to_owned(),
        })
    );
}

// spec: game-client/a-move-is-previewed-before-it-is-sent
#[test]
fn a_blank_is_played_from_a_blank_of_the_rack() {
    let table = table(&active_view("C?TSEXR"));

    let preview = table
        .preview(
            &[letter(4, 4, 'C'), blank(4, 5, 'A'), letter(4, 6, 'T')],
            Some(&small_words()),
        )
        .unwrap();

    assert_eq!(preview.words, [word("CAT", 4, 4, true, 12)]);
    assert_eq!(preview.score, 12);
}

// spec: game-client/a-move-is-previewed-before-it-is-sent
#[test]
fn what_the_snapshot_shows_cannot_be_played_is_refused() {
    let cat = across(4, 4, "CAT");
    let mut waiting = active_view("");
    waiting.state = v1::GameState::Waiting.into();
    waiting.seats[1] = v1::Seat::default();
    let mut others_turn = active_view("CATSEXR");
    others_turn.to_move = 1;
    let over = ended_view("CATSEXR", 6);

    let not_started = table(&waiting).preview(&cat, None);
    let not_my_turn = table(&others_turn).preview(&cat, None);
    let not_my_turn_first = table(&others_turn).preview(&across(4, 4, "QQ"), None);
    let game_over = table(&over).preview(&cat, None);

    assert_eq!(
        not_started,
        Err(Refusal {
            reason: RefusalReason::NotStarted,
            word: None,
            cell: None,
            detail: "the game has not started: a seat is still free".to_owned(),
        })
    );
    assert_eq!(
        not_my_turn,
        Err(Refusal {
            reason: RefusalReason::NotYourTurn,
            word: None,
            cell: None,
            detail: "it is player 1's turn".to_owned(),
        })
    );
    assert_eq!(not_my_turn_first, not_my_turn);
    assert_eq!(
        game_over,
        Err(Refusal {
            reason: RefusalReason::GameOver,
            word: None,
            cell: None,
            detail: "the game is over".to_owned(),
        })
    );
}

// spec: game-client/a-move-is-previewed-before-it-is-sent
#[test]
fn a_placement_that_breaks_a_board_rule_gets_the_servers_refusal() {
    let empty = table(&active_view("CATSEXR"));
    let with_cat = table(&view_after("CATSEXR", 2, &across(4, 4, "CAT")));
    let centre = Cell::new(4, 4);

    let cases = [
        (&empty, vec![], PlacementError::NoTiles),
        (
            &empty,
            across(0, 0, "CAT"),
            PlacementError::MissesCentre { centre },
        ),
        (
            &empty,
            vec![letter(4, 4, 'A')],
            PlacementError::FirstMoveTooShort,
        ),
        (
            &empty,
            across(4, 7, "CAT"),
            PlacementError::OffBoard {
                cell: Cell::new(4, 9),
            },
        ),
        (
            &empty,
            vec![letter(4, 4, 'C'), letter(4, 6, 'T')],
            PlacementError::Gap {
                cell: Cell::new(4, 5),
            },
        ),
        (
            &empty,
            vec![letter(4, 4, 'C'), letter(5, 5, 'T')],
            PlacementError::NotOneLine,
        ),
        (
            &with_cat,
            vec![letter(4, 5, 'S')],
            PlacementError::Occupied {
                cell: Cell::new(4, 5),
            },
        ),
        (&with_cat, across(0, 0, "AT"), PlacementError::NotConnected),
    ];

    for (table, placements, error) in cases {
        let refusal = table
            .preview(&placements, Some(&small_words()))
            .unwrap_err();

        assert_eq!(
            refusal,
            as_the_server_says(MoveError::Placement(error.clone())),
            "{error:?}"
        );
        assert_eq!(refusal.detail, error.to_string());
    }
    let occupied = with_cat.preview(&[letter(4, 5, 'S')], None).unwrap_err();
    assert_eq!(occupied.reason, RefusalReason::Occupied);
    assert_eq!(occupied.cell, Some(Cell::new(4, 5)));
    assert_eq!(occupied.detail, "cell F5 already holds a tile");
}

// spec: game-client/a-move-is-previewed-before-it-is-sent
#[test]
fn a_refusal_of_the_server_is_read_into_the_same_shape() {
    let sent = v1::MoveRefusal {
        reason: v1::MoveRefusalReason::Gap.into(),
        word: String::new(),
        row: Some(4),
        col: Some(5),
        detail: "cell F5 is empty inside the line".to_owned(),
    };
    let from_a_newer_server = v1::MoveRefusal {
        reason: 99,
        word: "ZZZ".to_owned(),
        row: Some(1),
        col: None,
        detail: "a reason this client does not know".to_owned(),
    };

    assert_eq!(
        Refusal::from(&sent),
        Refusal {
            reason: RefusalReason::Gap,
            word: None,
            cell: Some(Cell::new(4, 5)),
            detail: "cell F5 is empty inside the line".to_owned(),
        }
    );
    assert_eq!(
        Refusal::from(&from_a_newer_server),
        Refusal {
            reason: RefusalReason::Unspecified,
            word: Some("ZZZ".to_owned()),
            cell: None,
            detail: "a reason this client does not know".to_owned(),
        }
    );
}
