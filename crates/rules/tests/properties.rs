mod support;

use std::collections::BTreeMap;

use support::cases::{Endings, Step, for_each_case, play_out};
use support::refusals::refused_moves;
use support::{AnyWord, NoWord, reference, sorted};
use vyrds_rules::{Game, Move, MoveError, Outcome, Tile, evaluate};

const CASES: u64 = 300;

// spec: game-replay/a-game-is-the-fold-of-its-seed-and-moves
// spec: game-replay/players-move-in-turn
#[test]
fn every_prefix_replays() {
    let mut endings = Endings::default();
    let mut resigned_out_of_turn = 0;

    for_each_case(CASES, |case| {
        let played = play_out(case, |step: &Step| {
            if *step.mv == Move::Resign && step.player != step.before.to_move() {
                resigned_out_of_turn += 1;
            }
            let replayed = Game::replay(
                case.ruleset.clone(),
                case.players,
                case.seed,
                step.moves,
                &AnyWord,
            )
            .unwrap();

            assert_eq!(&replayed, step.after, "after {} moves", step.moves.len());
        });
        endings.count(&played.game);
    });

    endings.assert_all_seen();
    assert!(
        resigned_out_of_turn > 0,
        "no generated game ended by a resignation out of turn"
    );
}

// spec: game-replay/an-illegal-move-changes-nothing
#[test]
fn refused_moves_leave_no_trace() {
    let mut endings = Endings::default();
    let mut kinds: BTreeMap<&str, usize> = BTreeMap::new();

    for_each_case(CASES, |case| {
        let plain = play_out(case, |_| {});
        let mut game = case.start();
        for (player, mv) in &plain.moves {
            for attempt in refused_moves(&game, mv) {
                let before = game.clone();
                let outcome = if attempt.every_word_allowed {
                    game.apply(attempt.player, &attempt.mv, &AnyWord)
                } else {
                    game.apply(attempt.player, &attempt.mv, &NoWord)
                };

                let error = outcome.expect_err(attempt.kind);
                assert!((attempt.is_expected)(&error), "{}: {error}", attempt.kind);
                assert_eq!(game, before, "{}", attempt.kind);
                *kinds.entry(attempt.kind).or_default() += 1;
            }
            game.apply(*player, mv, &AnyWord).unwrap();
        }

        assert_eq!(game, plain.game);
        if game.result().is_some() {
            let before = game.clone();
            for player in 0..=game.players() {
                for mv in [Move::Pass, Move::Resign] {
                    assert_eq!(game.apply(player, &mv, &AnyWord), Err(MoveError::GameOver));
                }
            }
            assert_eq!(game, before);
        }
        endings.count(&game);
    });

    endings.assert_all_seen();
    for kind in [
        "wrong player",
        "no such player",
        "exchange of nothing",
        "placement of nothing",
        "exchange of a tile not held",
        "placement of a tile not held",
        "more tiles than the rack holds",
        "cell off the board",
        "occupied cell",
        "disconnected placement",
        "first placement off the centre",
        "exchange with a low bag",
        "word the lexicon lacks",
    ] {
        assert!(kinds.contains_key(kind), "no refusal of the kind: {kind}");
    }
}

// spec: bag-and-racks/draws-are-deterministic
#[test]
fn no_tile_is_lost_or_made() {
    let mut endings = Endings::default();

    for_each_case(CASES, |case| {
        let all = sorted(&case.ruleset.tiles_in_order());
        let held = |game: &Game| {
            let mut tiles: Vec<Tile> = game
                .board()
                .tiles()
                .map(|placement| placement.tile.rack_tile())
                .collect();
            for player in 0..game.players() {
                tiles.extend_from_slice(game.rack(player).unwrap());
            }
            tiles.extend_from_slice(game.bag());
            sorted(&tiles)
        };
        assert_eq!(held(&case.start()), all, "at the start");

        let played = play_out(case, |step: &Step| {
            assert_eq!(held(step.after), all, "after {} moves", step.moves.len());
            let rack_size = case.ruleset.rack_size();
            for player in 0..case.players {
                assert!(step.after.rack(player).unwrap().len() <= rack_size);
            }
        });
        endings.count(&played.game);
    });

    endings.assert_all_seen();
}

// spec: scoring/a-placement-can-be-scored-without-being-played
// spec: scoring/tile-points
// spec: scoring/bonus-cells-count-once
// spec: scoring/all-tiles-bonus
// spec: scoring/blanks-score-zero
#[test]
fn preview_play_and_the_reference_scorer_agree() {
    let mut endings = Endings::default();
    let mut placements_scored = 0;
    let mut bonuses_earned = 0;
    let mut blanks_played = 0;

    for_each_case(CASES, |case| {
        let played = play_out(case, |step: &Step| {
            let gained = step.after.scores()[step.player] - step.before.scores()[step.player];
            let Move::Place(placements) = step.mv else {
                assert_eq!(gained, 0, "only a placement scores");
                assert_eq!(step.after.board(), step.before.board());
                return;
            };
            let preview =
                evaluate(step.before.board(), &case.ruleset, placements, &AnyWord).unwrap();
            let Outcome::Placed { play, .. } = step.outcome else {
                panic!("a placement gives a placement outcome");
            };
            let by_reference =
                reference::score(&case.spec, step.before.board(), step.after.board());

            assert_eq!(&preview, play, "after {} moves", step.moves.len());
            assert_eq!(i32::try_from(preview.score).unwrap(), gained);
            assert_eq!(
                preview.score,
                by_reference,
                "after {} moves",
                step.moves.len()
            );
            for (other, score) in step.after.scores().iter().enumerate() {
                if other != step.player {
                    assert_eq!(*score, step.before.scores()[other]);
                }
            }
            placements_scored += 1;
            if placements.len() == case.ruleset.rack_size() {
                bonuses_earned += 1;
            }
            if placements.iter().any(|placement| placement.tile.is_blank()) {
                blanks_played += 1;
            }
        });
        endings.count(&played.game);
    });

    endings.assert_all_seen();
    assert!(placements_scored > 1_000, "{placements_scored} placements");
    assert!(bonuses_earned > 50, "{bonuses_earned} all-tiles bonuses");
    assert!(
        blanks_played > 50,
        "{blanks_played} placements with a blank"
    );
}

// spec: game-end/unplayed-tiles-are-subtracted
// spec: game-end/the-result-names-the-winner
// spec: game-end/empty-bag-and-an-empty-rack
// spec: game-end/a-player-may-resign
#[test]
fn final_scores_follow_the_unplayed_tiles_rule() {
    let mut endings = Endings::default();
    let mut shared_wins = 0;
    let mut resigned_while_best = 0;

    for_each_case(CASES, |case| {
        let played = play_out(case, |step: &Step| {
            let Some(result) = step.after.result() else {
                assert_ne!(*step.mv, Move::Resign, "a resignation ends the game");
                return;
            };
            if result.went_out.is_some() {
                assert_eq!(result.went_out, Some(step.player));
                assert!(matches!(step.mv, Move::Place(_)));
            }
            if *step.mv == Move::Resign {
                assert_eq!(result.resigned, Some(step.player));
                assert_eq!(*step.outcome, Outcome::Resigned);
                assert_eq!(step.after.scores(), step.before.scores());
            } else {
                assert_eq!(result.resigned, None);
            }
        });
        let game = &played.game;
        endings.count(game);
        let Some(result) = game.result() else {
            return;
        };

        let left: Vec<i32> = (0..case.players)
            .map(|player| reference::points_left(&case.spec, game.rack(player).unwrap()))
            .collect();
        let all_left: i32 = left.iter().sum();
        let expected: Vec<i32> = (0..case.players)
            .map(|player| {
                let from_play = game.scores()[player];
                if result.went_out == Some(player) {
                    from_play + all_left
                } else {
                    from_play - left[player]
                }
            })
            .collect();
        assert_eq!(result.final_scores, expected);

        if let Some(player) = result.went_out {
            assert_eq!(result.resigned, None);
            assert!(game.rack(player).unwrap().is_empty());
            assert!(game.bag().is_empty());
        } else if let Some(player) = result.resigned {
            assert_eq!(played.moves.last(), Some(&(player, Move::Resign)));
        } else {
            let last = &played.moves[played.moves.len() - 2 * case.players..];
            assert!(last.iter().all(|(_, mv)| *mv == Move::Pass));
        }

        let in_the_running: Vec<usize> = (0..case.players)
            .filter(|player| result.resigned != Some(*player))
            .collect();
        let best = in_the_running
            .iter()
            .map(|player| expected[*player])
            .max()
            .unwrap();
        if let Some(player) = result.resigned
            && expected[player] > best
        {
            resigned_while_best += 1;
        }
        let top: Vec<usize> = in_the_running
            .into_iter()
            .filter(|player| expected[*player] == best)
            .collect();
        let best_before = top.iter().map(|player| game.scores()[*player]).max();
        let winners: Vec<usize> = top
            .into_iter()
            .filter(|player| Some(game.scores()[*player]) == best_before)
            .collect();
        assert_eq!(result.winners, winners);
        if winners.len() > 1 {
            shared_wins += 1;
        }
    });

    endings.assert_all_seen();
    assert!(shared_wins > 0, "no generated game ended in a shared win");
    assert!(
        resigned_while_best > 0,
        "no generated game had the best player resign"
    );
}
