mod support;

use support::{
    AnyWord, CLASSIC_LETTERS, across, at, cell, cells, classic, classic_spec, example_board,
    example_turns, grid, letters, play_from_rack, seed, small_ruleset, word_list,
};
use vyrds_rules::{
    Board, Game, Move, Outcome, PlacementError, Ruleset, RulesetSpec, ScoredWord, evaluate,
};

fn word_scores(words: &[ScoredWord]) -> Vec<(&str, u32)> {
    words
        .iter()
        .map(|word| (word.word.as_str(), word.score))
        .collect()
}

// spec: scoring/tile-points
#[test]
fn a_word_through_a_tile_on_the_board_counts_that_tile() {
    let ruleset = classic();
    let board = example_board(&ruleset, 1);

    let play = evaluate(&board, &ruleset, &example_turns()[1], &AnyWord).unwrap();

    assert_eq!(word_scores(&play.words), [("FARM", 9)]);
    assert_eq!(play.score, 9);
}

// spec: scoring/tile-points
#[test]
fn a_tile_shared_by_two_words_counts_in_both() {
    let ruleset = classic();
    let board = example_board(&ruleset, 2);

    let play = evaluate(&board, &ruleset, &example_turns()[2], &AnyWord).unwrap();

    assert_eq!(word_scores(&play.words), [("PASTE", 15), ("FARMS", 10)]);
    assert_eq!(play.score, 25);
}

// spec: scoring/tile-points
#[test]
fn points_come_from_the_ruleset() {
    let mut spec = classic_spec();
    for letter in &mut spec.letters {
        if letter.letter == 'F' {
            letter.points = 10;
        }
    }
    let ruleset = Ruleset::new(spec).unwrap();
    let board = example_board(&ruleset, 1);

    let play = evaluate(&board, &ruleset, &example_turns()[1], &AnyWord).unwrap();

    assert_eq!(play.score, 15);
}

// spec: scoring/bonus-cells-count-once
#[test]
fn the_centre_doubles_the_first_word() {
    let ruleset = classic();
    let board = Board::empty(&ruleset);

    let play = evaluate(&board, &ruleset, &example_turns()[0], &AnyWord).unwrap();

    assert_eq!(word_scores(&play.words), [("HORN", 14)]);
    assert_eq!(play.score, 14);
}

// spec: scoring/bonus-cells-count-once
#[test]
fn a_bonus_cell_does_not_count_again() {
    let ruleset = classic();
    let board = example_board(&ruleset, 1);

    let play = evaluate(&board, &ruleset, &example_turns()[1], &AnyWord).unwrap();

    assert_eq!(play.score, 9);
}

// spec: scoring/bonus-cells-count-once
#[test]
fn letter_multipliers_apply_to_the_tiles_on_them() {
    let ruleset = classic();
    let board = example_board(&ruleset, 2);

    let play = evaluate(&board, &ruleset, &example_turns()[2], &AnyWord).unwrap();

    assert_eq!(play.words[0].word, "PASTE");
    assert_eq!(play.words[0].score, 15);
}

// spec: scoring/bonus-cells-count-once
#[test]
fn a_letter_multiplier_counts_in_both_words_of_its_tile() {
    let ruleset = classic();
    let board = example_board(&ruleset, 3);

    let play = evaluate(&board, &ruleset, &example_turns()[3], &AnyWord).unwrap();

    assert_eq!(
        word_scores(&play.words),
        [("MOB", 8), ("NOT", 4), ("BE", 4)]
    );
    assert_eq!(play.score, 16);
}

// spec: scoring/bonus-cells-count-once
#[test]
fn a_word_multiplier_applies_only_to_words_through_its_tile() {
    let ruleset = classic();
    let board = example_board(&ruleset, 4);

    let play = evaluate(&board, &ruleset, &example_turns()[4], &AnyWord).unwrap();

    assert_eq!(
        word_scores(&play.words),
        [("BIT", 10), ("PI", 4), ("AT", 2)]
    );
    assert_eq!(play.score, 16);
}

// spec: scoring/bonus-cells-count-once
#[test]
fn two_word_multipliers_in_one_word_multiply_together() {
    let ruleset = Ruleset::new(RulesetSpec {
        board: grid(&[".....", ".....", ".w.w.", ".....", "....."]),
        letters: letters(&CLASSIC_LETTERS),
        blanks: 2,
        rack_size: 7,
        all_tiles_bonus: 50,
    })
    .unwrap();
    let board = Board::empty(&ruleset);

    let play = evaluate(&board, &ruleset, &across("B3", "NOT"), &AnyWord).unwrap();

    assert_eq!(play.score, 12);
}

// spec: scoring/all-tiles-bonus
#[test]
fn seven_tiles_in_one_move_earn_the_bonus() {
    let ruleset = classic();
    let board = Board::empty(&ruleset);

    let play = evaluate(&board, &ruleset, &across("E8", "PAINTER"), &AnyWord).unwrap();

    assert_eq!(word_scores(&play.words), [("PAINTER", 18)]);
    assert_eq!(play.score, 68);
}

// spec: scoring/all-tiles-bonus
#[test]
fn six_tiles_earn_no_bonus() {
    let ruleset = classic();
    let board = Board::empty(&ruleset);

    let play = evaluate(&board, &ruleset, &across("E8", "PAINTS"), &AnyWord).unwrap();

    assert_eq!(play.score, 16);
}

// spec: scoring/all-tiles-bonus
#[test]
fn emptying_a_short_rack_earns_no_bonus() {
    let ruleset = small_ruleset(9, &[('A', 7, 1), ('B', 7, 1)], 0, 7, 50);
    let mut game = Game::new(ruleset, 2, seed(0)).unwrap();
    play_from_rack(&mut game, &cells("D5", true, 2));
    play_from_rack(&mut game, &cells("F4", false, 3));
    game.apply(0, &Move::Pass, &AnyWord).unwrap();
    assert!(game.bag().is_empty());
    assert_eq!(game.rack(1).unwrap().len(), 4);
    let last_four = [cell("F1"), cell("F2"), cell("F3"), cell("F7")];
    let mv = support::from_rack(&game, 1, &last_four);

    let outcome = game.apply(1, &mv, &AnyWord).unwrap();

    let Outcome::Placed { play, drawn } = outcome else {
        panic!("a placement was played");
    };
    assert_eq!(play.score, 7);
    assert_eq!(drawn, 0);
    assert!(game.rack(1).unwrap().is_empty());
    assert_eq!(game.scores()[1], 6 + 7);
}

// spec: scoring/all-tiles-bonus
#[test]
fn the_bonus_and_the_rack_size_come_from_the_ruleset() {
    let ruleset = small_ruleset(7, &[('A', 20, 1)], 0, 5, 30);
    let board = Board::empty(&ruleset);

    let five = evaluate(&board, &ruleset, &across("B4", "AAAAA"), &AnyWord).unwrap();
    let four = evaluate(&board, &ruleset, &across("B4", "AAAA"), &AnyWord).unwrap();

    assert_eq!(five.score, 5 + 30);
    assert_eq!(four.score, 4);
}

// spec: scoring/blanks-score-zero
#[test]
fn a_blank_adds_nothing_to_its_word() {
    let ruleset = classic();
    let board = Board::empty(&ruleset);

    let play = evaluate(&board, &ruleset, &across("F8", "HoRN"), &AnyWord).unwrap();

    assert_eq!(word_scores(&play.words), [("HORN", 12)]);
    assert_eq!(play.score, 12);
}

// spec: scoring/blanks-score-zero
#[test]
fn a_blank_on_a_letter_multiplier_still_scores_zero() {
    let ruleset = classic();
    let board = example_board(&ruleset, 2);

    let play = evaluate(&board, &ruleset, &across("F10", "pASTE"), &AnyWord).unwrap();

    assert_eq!(word_scores(&play.words), [("PASTE", 6), ("FARMS", 10)]);
    assert_eq!(play.score, 16);
}

// spec: scoring/blanks-score-zero
#[test]
fn a_blank_on_a_word_multiplier_still_multiplies_the_word() {
    let ruleset = classic();
    let board = Board::empty(&ruleset);

    let play = evaluate(&board, &ruleset, &across("F8", "HOrN"), &AnyWord).unwrap();

    assert_eq!(play.score, 12);
}

// spec: scoring/blanks-score-zero
#[test]
fn a_blank_on_the_board_scores_zero_in_later_words() {
    let ruleset = classic();
    let board = support::board_with(&ruleset, &[across("F8", "HoRN")]);

    let play = evaluate(&board, &ruleset, &at(&[("G7", 'N'), ("G9", 'T')]), &AnyWord).unwrap();

    assert_eq!(word_scores(&play.words), [("NOT", 4)]);
}

// spec: scoring/a-placement-can-be-scored-without-being-played
#[test]
fn a_client_previews_a_move_from_the_board_alone() {
    let ruleset = classic();
    let board = example_board(&ruleset, 2);
    let before = board.clone();

    let play = evaluate(
        &board,
        &ruleset,
        &across("F10", "PASTE"),
        &word_list(&["PASTE", "FARMS"]),
    )
    .unwrap();

    assert_eq!(play.words[0].word, "PASTE");
    assert_eq!(play.words[0].start, cell("F10"));
    assert!(play.words[0].across);
    assert_eq!(play.words[1].word, "FARMS");
    assert_eq!(play.words[1].start, cell("H6"));
    assert!(!play.words[1].across);
    assert_eq!(play.score, 25);
    assert_eq!(board, before);
}

// spec: scoring/a-placement-can-be-scored-without-being-played
#[test]
fn a_preview_of_an_illegal_placement_gives_the_reason() {
    let ruleset = classic();
    let board = example_board(&ruleset, 2);

    let error = evaluate(&board, &ruleset, &across("A1", "NOT"), &word_list(&["NOT"])).unwrap_err();

    assert_eq!(error, PlacementError::NotConnected);
    assert_eq!(error.to_string(), "no tile is next to a tile on the board");
}
