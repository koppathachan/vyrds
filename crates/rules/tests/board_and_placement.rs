mod support;

use std::collections::HashSet;

use support::{
    AnyWord, Recording, across, at, cell, cells, classic, classic_spec, example_board, from_rack,
    game_where, holds, plain_grid, seed, small_ruleset, word_list,
};
use vyrds_rules::{
    Board, Cell, CellBonus, Game, LetterSpec, Move, MoveError, PlacedTile, Placement,
    PlacementError, Ruleset, RulesetError, Tile, evaluate,
};

// spec: board-and-placement/the-board-and-tile-set-are-given-as-data
#[test]
fn the_classic_values_are_accepted() {
    let ruleset = Ruleset::new(classic_spec()).unwrap();

    assert_eq!(ruleset.rows(), 15);
    assert_eq!(ruleset.cols(), 15);
    assert_eq!(ruleset.tile_count(), 100);
    assert_eq!(ruleset.total_points(), 187);
    assert_eq!(ruleset.blanks(), 2);
    assert_eq!(ruleset.rack_size(), 7);
    assert_eq!(ruleset.all_tiles_bonus(), 50);
    assert_eq!(ruleset.centre(), cell("H8"));
    assert_eq!(
        ruleset.bonus(cell("H8")),
        Some(CellBonus { letter: 1, word: 2 })
    );
}

// spec: board-and-placement/the-board-and-tile-set-are-given-as-data
#[test]
fn the_classic_board_has_its_bonus_cells() {
    let ruleset = classic();
    let count = |wanted: CellBonus| {
        (0..15)
            .flat_map(|row| (0..15).map(move |col| Cell::new(row, col)))
            .filter(|cell| ruleset.bonus(*cell) == Some(wanted))
            .count()
    };

    assert_eq!(count(CellBonus { letter: 1, word: 3 }), 8);
    assert_eq!(count(CellBonus { letter: 1, word: 2 }), 17);
    assert_eq!(count(CellBonus { letter: 3, word: 1 }), 12);
    assert_eq!(count(CellBonus { letter: 2, word: 1 }), 24);
    assert_eq!(ruleset.bonus(cell("P1")), None);
    assert_eq!(ruleset.bonus(cell("A16")), None);
}

// spec: board-and-placement/the-board-and-tile-set-are-given-as-data
#[test]
fn the_classic_tiles_come_in_ruleset_order() {
    let tiles = classic().tiles_in_order();

    assert_eq!(tiles.len(), 100);
    assert_eq!(tiles[..9], [Tile::Letter('A'); 9]);
    assert_eq!(tiles[9..11], [Tile::Letter('B'); 2]);
    assert_eq!(tiles[97], Tile::Letter('Z'));
    assert_eq!(tiles[98..], [Tile::Blank; 2]);
}

// spec: board-and-placement/the-board-and-tile-set-are-given-as-data
#[test]
fn a_different_ruleset_plays_with_no_code_change() {
    let ruleset = small_ruleset(5, &[('A', 6, 1), ('B', 6, 2), ('C', 6, 3)], 0, 4, 10);
    let mut game = Game::new(ruleset, 2, seed(1)).unwrap();

    assert_eq!(game.rack(0).unwrap().len(), 4);
    assert_eq!(game.rack(1).unwrap().len(), 4);
    assert_eq!(game.ruleset().centre(), cell("C3"));

    let off_centre = from_rack(&game, 0, &cells("A1", true, 2));
    assert_eq!(
        game.apply(0, &off_centre, &AnyWord),
        Err(MoveError::Placement(PlacementError::MissesCentre {
            centre: cell("C3")
        }))
    );
    let on_centre = from_rack(&game, 0, &cells("B3", true, 2));
    assert!(game.apply(0, &on_centre, &AnyWord).is_ok());
    assert!(game.board().get(cell("C3")).is_some());
}

// spec: board-and-placement/the-board-and-tile-set-are-given-as-data
#[test]
fn a_board_with_rows_of_unequal_length_is_refused() {
    let mut spec = classic_spec();
    spec.board[1].pop();

    let error = Ruleset::new(spec).unwrap_err();

    assert_eq!(
        error,
        RulesetError::UnevenRow {
            row: 1,
            len: 14,
            expected: 15
        }
    );
    assert!(error.to_string().contains("row 2"));
}

// spec: board-and-placement/the-board-and-tile-set-are-given-as-data
#[test]
fn a_board_with_no_centre_is_refused() {
    for (rows, cols) in [(14, 14), (14, 15), (15, 14)] {
        let mut spec = classic_spec();
        spec.board = plain_grid(rows, cols);

        assert_eq!(
            Ruleset::new(spec),
            Err(RulesetError::NoCentre { rows, cols })
        );
    }
}

// spec: board-and-placement/the-board-and-tile-set-are-given-as-data
#[test]
fn a_board_with_no_cells_is_refused() {
    for board in [Vec::new(), vec![Vec::new()]] {
        let mut spec = classic_spec();
        spec.board = board;

        assert_eq!(Ruleset::new(spec), Err(RulesetError::EmptyBoard));
    }
}

// spec: board-and-placement/the-board-and-tile-set-are-given-as-data
#[test]
fn a_multiplier_below_one_is_refused() {
    let mut zero_letter = classic_spec();
    zero_letter.board[3][4].letter = 0;
    let mut zero_word = classic_spec();
    zero_word.board[0][0].word = 0;

    assert_eq!(
        Ruleset::new(zero_letter),
        Err(RulesetError::MultiplierBelowOne { cell: cell("E4") })
    );
    assert_eq!(
        Ruleset::new(zero_word),
        Err(RulesetError::MultiplierBelowOne { cell: cell("A1") })
    );
}

// spec: board-and-placement/the-board-and-tile-set-are-given-as-data
#[test]
fn a_letter_listed_twice_is_refused() {
    let mut spec = classic_spec();
    spec.letters.push(LetterSpec {
        letter: 'E',
        count: 1,
        points: 1,
    });

    let error = Ruleset::new(spec).unwrap_err();

    assert_eq!(error, RulesetError::DuplicateLetter { letter: 'E' });
    assert!(error.to_string().contains('E'));
}

// spec: board-and-placement/the-board-and-tile-set-are-given-as-data
#[test]
fn a_letter_with_a_count_of_zero_is_refused() {
    let mut spec = classic_spec();
    spec.letters[0].count = 0;

    assert_eq!(
        Ruleset::new(spec),
        Err(RulesetError::ZeroCount { letter: 'A' })
    );
}

// spec: board-and-placement/the-board-and-tile-set-are-given-as-data
#[test]
fn a_rack_size_of_zero_is_refused() {
    let mut spec = classic_spec();
    spec.rack_size = 0;

    assert_eq!(Ruleset::new(spec), Err(RulesetError::ZeroRackSize));
}

// spec: board-and-placement/the-board-and-tile-set-are-given-as-data
#[test]
fn cells_are_named_by_column_letter_and_row_number() {
    assert_eq!(Cell::from_name("H8"), Some(Cell { row: 7, col: 7 }));
    assert_eq!(Cell::from_name("A1"), Some(Cell { row: 0, col: 0 }));
    assert_eq!(Cell::from_name("O15"), Some(Cell { row: 14, col: 14 }));
    assert_eq!(Cell::from_name("AA1"), Some(Cell { row: 0, col: 26 }));
    assert_eq!(Cell { row: 7, col: 7 }.to_string(), "H8");
    assert_eq!(Cell { row: 14, col: 14 }.to_string(), "O15");
    assert_eq!(Cell { row: 0, col: 27 }.to_string(), "AB1");
    for name in ["", "H", "8", "H0", "8H", "H8x", "H-1", "É8"] {
        assert_eq!(Cell::from_name(name), None, "{name:?}");
    }
}

// spec: board-and-placement/the-first-move-covers-the-centre
#[test]
fn a_first_word_across_the_centre_is_accepted() {
    let mut game = game_where(&classic(), 2, |game| holds(game, 0, "HORN"));

    let outcome = game.apply(0, &Move::Place(across("F8", "HORN")), &word_list(&["HORN"]));

    assert!(outcome.is_ok());
    for (name, letter) in [("F8", 'H'), ("G8", 'O'), ("H8", 'R'), ("I8", 'N')] {
        assert_eq!(
            game.board().get(cell(name)),
            Some(PlacedTile::Letter(letter))
        );
    }
    assert_eq!(game.board().tiles().count(), 4);
}

// spec: board-and-placement/the-first-move-covers-the-centre
#[test]
fn a_first_word_away_from_the_centre_is_refused() {
    let mut game = game_where(&classic(), 2, |game| holds(game, 0, "HORN"));
    let before = game.clone();

    let outcome = game.apply(0, &Move::Place(across("A1", "HORN")), &word_list(&["HORN"]));

    assert_eq!(
        outcome,
        Err(MoveError::Placement(PlacementError::MissesCentre {
            centre: cell("H8")
        }))
    );
    assert!(game.board().is_empty());
    assert_eq!(game, before);
}

// spec: board-and-placement/the-first-move-covers-the-centre
#[test]
fn a_single_tile_on_the_centre_is_refused() {
    let mut game = game_where(&classic(), 2, |game| holds(game, 0, "A"));

    let outcome = game.apply(0, &Move::Place(at(&[("H8", 'A')])), &AnyWord);

    assert_eq!(
        outcome,
        Err(MoveError::Placement(PlacementError::FirstMoveTooShort))
    );
    assert!(game.board().is_empty());
}

// spec: board-and-placement/the-first-move-covers-the-centre
#[test]
fn the_first_move_rule_still_holds_after_a_pass() {
    let mut game = game_where(&classic(), 2, |game| holds(game, 1, "NOT"));
    game.apply(0, &Move::Pass, &AnyWord).unwrap();

    let outcome = game.apply(1, &Move::Place(across("A1", "NOT")), &word_list(&["NOT"]));

    assert_eq!(
        outcome,
        Err(MoveError::Placement(PlacementError::MissesCentre {
            centre: cell("H8")
        }))
    );
    assert!(game.board().is_empty());
}

// spec: board-and-placement/a-move-is-one-line-and-connects-to-existing-tiles
#[test]
fn a_word_built_through_a_tile_on_the_board_is_accepted() {
    let ruleset = classic();
    let board = example_board(&ruleset, 1);

    let play = evaluate(
        &board,
        &ruleset,
        &at(&[("H6", 'F'), ("H7", 'A'), ("H9", 'M')]),
        &word_list(&["FARM"]),
    )
    .unwrap();

    assert_eq!(play.words.len(), 1);
    assert_eq!(play.words[0].word, "FARM");
    assert_eq!(play.words[0].start, cell("H6"));
    assert!(!play.words[0].across);
}

// spec: board-and-placement/a-move-is-one-line-and-connects-to-existing-tiles
#[test]
fn a_line_with_a_gap_is_refused() {
    let ruleset = classic();
    let board = example_board(&ruleset, 1);

    let outcome = evaluate(&board, &ruleset, &at(&[("H6", 'F'), ("H9", 'M')]), &AnyWord);

    assert_eq!(outcome, Err(PlacementError::Gap { cell: cell("H7") }));
}

// spec: board-and-placement/a-move-is-one-line-and-connects-to-existing-tiles
#[test]
fn tiles_in_two_lines_are_refused() {
    let ruleset = classic();
    let board = example_board(&ruleset, 1);

    let outcome = evaluate(&board, &ruleset, &at(&[("H7", 'A'), ("I9", 'T')]), &AnyWord);

    assert_eq!(outcome, Err(PlacementError::NotOneLine));
}

// spec: board-and-placement/a-move-is-one-line-and-connects-to-existing-tiles
#[test]
fn a_word_that_touches_nothing_is_refused() {
    let ruleset = classic();
    let board = example_board(&ruleset, 1);

    let outcome = evaluate(&board, &ruleset, &across("A1", "NOT"), &AnyWord);

    assert_eq!(outcome, Err(PlacementError::NotConnected));
}

// spec: board-and-placement/a-move-is-one-line-and-connects-to-existing-tiles
#[test]
fn touching_only_at_a_corner_is_refused() {
    let ruleset = classic();
    let board = example_board(&ruleset, 1);

    let outcome = evaluate(&board, &ruleset, &at(&[("E6", 'A'), ("E7", 'T')]), &AnyWord);

    assert_eq!(outcome, Err(PlacementError::NotConnected));
}

// spec: board-and-placement/a-move-is-one-line-and-connects-to-existing-tiles
#[test]
fn an_occupied_cell_is_refused() {
    let ruleset = classic();
    let board = example_board(&ruleset, 1);

    let outcome = evaluate(&board, &ruleset, &at(&[("G8", 'A')]), &AnyWord);

    assert_eq!(outcome, Err(PlacementError::Occupied { cell: cell("G8") }));
}

// spec: board-and-placement/a-move-is-one-line-and-connects-to-existing-tiles
#[test]
fn a_cell_outside_the_board_is_refused() {
    let ruleset = classic();
    let board = example_board(&ruleset, 1);

    for name in ["P8", "H16"] {
        let outcome = evaluate(&board, &ruleset, &at(&[(name, 'A')]), &AnyWord);

        assert_eq!(outcome, Err(PlacementError::OffBoard { cell: cell(name) }));
    }
}

// spec: board-and-placement/a-move-is-one-line-and-connects-to-existing-tiles
#[test]
fn a_placement_of_no_tiles_or_of_one_cell_twice_is_refused() {
    let ruleset = classic();
    let board = example_board(&ruleset, 1);

    assert_eq!(
        evaluate(&board, &ruleset, &[], &AnyWord),
        Err(PlacementError::NoTiles)
    );
    assert_eq!(
        evaluate(&board, &ruleset, &at(&[("H7", 'A'), ("H7", 'T')]), &AnyWord),
        Err(PlacementError::DuplicateCell { cell: cell("H7") })
    );
}

// spec: board-and-placement/every-word-formed-is-checked
#[test]
fn the_main_word_and_a_cross_word_are_both_checked() {
    let ruleset = classic();
    let board = example_board(&ruleset, 2);
    let lexicon = Recording::new(&["PASTE", "FARMS"]);

    let outcome = evaluate(&board, &ruleset, &across("F10", "PASTE"), &lexicon);

    assert!(outcome.is_ok());
    assert_eq!(lexicon.asked(), ["PASTE", "FARMS"]);

    for missing_one in [["PASTE", "HORN"], ["FARMS", "HORN"]] {
        let outcome = evaluate(
            &board,
            &ruleset,
            &across("F10", "PASTE"),
            &word_list(&missing_one),
        );

        assert!(matches!(outcome, Err(PlacementError::NotAWord { .. })));
    }
}

// spec: board-and-placement/every-word-formed-is-checked
#[test]
fn one_missing_cross_word_refuses_the_whole_move() {
    let ruleset = classic();
    let board = example_board(&ruleset, 4);

    let error = evaluate(
        &board,
        &ruleset,
        &across("E11", "BIT"),
        &word_list(&["BIT", "AT"]),
    )
    .unwrap_err();

    assert_eq!(
        error,
        PlacementError::NotAWord {
            word: "PI".to_owned()
        }
    );
    assert!(error.to_string().contains("PI"));
    assert_eq!(board, example_board(&ruleset, 4));
}

// spec: board-and-placement/every-word-formed-is-checked
#[test]
fn one_tile_forms_words_in_both_directions() {
    let ruleset = classic();
    let board = example_board(&ruleset, 3);
    let lexicon = Recording::new(&["ME", "NET"]);

    let play = evaluate(&board, &ruleset, &at(&[("I9", 'E')]), &lexicon).unwrap();

    assert_eq!(lexicon.asked(), ["ME", "NET"]);
    assert_eq!(play.words.len(), 2);
    assert!(play.words[0].across);
    assert!(!play.words[1].across);
}

// spec: board-and-placement/every-word-formed-is-checked
#[test]
fn the_lexicon_is_the_callers() {
    let ruleset = classic();
    let board = Board::empty(&ruleset);
    let lexicon = word_list(&["AT", "BE", "NOT"]);

    assert!(evaluate(&board, &ruleset, &across("G8", "NOT"), &lexicon).is_ok());
    assert_eq!(
        evaluate(&board, &ruleset, &across("F8", "HORN"), &lexicon),
        Err(PlacementError::NotAWord {
            word: "HORN".to_owned()
        })
    );
}

// spec: board-and-placement/every-word-formed-is-checked
#[test]
fn a_hash_set_of_words_is_a_lexicon() {
    let ruleset = classic();
    let board = Board::empty(&ruleset);
    let lexicon: HashSet<String> = HashSet::from(["NOT".to_owned()]);

    assert!(evaluate(&board, &ruleset, &across("G8", "NOT"), &lexicon).is_ok());
    assert!(evaluate(&board, &ruleset, &across("F8", "HORN"), &lexicon).is_err());
}

// spec: board-and-placement/a-blank-stands-for-one-letter
#[test]
fn a_blank_is_checked_as_the_letter_it_stands_for() {
    let mut game = game_where(&classic(), 2, |game| holds(game, 0, "H?RN"));
    let lexicon = Recording::new(&["HORN"]);

    let outcome = game.apply(0, &Move::Place(across("F8", "HoRN")), &lexicon);

    assert!(outcome.is_ok());
    assert_eq!(lexicon.asked(), ["HORN"]);
    assert_eq!(game.board().get(cell("G8")), Some(PlacedTile::Blank('O')));
}

// spec: board-and-placement/a-blank-stands-for-one-letter
#[test]
fn a_blank_keeps_its_letter_in_later_words() {
    let mut game = game_where(&classic(), 2, |game| {
        holds(game, 0, "H?RN") && holds(game, 1, "NT")
    });
    game.apply(0, &Move::Place(across("F8", "HoRN")), &AnyWord)
        .unwrap();
    let lexicon = Recording::new(&["NOT"]);

    let outcome = game.apply(1, &Move::Place(at(&[("G7", 'N'), ("G9", 'T')])), &lexicon);

    assert!(outcome.is_ok());
    assert_eq!(lexicon.asked(), ["NOT"]);
    assert_eq!(game.board().get(cell("G8")), Some(PlacedTile::Blank('O')));
}

// spec: board-and-placement/a-blank-stands-for-one-letter
#[test]
fn a_blank_cannot_name_a_letter_the_ruleset_lacks() {
    let mut game = game_where(&classic(), 2, |game| holds(game, 0, "?"));
    let before = game.clone();
    let other = game
        .rack(0)
        .unwrap()
        .iter()
        .find_map(|tile| match tile {
            Tile::Letter(letter) => Some(*letter),
            Tile::Blank => None,
        })
        .unwrap();
    let placements = vec![
        Placement {
            cell: cell("G8"),
            tile: PlacedTile::Blank('É'),
        },
        Placement {
            cell: cell("H8"),
            tile: PlacedTile::Letter(other),
        },
    ];

    let outcome = game.apply(0, &Move::Place(placements), &AnyWord);

    assert_eq!(
        outcome,
        Err(MoveError::Placement(PlacementError::UnknownLetter {
            letter: 'É'
        }))
    );
    assert_eq!(game, before);
}
