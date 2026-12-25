mod support;

use support::{
    AnyWord, across, cells, classic, from_rack, game_where, holds, pass, play, play_from_rack,
    resign, seed, small_ruleset, stored_game, word_list,
};
use vyrds_rules::{
    Game, Move, MoveError, Outcome, Placement, PlacementError, ReplayError, StartError, Tile,
};

// spec: game-replay/a-game-is-the-fold-of-its-seed-and-moves
#[test]
fn the_referee_rebuilds_a_stored_game() {
    let (seed, live, moves) = stored_game();
    assert_eq!(moves.len(), 12);

    let replayed = Game::replay(classic(), 2, seed, &moves, &AnyWord).unwrap();

    assert_eq!(replayed.board(), live.board());
    assert_eq!(replayed.rack(0), live.rack(0));
    assert_eq!(replayed.rack(1), live.rack(1));
    assert_eq!(replayed.bag(), live.bag());
    assert_eq!(replayed.scores(), live.scores());
    assert_eq!(replayed.to_move(), live.to_move());
    assert_eq!(replayed.result(), live.result());
    assert_eq!(replayed, live);
}

// spec: game-replay/a-game-is-the-fold-of-its-seed-and-moves
#[test]
fn a_replayed_game_goes_on_like_the_live_one() {
    let (seed, mut live, moves) = stored_game();
    let mut replayed = Game::replay(classic(), 2, seed, &moves, &AnyWord).unwrap();

    for game in [&mut live, &mut replayed] {
        let two = game.rack(0).unwrap()[..2].to_vec();
        play(game, Move::Exchange(two));
        pass(game, 4);
    }

    assert!(live.result().is_some());
    assert_eq!(replayed, live);
}

// spec: game-replay/a-game-is-the-fold-of-its-seed-and-moves
#[test]
fn a_stored_list_with_a_bad_move_stops_the_replay() {
    let (seed, _, mut moves) = stored_game();
    let Move::Place(fifth) = &moves[4].1 else {
        panic!("the fifth stored move is a placement");
    };
    let moved_away: Vec<Placement> = cells("A1", true, fifth.len())
        .into_iter()
        .zip(fifth)
        .map(|(cell, placement)| Placement {
            cell,
            tile: placement.tile,
        })
        .collect();
    moves[4].1 = Move::Place(moved_away);

    let error = Game::replay(classic(), 2, seed, &moves, &AnyWord).unwrap_err();

    assert_eq!(
        error,
        ReplayError::Move {
            index: 4,
            error: MoveError::Placement(PlacementError::NotConnected)
        }
    );
    assert_eq!(
        error.to_string(),
        "move 5 is refused: no tile is next to a tile on the board"
    );
}

// spec: game-replay/a-game-is-the-fold-of-its-seed-and-moves
#[test]
fn a_replay_that_cannot_start_gives_the_reason() {
    let outcome = Game::replay(classic(), 1, seed(42), &[], &AnyWord);

    assert_eq!(
        outcome,
        Err(ReplayError::Start(StartError::PlayerCount { players: 1 }))
    );
}

// spec: game-replay/an-illegal-move-changes-nothing
#[test]
fn a_word_missing_from_the_lexicon_is_refused() {
    let tiles = [('Q', 3, 10), ('Z', 3, 10), ('X', 3, 8), ('A', 9, 1)];
    let ruleset = small_ruleset(9, &tiles, 0, 7, 50);
    let mut game = game_where(&ruleset, 2, |game| holds(game, 0, "QZX"));
    let before = game.clone();

    let error = game
        .apply(
            0,
            &Move::Place(across("D5", "QZX")),
            &word_list(&["QUIZ", "ZAX"]),
        )
        .unwrap_err();

    assert_eq!(
        error,
        MoveError::Placement(PlacementError::NotAWord {
            word: "QZX".to_owned()
        })
    );
    assert!(error.to_string().contains("QZX"));
    assert!(holds(&game, 0, "QZX"));
    assert_eq!(game.to_move(), 0);
    assert_eq!(game, before);
}

// spec: game-replay/an-illegal-move-changes-nothing
#[test]
fn every_kind_of_refusal_leaves_the_game_as_it_was() {
    let mut game = Game::new(classic(), 2, seed(13)).unwrap();
    play_from_rack(&mut game, &cells("F8", true, 4));
    play(&mut game, Move::Pass);
    let before = game.clone();
    let missing = ('A'..='Z')
        .map(Tile::Letter)
        .find(|tile| !game.rack(0).unwrap().contains(tile))
        .unwrap();
    let refused = [
        (1, Move::Pass),
        (2, Move::Pass),
        (0, Move::Place(Vec::new())),
        (0, from_rack(&game, 0, &cells("A1", true, 3))),
        (0, from_rack(&game, 0, &cells("G8", true, 2))),
        (0, from_rack(&game, 0, &cells("N9", true, 3))),
        (0, Move::Exchange(Vec::new())),
        (0, Move::Exchange(vec![missing])),
    ];

    for (player, mv) in &refused {
        let outcome = game.apply(*player, mv, &AnyWord);

        assert!(outcome.is_err(), "{mv:?} by player {player}");
        assert_eq!(game, before, "{mv:?} by player {player}");
    }
}

// spec: game-replay/an-illegal-move-changes-nothing
#[test]
fn a_move_after_the_end_is_refused() {
    let mut game = Game::new(classic(), 2, seed(13)).unwrap();
    pass(&mut game, 4);
    assert!(game.result().is_some());
    let before = game.clone();
    let placement = from_rack(&game, 0, &cells("F8", true, 4));

    assert_eq!(
        game.apply(0, &Move::Pass, &AnyWord),
        Err(MoveError::GameOver)
    );
    assert_eq!(
        game.apply(0, &placement, &AnyWord),
        Err(MoveError::GameOver)
    );
    assert_eq!(
        game.apply(1, &Move::Pass, &AnyWord),
        Err(MoveError::GameOver)
    );
    assert_eq!(
        game.apply(7, &Move::Pass, &AnyWord),
        Err(MoveError::GameOver)
    );
    assert_eq!(game, before);
}

// spec: game-replay/players-move-in-turn
#[test]
fn a_move_out_of_turn_is_refused() {
    let mut game = Game::new(classic(), 2, seed(13)).unwrap();
    let before = game.clone();

    let error = game.apply(1, &Move::Pass, &AnyWord).unwrap_err();

    assert_eq!(error, MoveError::NotYourTurn { to_move: 0 });
    assert_eq!(error.to_string(), "it is player 0's turn");
    assert_eq!(game.to_move(), 0);
    assert_eq!(game, before);
}

// spec: game-replay/players-move-in-turn
#[test]
fn turns_go_round_three_players() {
    let mut game = Game::new(classic(), 3, seed(13)).unwrap();

    let placement = from_rack(&game, 0, &cells("F8", true, 4));
    assert!(game.apply(0, &placement, &AnyWord).is_ok());
    assert_eq!(game.to_move(), 1);
    let one = vec![game.rack(1).unwrap()[0]];
    assert_eq!(
        game.apply(1, &Move::Exchange(one), &AnyWord),
        Ok(Outcome::Exchanged { count: 1 })
    );
    assert_eq!(game.to_move(), 2);
    assert_eq!(game.apply(2, &Move::Pass, &AnyWord), Ok(Outcome::Passed));

    assert_eq!(game.to_move(), 0);
}

// spec: game-replay/players-move-in-turn
#[test]
fn a_player_index_that_is_not_in_the_game_is_refused() {
    let mut game = Game::new(classic(), 2, seed(13)).unwrap();
    let before = game.clone();

    let error = game.apply(2, &Move::Pass, &AnyWord).unwrap_err();

    assert_eq!(error, MoveError::NoSuchPlayer { player: 2 });
    assert_eq!(error.to_string(), "the game has no player 2");
    assert_eq!(game, before);
}

// spec: game-replay/players-move-in-turn
#[test]
fn a_resignation_out_of_turn_is_accepted() {
    let mut game = Game::new(classic(), 2, seed(13)).unwrap();
    assert_eq!(game.to_move(), 0);

    let outcome = game.apply(1, &Move::Resign, &AnyWord);

    assert_eq!(outcome, Ok(Outcome::Resigned));
    let result = game.result().unwrap();
    assert_eq!(result.resigned, Some(1));
    assert_eq!(result.winners, [0]);
}

// spec: game-replay/players-move-in-turn
#[test]
fn a_resignation_in_turn_is_accepted() {
    let mut game = Game::new(classic(), 3, seed(13)).unwrap();
    pass(&mut game, 1);
    assert_eq!(game.to_move(), 1);

    let outcome = game.apply(1, &Move::Resign, &AnyWord);

    assert_eq!(outcome, Ok(Outcome::Resigned));
    assert_eq!(game.result().unwrap().resigned, Some(1));
}

// spec: game-replay/players-move-in-turn
#[test]
fn a_resignation_by_a_player_who_is_not_in_the_game_is_refused() {
    let mut game = Game::new(classic(), 2, seed(13)).unwrap();
    let before = game.clone();

    let outcome = game.apply(2, &Move::Resign, &AnyWord);

    assert_eq!(outcome, Err(MoveError::NoSuchPlayer { player: 2 }));
    assert!(game.result().is_none());
    assert_eq!(game, before);
}

// spec: game-replay/players-move-in-turn
#[test]
fn a_resigned_game_replays() {
    let (seed, mut live, mut moves) = stored_game();
    let out_of_turn = (live.to_move() + 1) % live.players();
    moves.push(resign(&mut live, out_of_turn));

    let replayed = Game::replay(classic(), 2, seed, &moves, &AnyWord).unwrap();

    assert_eq!(live.result().unwrap().resigned, Some(out_of_turn));
    assert_eq!(replayed.result(), live.result());
    assert_eq!(replayed, live);
    let mut one_more = moves.clone();
    one_more.push((0, Move::Pass));
    assert_eq!(
        Game::replay(classic(), 2, seed, &one_more, &AnyWord),
        Err(ReplayError::Move {
            index: moves.len(),
            error: MoveError::GameOver
        })
    );
}
