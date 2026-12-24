mod support;

use support::{
    AnyWord, across, at, cells, classic, down, from_rack, game_where, game_with_racks, pass, play,
    play_from_rack, resign, seed, small_ruleset,
};
use vyrds_rules::{Game, Move, MoveError, Outcome};

/// Player 1 goes out with 210 points while player 0 has 200 and holds Q and E.
fn game_where_player_1_goes_out() -> Game {
    let tiles = [
        ('A', 2, 100),
        ('Q', 1, 10),
        ('E', 1, 1),
        ('B', 2, 25),
        ('C', 2, 5),
    ];
    let ruleset = small_ruleset(7, &tiles, 0, 4, 50);
    let mut game = game_with_racks(&ruleset, &["AAQE", "BBCC"]);
    play(&mut game, Move::Place(across("C4", "AA")));
    play(
        &mut game,
        Move::Place(at(&[("D1", 'B'), ("D2", 'B'), ("D3", 'C'), ("D5", 'C')])),
    );
    game
}

// spec: game-end/empty-bag-and-an-empty-rack
#[test]
fn a_player_goes_out() {
    let ruleset = small_ruleset(7, &[('A', 3, 1), ('B', 3, 1)], 0, 3, 0);
    let mut game = Game::new(ruleset, 2, seed(0)).unwrap();
    play_from_rack(&mut game, &cells("C4", true, 2));
    assert!(game.bag().is_empty());
    assert!(game.result().is_none());
    let last_three = from_rack(&game, 1, &cells("E3", false, 3));

    game.apply(1, &last_three, &AnyWord).unwrap();

    assert!(game.rack(1).unwrap().is_empty());
    assert_eq!(game.result().unwrap().went_out, Some(1));
    assert_eq!(
        game.apply(0, &Move::Pass, &AnyWord),
        Err(MoveError::GameOver)
    );
}

// spec: game-end/empty-bag-and-an-empty-rack
#[test]
fn tiles_left_in_the_rack_keep_the_game_going() {
    let ruleset = small_ruleset(7, &[('A', 5, 1), ('B', 5, 1)], 0, 5, 0);
    let mut game = Game::new(ruleset, 2, seed(0)).unwrap();
    assert!(game.bag().is_empty());

    play_from_rack(&mut game, &cells("C4", true, 2));

    assert_eq!(game.rack(0).unwrap().len(), 3);
    assert!(game.result().is_none());
    assert_eq!(game.to_move(), 1);
}

// spec: game-end/empty-bag-and-an-empty-rack
#[test]
fn a_whole_rack_played_with_tiles_in_the_bag_keeps_the_game_going() {
    let mut game = Game::new(classic(), 2, seed(0)).unwrap();

    play_from_rack(&mut game, &cells("B8", true, 7));

    assert_eq!(game.rack(0).unwrap().len(), 7);
    assert!(game.result().is_none());
}

// spec: game-end/all-players-pass
#[test]
fn two_players_pass_twice_each() {
    let mut game = Game::new(classic(), 2, seed(1)).unwrap();

    pass(&mut game, 3);
    assert!(game.result().is_none());
    pass(&mut game, 1);

    let result = game.result().unwrap();
    assert_eq!(result.went_out, None);
}

// spec: game-end/all-players-pass
#[test]
fn a_placement_resets_the_count() {
    let mut game = Game::new(classic(), 2, seed(1)).unwrap();
    pass(&mut game, 3);

    play_from_rack(&mut game, &cells("G8", true, 2));

    assert!(game.result().is_none());
    pass(&mut game, 3);
    assert!(game.result().is_none());
    pass(&mut game, 1);
    assert!(game.result().is_some());
}

// spec: game-end/all-players-pass
#[test]
fn an_exchange_resets_the_count() {
    let mut game = Game::new(classic(), 2, seed(1)).unwrap();
    pass(&mut game, 3);
    let two = game.rack(1).unwrap()[..2].to_vec();

    play(&mut game, Move::Exchange(two));

    assert!(game.result().is_none());
    pass(&mut game, 3);
    assert!(game.result().is_none());
    pass(&mut game, 1);
    assert!(game.result().is_some());
}

// spec: game-end/all-players-pass
#[test]
fn three_players_need_six_passes() {
    let mut game = Game::new(classic(), 3, seed(1)).unwrap();

    pass(&mut game, 5);
    assert!(game.result().is_none());
    pass(&mut game, 1);

    assert_eq!(game.result().unwrap().went_out, None);
}

// spec: game-end/unplayed-tiles-are-subtracted
#[test]
fn going_out_takes_the_other_players_tiles() {
    let game = game_where_player_1_goes_out();

    assert_eq!(game.scores(), [200, 210]);
    let result = game.result().unwrap();
    assert_eq!(result.went_out, Some(1));
    assert_eq!(result.final_scores, [189, 221]);
}

// spec: game-end/unplayed-tiles-are-subtracted
#[test]
fn going_out_against_two_players() {
    let tiles = [
        ('B', 2, 3),
        ('K', 1, 5),
        ('A', 1, 1),
        ('C', 1, 3),
        ('D', 3, 49),
    ];
    let ruleset = small_ruleset(7, &tiles, 1, 3, 0);
    let mut game = game_with_racks(&ruleset, &["BBK", "A?C", "DDD"]);
    play(&mut game, Move::Place(across("C4", "BB")));
    play(&mut game, Move::Place(at(&[("E4", 'C')])));

    play(&mut game, Move::Place(down("D1", "DDD")));

    assert_eq!(game.scores(), [6, 9, 150]);
    let result = game.result().unwrap();
    assert_eq!(result.went_out, Some(2));
    assert_eq!(result.final_scores, [6 - 5, 9 - 1, 150 + 6]);
}

// spec: game-end/unplayed-tiles-are-subtracted
#[test]
fn nobody_gains_when_all_pass() {
    let tiles = [
        ('B', 2, 60),
        ('Z', 1, 10),
        ('A', 1, 1),
        ('T', 1, 1),
        ('C', 2, 20),
    ];
    let ruleset = small_ruleset(7, &tiles, 1, 4, 0);
    let mut game = game_with_racks(&ruleset, &["BBZA", "?TCC"]);
    play(&mut game, Move::Place(across("C4", "BB")));
    play(&mut game, Move::Place(down("D5", "CC")));

    pass(&mut game, 4);

    assert_eq!(game.scores(), [120, 100]);
    let result = game.result().unwrap();
    assert_eq!(result.went_out, None);
    assert_eq!(result.final_scores, [109, 99]);
}

// spec: game-end/unplayed-tiles-are-subtracted
#[test]
fn a_score_falls_below_zero() {
    let tiles = [('B', 1, 3), ('D', 1, 2), ('Q', 1, 10), ('A', 3, 1)];
    let ruleset = small_ruleset(7, &tiles, 0, 3, 0);
    let mut game = game_with_racks(&ruleset, &["BDQ", "AAA"]);
    play(&mut game, Move::Place(across("C4", "BD")));

    pass(&mut game, 4);

    assert_eq!(game.scores(), [5, 0]);
    assert_eq!(game.result().unwrap().final_scores, [-5, -3]);
}

// spec: game-end/the-result-names-the-winner
#[test]
fn the_highest_final_score_wins() {
    let game = game_where_player_1_goes_out();

    let result = game.result().unwrap();

    assert_eq!(result.final_scores, [189, 221]);
    assert_eq!(result.winners, [1]);
}

// spec: game-end/the-result-names-the-winner
#[test]
fn a_tie_is_broken_by_the_score_before_the_tiles_were_counted() {
    let tiles = [
        ('B', 1, 150),
        ('C', 1, 155),
        ('K', 1, 5),
        ('F', 1, 157),
        ('Q', 1, 10),
        ('D', 1, 2),
    ];
    let ruleset = small_ruleset(7, &tiles, 0, 3, 0);
    let mut game = game_with_racks(&ruleset, &["BCK", "FQD"]);
    play(&mut game, Move::Place(across("C4", "BC")));
    play(&mut game, Move::Place(at(&[("D5", 'F')])));

    pass(&mut game, 4);

    assert_eq!(game.scores(), [305, 312]);
    let result = game.result().unwrap();
    assert_eq!(result.final_scores, [300, 300]);
    assert_eq!(result.winners, [1]);
}

// spec: game-end/the-result-names-the-winner
#[test]
fn a_full_tie_is_shared() {
    let tiles = [('B', 2, 150), ('F', 2, 75), ('H', 2, 4)];
    let ruleset = small_ruleset(7, &tiles, 0, 3, 0);
    let mut game = game_with_racks(&ruleset, &["BBH", "FFH"]);
    play(&mut game, Move::Place(across("C4", "BB")));
    play(&mut game, Move::Place(down("D5", "FF")));

    pass(&mut game, 4);

    assert_eq!(game.scores(), [300, 300]);
    let result = game.result().unwrap();
    assert_eq!(result.final_scores, [296, 296]);
    assert_eq!(result.winners, [0, 1]);
}

/// Player 0 has 40 points and holds K and E, worth 6; player 1 has 12 points
/// and holds F and H, worth 9. Player 0 is to move.
fn game_where_player_0_leads() -> Game {
    let tiles = [
        ('A', 1, 40),
        ('O', 1, 0),
        ('K', 1, 5),
        ('E', 1, 1),
        ('C', 2, 6),
        ('F', 1, 4),
        ('H', 1, 5),
    ];
    let ruleset = small_ruleset(7, &tiles, 0, 4, 0);
    let mut game = game_with_racks(&ruleset, &["AOKE", "CCFH"]);
    play(&mut game, Move::Place(across("C4", "AO")));
    play(&mut game, Move::Place(down("D5", "CC")));
    game
}

// spec: game-end/a-player-may-resign
#[test]
fn a_resignation_in_a_two_player_game() {
    let mut game = game_where_player_0_leads();
    assert_eq!(game.scores(), [40, 12]);
    assert!(game.result().is_none());

    let outcome = game.apply(0, &Move::Resign, &AnyWord);

    assert_eq!(outcome, Ok(Outcome::Resigned));
    assert_eq!(game.scores(), [40, 12]);
    let result = game.result().unwrap();
    assert_eq!(result.final_scores, [34, 3]);
    assert_eq!(result.resigned, Some(0));
    assert_eq!(result.went_out, None);
    assert_eq!(result.winners, [1]);
}

// spec: game-end/a-player-may-resign
#[test]
fn the_others_are_ranked_among_themselves() {
    let tiles = [
        ('A', 1, 30),
        ('B', 1, 25),
        ('K', 1, 5),
        ('C', 2, 20),
        ('F', 1, 4),
        ('Z', 1, 45),
        ('D', 1, 2),
        ('E', 1, 1),
    ];
    let ruleset = small_ruleset(7, &tiles, 0, 3, 0);
    let mut game = game_with_racks(&ruleset, &["ABK", "CCF", "ZDE"]);
    play(&mut game, Move::Place(across("C4", "AB")));
    play(&mut game, Move::Place(down("D5", "CC")));
    play(&mut game, Move::Place(at(&[("E4", 'Z')])));
    assert_eq!(game.scores(), [55, 65, 100]);
    assert_eq!(game.to_move(), 0);

    resign(&mut game, 2);

    let result = game.result().unwrap();
    assert_eq!(result.final_scores, [50, 61, 97]);
    assert_eq!(result.resigned, Some(2));
    assert_eq!(result.winners, [1]);
}

// spec: game-end/a-player-may-resign
#[test]
fn the_others_share_a_full_tie() {
    let ruleset = classic();
    let left = |game: &Game, player: usize| -> u32 {
        game.rack(player)
            .unwrap()
            .iter()
            .map(|tile| ruleset.tile_points(*tile))
            .sum()
    };
    let mut game = game_where(&ruleset, 3, |game| {
        left(game, 1) == left(game, 2) && left(game, 0) < left(game, 1)
    });

    resign(&mut game, 0);

    let result = game.result().unwrap();
    assert!(result.final_scores[0] > result.final_scores[1]);
    assert_eq!(result.final_scores[1], result.final_scores[2]);
    assert_eq!(result.resigned, Some(0));
    assert_eq!(result.winners, [1, 2]);
}

// spec: game-end/a-player-may-resign
#[test]
fn a_tie_among_the_others_is_broken_by_the_score_before() {
    let tiles = [
        ('B', 1, 150),
        ('C', 1, 155),
        ('K', 1, 5),
        ('F', 1, 157),
        ('Q', 1, 10),
        ('D', 1, 2),
        ('Z', 3, 1),
    ];
    let ruleset = small_ruleset(7, &tiles, 0, 3, 0);
    let mut game = game_with_racks(&ruleset, &["BCK", "FQD", "ZZZ"]);
    play(&mut game, Move::Place(across("C4", "BC")));
    play(&mut game, Move::Place(at(&[("D5", 'F')])));
    assert_eq!(game.scores(), [305, 312, 0]);

    resign(&mut game, 2);

    let result = game.result().unwrap();
    assert_eq!(result.final_scores, [300, 300, -3]);
    assert_eq!(result.winners, [1]);
}

// spec: game-end/a-player-may-resign
#[test]
fn no_move_follows_a_resignation() {
    let mut game = game_where_player_0_leads();
    resign(&mut game, 0);
    let before = game.clone();
    let placement = from_rack(&game, 1, &cells("E4", true, 1));

    for player in 0..2 {
        for mv in [Move::Pass, Move::Resign, placement.clone()] {
            assert_eq!(
                game.apply(player, &mv, &AnyWord),
                Err(MoveError::GameOver),
                "{mv:?} by player {player}"
            );
        }
    }
    assert_eq!(game, before);
}
