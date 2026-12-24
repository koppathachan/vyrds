mod support;

use support::{
    AnyWord, across, cells, classic, classic_lines, from_rack, game_where, hex, holds, le_words,
    play, play_from_rack, rack_text, seed, small_ruleset, sorted, sorted_text, tiles_text,
};
use vyrds_rules::bag::chacha20_block;
use vyrds_rules::{
    Bag, Game, Generator, Move, MoveError, Outcome, PlacedTile, Placement, Seed, StartError, Tile,
};

/// Keystream blocks 0, 1 and 2 for the all-zero key and the all-zero nonce,
/// as printed by `openssl enc -chacha20` over zero bytes.
const ZERO_KEY_BLOCKS: [&str; 3] = [
    "76b8e0ada0f13d90405d6ae55386bd28bdd219b8a08ded1aa836efcc8b770dc7da41597c5157488d7724e03fb8d84a376a43b8f41518a11cc387b669b2ee6586",
    "9f07e7be5551387a98ba977c732d080dcb0f29a048e3656912c6533e32ee7aed29b721769ce64e43d57133b074d839d531ed1f28510afb45ace10a1f4b794d6f",
    "2d09a0e663266ce1ae7ed1081968a0758e718e997bd362c6b0c34634a9a0b35d012737681f7b5d0f281e3afde458bc1e73d2d313c9cf94c05ff3716240a248f2",
];

/// Keystream blocks 0 and 1 for the key 00 01 02 … 1f and the all-zero
/// nonce, from the same command.
const COUNTING_KEY_BLOCKS: [&str; 2] = [
    "39fd2b7dd9c5196a8dbd0377b8dc4a498a35d86fbcde6accb2cc7d4cd8ea24922b23cce7a26023ab3f0eef693ac87f64258235eab1f7a32dc22762a0485b410c",
    "18b84231ade6a6d113615c61af434e27f8b1f3f5e1ad5b5cecf8fc122a35755c7208086dd1ee3c5d9d815824640e003c9ba0f65ede5d59ce0d2a4a7f31955acd",
];

/// The block of RFC 8439 section 2.3.2: key 00 01 02 … 1f, nonce
/// 00 00 00 09 00 00 00 4a 00 00 00 00, block counter 1. The same command
/// prints the same bytes for these values.
const RFC_8439_BLOCK: &str = "10f1e7e4d13b5915500fdd1fa32071c4c7d1f4c733c068030422aa9ac3d46c4ed2826446079faa0914c2d705d98b02a2b5129cd1de164eb9cbd083e8a2503c4e";

/// The classic bag for the all-zero seed, front first, `?` for a blank. The
/// first 14 tiles are the opening racks of a two-player game.
const ALL_ZERO_SEED_ORDER: &str = "BUAEOOFKJD?LDPGIAGAYTIREUGANOIALBEQMOAEXZIWELHEMURUIATYAOEILEIEDCOVNTICRTEONNRHOSRATNRSEIPS?EVSFWDTN";

const ZERO_KEY: [u8; 32] = [0; 32];
const ZERO_NONCE: [u8; 12] = [0; 12];

fn counting_key() -> [u8; 32] {
    let mut key = [0u8; 32];
    for (byte, value) in key.iter_mut().zip(0u8..) {
        *byte = value;
    }
    key
}

// spec: bag-and-racks/the-bag-comes-from-a-seed
#[test]
fn the_block_function_matches_rfc_8439() {
    let nonce = [0, 0, 0, 0x09, 0, 0, 0, 0x4a, 0, 0, 0, 0];

    let block = chacha20_block(&counting_key(), 1, &nonce);

    assert_eq!(hex(&block), RFC_8439_BLOCK);
}

// spec: bag-and-racks/the-bag-comes-from-a-seed
#[test]
fn the_block_function_matches_reference_keystreams() {
    for (counter, expected) in (0u32..).zip(ZERO_KEY_BLOCKS) {
        let block = chacha20_block(&ZERO_KEY, counter, &ZERO_NONCE);

        assert_eq!(hex(&block), expected, "all-zero key, block {counter}");
    }
    for (counter, expected) in (0u32..).zip(COUNTING_KEY_BLOCKS) {
        let block = chacha20_block(&counting_key(), counter, &ZERO_NONCE);

        assert_eq!(hex(&block), expected, "counting key, block {counter}");
    }
}

// spec: bag-and-racks/the-bag-comes-from-a-seed
#[test]
fn the_generator_reads_the_keystream_as_little_endian_words() {
    let mut zero = Generator::new(&Seed(ZERO_KEY));
    let mut counting = Generator::new(&Seed(counting_key()));

    let zero_words: Vec<u32> = (0..48).map(|_| zero.next_u32()).collect();
    let counting_words: Vec<u32> = (0..32).map(|_| counting.next_u32()).collect();

    assert_eq!(zero_words, le_words(&ZERO_KEY_BLOCKS.concat()));
    assert_eq!(counting_words, le_words(&COUNTING_KEY_BLOCKS.concat()));
    assert_eq!(zero_words[0], 0xade0_b876);
}

// spec: bag-and-racks/the-bag-comes-from-a-seed
#[test]
fn a_bounded_draw_is_never_a_plain_remainder() {
    let words = le_words(&ZERO_KEY_BLOCKS.concat());
    let bound = 0x8000_0001;
    let kept = words.iter().position(|word| *word < bound).unwrap();
    assert!(kept > 0, "the first word must be one that is thrown away");
    let mut generator = Generator::new(&Seed(ZERO_KEY));

    let drawn = generator.below(bound);

    assert_eq!(drawn, words[kept]);
    assert_eq!(generator.next_u32(), words[kept + 1]);
}

// spec: bag-and-racks/the-bag-comes-from-a-seed
#[test]
fn a_bounded_draw_is_below_its_bound() {
    let words = le_words(&ZERO_KEY_BLOCKS.concat());
    let mut generator = Generator::new(&Seed(ZERO_KEY));

    assert_eq!(generator.below(100), words[0] % 100);
    assert_eq!(generator.below(1), 0);
    for bound in 1..2_000 {
        assert!(generator.below(bound) < bound);
    }
    let mut untouched = generator.clone();
    assert_eq!(generator.below(0), 0);
    assert_eq!(generator.next_u32(), untouched.next_u32());
}

// spec: bag-and-racks/the-bag-comes-from-a-seed
#[test]
fn the_shuffle_runs_from_the_last_position_down() {
    let mut shuffled: Vec<usize> = (0..10).collect();
    Generator::new(&seed(9)).shuffle(&mut shuffled);

    let mut by_hand: Vec<usize> = (0..10).collect();
    let mut generator = Generator::new(&seed(9));
    for i in (1..10).rev() {
        let j = generator.below(u32::try_from(i + 1).unwrap());
        by_hand.swap(i, usize::try_from(j).unwrap());
    }

    assert_eq!(shuffled, by_hand);
    let mut back_in_order = shuffled.clone();
    back_in_order.sort_unstable();
    assert_eq!(back_in_order, (0..10).collect::<Vec<usize>>());
}

// spec: bag-and-racks/the-bag-comes-from-a-seed
#[test]
fn the_same_seed_gives_the_same_bag() {
    let first = Game::new(classic(), 2, seed(77)).unwrap();
    let second = Game::new(classic(), 2, seed(77)).unwrap();

    assert_eq!(first.bag(), second.bag());
    assert_eq!(first.rack(0), second.rack(0));
    assert_eq!(first.rack(1), second.rack(1));
    assert_eq!(first, second);
}

// spec: bag-and-racks/the-bag-comes-from-a-seed
#[test]
fn different_seeds_give_different_bags() {
    let mut last_byte_one = [0u8; 32];
    last_byte_one[31] = 1;

    let zero = Bag::new(&classic(), &Seed([0; 32]));
    let one = Bag::new(&classic(), &Seed(last_byte_one));

    assert_ne!(zero.tiles(), one.tiles());
    assert_ne!(
        Game::new(classic(), 2, Seed([0; 32])).unwrap().bag(),
        Game::new(classic(), 2, Seed(last_byte_one)).unwrap().bag()
    );
}

// spec: bag-and-racks/the-bag-comes-from-a-seed
#[test]
fn the_order_for_the_all_zero_seed_never_changes() {
    let bag = Bag::new(&classic(), &Seed([0; 32]));
    let game = Game::new(classic(), 2, Seed([0; 32])).unwrap();
    let dealt: Vec<Tile> = [game.rack(0).unwrap(), game.rack(1).unwrap(), game.bag()].concat();

    assert_eq!(tiles_text(bag.tiles()), ALL_ZERO_SEED_ORDER);
    assert_eq!(tiles_text(&dealt), ALL_ZERO_SEED_ORDER);
}

// spec: bag-and-racks/the-bag-comes-from-a-seed
#[test]
fn every_tile_is_in_the_bag_once() {
    let ruleset = classic();
    let all = sorted(&ruleset.tiles_in_order());

    for number in 0..40 {
        for players in 2..=4 {
            let game = Game::new(ruleset.clone(), players, seed(number)).unwrap();
            let mut held = game.bag().to_vec();
            for player in 0..players {
                held.extend_from_slice(game.rack(player).unwrap());
            }

            assert_eq!(held.len(), 100);
            assert_eq!(sorted(&held), all, "seed {number}, {players} players");
        }
    }
}

// spec: bag-and-racks/a-game-starts-with-full-racks
#[test]
fn two_players_draw_in_order() {
    let ruleset = classic();
    let order = Bag::new(&ruleset, &seed(7)).tiles().to_vec();

    let game = Game::new(ruleset, 2, seed(7)).unwrap();

    assert_eq!(game.rack(0).unwrap(), &order[..7]);
    assert_eq!(game.rack(1).unwrap(), &order[7..14]);
    assert_eq!(game.bag(), &order[14..]);
    assert_eq!(game.bag().len(), 86);
    assert_eq!(game.to_move(), 0);
    assert_eq!(game.players(), 2);
    assert_eq!(game.scores(), [0, 0]);
    assert_eq!(game.rack(2), None);
    assert!(game.result().is_none());
}

// spec: bag-and-racks/a-game-starts-with-full-racks
#[test]
fn three_and_four_players_draw_in_order() {
    let ruleset = classic();
    let order = Bag::new(&ruleset, &seed(8)).tiles().to_vec();

    for players in [3, 4] {
        let game = Game::new(ruleset.clone(), players, seed(8)).unwrap();

        for player in 0..players {
            assert_eq!(
                game.rack(player).unwrap(),
                &order[player * 7..(player + 1) * 7]
            );
        }
        assert_eq!(game.bag(), &order[players * 7..]);
        assert_eq!(game.to_move(), 0);
    }
}

// spec: bag-and-racks/a-game-starts-with-full-racks
#[test]
fn one_player_is_refused() {
    let error = Game::new(classic(), 1, seed(0)).unwrap_err();

    assert_eq!(error, StartError::PlayerCount { players: 1 });
    assert_eq!(error.to_string(), "a game needs two to four players, not 1");
    assert_eq!(
        Game::new(classic(), 0, seed(0)),
        Err(StartError::PlayerCount { players: 0 })
    );
}

// spec: bag-and-racks/a-game-starts-with-full-racks
#[test]
fn five_players_are_refused() {
    assert_eq!(
        Game::new(classic(), 5, seed(0)),
        Err(StartError::PlayerCount { players: 5 })
    );
}

// spec: bag-and-racks/a-game-starts-with-full-racks
#[test]
fn a_ruleset_with_too_few_tiles_is_refused() {
    let ruleset = small_ruleset(9, &[('A', 10, 1)], 0, 7, 50);

    assert_eq!(
        Game::new(ruleset.clone(), 2, seed(0)),
        Err(StartError::TooFewTiles {
            tiles: 10,
            needed: 14
        })
    );
    assert_eq!(
        Game::new(ruleset, 3, seed(0)),
        Err(StartError::TooFewTiles {
            tiles: 10,
            needed: 21
        })
    );
}

// spec: bag-and-racks/draws-are-deterministic
#[test]
fn the_mover_draws_back_to_a_full_rack() {
    let mut game = Game::new(classic(), 2, seed(3)).unwrap();
    let rack_before = game.rack(0).unwrap().to_vec();
    let bag_before = game.bag().to_vec();
    let mv = from_rack(&game, 0, &cells("F8", true, 4));

    let outcome = game.apply(0, &mv, &AnyWord).unwrap();

    assert!(matches!(outcome, Outcome::Placed { drawn: 4, .. }));
    let expected: Vec<Tile> = [&rack_before[4..], &bag_before[..4]].concat();
    assert_eq!(game.rack(0).unwrap(), expected);
    assert_eq!(game.rack(0).unwrap().len(), 7);
    assert_eq!(game.bag(), &bag_before[4..]);
    assert_eq!(game.bag().len(), 82);
}

// spec: bag-and-racks/draws-are-deterministic
#[test]
fn a_short_bag_gives_a_short_rack() {
    let ruleset = small_ruleset(9, &[('A', 9, 1), ('B', 9, 1)], 0, 7, 50);
    let mut game = Game::new(ruleset, 2, seed(0)).unwrap();
    play_from_rack(&mut game, &cells("D5", true, 2));
    let rack_before = game.rack(1).unwrap().to_vec();
    let bag_before = game.bag().to_vec();
    assert_eq!(bag_before.len(), 2);
    let mv = from_rack(&game, 1, &cells("F3", false, 5));

    let outcome = game.apply(1, &mv, &AnyWord).unwrap();

    assert!(matches!(outcome, Outcome::Placed { drawn: 2, .. }));
    let expected: Vec<Tile> = [&rack_before[5..], &bag_before[..]].concat();
    assert_eq!(game.rack(1).unwrap(), expected);
    assert_eq!(game.rack(1).unwrap().len(), 4);
    assert!(game.bag().is_empty());
    assert!(game.result().is_none());
}

// spec: bag-and-racks/draws-are-deterministic
#[test]
fn an_empty_bag_gives_no_draw() {
    let ruleset = small_ruleset(9, &[('A', 7, 1), ('B', 7, 1)], 0, 7, 50);
    let mut game = Game::new(ruleset, 2, seed(0)).unwrap();
    assert!(game.bag().is_empty());
    let rack_before = game.rack(0).unwrap().to_vec();
    let mv = from_rack(&game, 0, &cells("D5", true, 3));

    let outcome = game.apply(0, &mv, &AnyWord).unwrap();

    assert!(matches!(outcome, Outcome::Placed { drawn: 0, .. }));
    assert_eq!(game.rack(0).unwrap(), &rack_before[3..]);
    assert_eq!(game.rack(0).unwrap().len(), 4);
}

// spec: bag-and-racks/tiles-played-come-from-the-movers-rack
#[test]
fn a_tile_the_mover_does_not_hold_is_refused() {
    let ruleset = small_ruleset(9, &[('E', 1, 1), ('A', 9, 1), ('T', 8, 1)], 0, 7, 50);
    let mut game = game_where(&ruleset, 2, |game| holds(game, 0, "E"));
    let before = game.clone();

    let error = game
        .apply(0, &Move::Place(across("D5", "EE")), &AnyWord)
        .unwrap_err();

    assert_eq!(
        error,
        MoveError::NotInRack {
            tile: Tile::Letter('E')
        }
    );
    assert_eq!(error.to_string(), "the rack lacks E for this move");
    assert_eq!(game, before);
}

// spec: bag-and-racks/tiles-played-come-from-the-movers-rack
#[test]
fn a_blank_the_mover_does_not_hold_is_refused() {
    let mut game = game_where(&classic(), 2, |game| !holds(game, 1, "?"));
    game.apply(0, &Move::Pass, &AnyWord).unwrap();
    let before = game.clone();
    let Tile::Letter(held) = game.rack(1).unwrap()[0] else {
        panic!("player 1 holds no blank");
    };
    let placements = vec![
        Placement {
            cell: support::cell("G8"),
            tile: PlacedTile::Blank('S'),
        },
        Placement {
            cell: support::cell("H8"),
            tile: PlacedTile::Letter(held),
        },
    ];

    let error = game
        .apply(1, &Move::Place(placements), &AnyWord)
        .unwrap_err();

    assert_eq!(error, MoveError::NotInRack { tile: Tile::Blank });
    assert_eq!(error.to_string(), "the rack lacks a blank for this move");
    assert_eq!(game, before);
}

// spec: bag-and-racks/tiles-played-come-from-the-movers-rack
#[test]
fn played_tiles_leave_the_rack() {
    let tiles = [
        ('H', 3, 4),
        ('O', 3, 1),
        ('R', 3, 1),
        ('N', 3, 1),
        ('A', 3, 1),
        ('E', 3, 1),
        ('T', 3, 1),
    ];
    let ruleset = small_ruleset(9, &tiles, 0, 7, 50);
    let mut game = game_where(&ruleset, 2, |game| {
        rack_text(game, 0) == sorted_text("HORNAET")
    });
    let bag_before = game.bag().to_vec();

    game.apply(0, &Move::Place(across("C5", "HORN")), &AnyWord)
        .unwrap();

    let rack = game.rack(0).unwrap();
    assert_eq!(sorted_text(&tiles_text(&rack[..3])), "AET");
    assert_eq!(&rack[3..], &bag_before[..4]);
}

// spec: bag-and-racks/tiles-played-come-from-the-movers-rack
#[test]
fn an_exchange_of_a_tile_the_mover_does_not_hold_is_refused() {
    let mut game = Game::new(classic(), 2, seed(4)).unwrap();
    let before = game.clone();
    let missing = ('A'..='Z')
        .map(Tile::Letter)
        .find(|tile| !game.rack(0).unwrap().contains(tile))
        .unwrap();

    let outcome = game.apply(0, &Move::Exchange(vec![missing]), &AnyWord);

    assert_eq!(outcome, Err(MoveError::NotInRack { tile: missing }));
    assert_eq!(game, before);
}

// spec: bag-and-racks/tiles-played-come-from-the-movers-rack
#[test]
fn a_move_of_more_tiles_than_the_rack_holds_is_refused() {
    let mut game = Game::new(classic(), 2, seed(4)).unwrap();
    let before = game.clone();
    let mut eight = game.rack(0).unwrap().to_vec();
    eight.push(eight[0]);
    let placements: Vec<Placement> = cells("D8", true, 8)
        .into_iter()
        .map(|cell| Placement {
            cell,
            tile: PlacedTile::Letter('A'),
        })
        .collect();

    assert_eq!(
        game.apply(0, &Move::Exchange(eight), &AnyWord),
        Err(MoveError::TooManyTiles)
    );
    assert_eq!(
        game.apply(0, &Move::Place(placements), &AnyWord),
        Err(MoveError::TooManyTiles)
    );
    assert_eq!(game, before);
}

// spec: bag-and-racks/exchange-and-pass
#[test]
fn three_tiles_are_exchanged() {
    let mut game = Game::new(classic(), 2, seed(5)).unwrap();
    let rack_before = game.rack(0).unwrap().to_vec();
    let bag_before = game.bag().to_vec();
    assert_eq!(bag_before.len(), 86);
    let returned = rack_before[..3].to_vec();

    let outcome = game.apply(0, &Move::Exchange(returned.clone()), &AnyWord);

    assert_eq!(outcome, Ok(Outcome::Exchanged { count: 3 }));
    let expected_rack: Vec<Tile> = [&rack_before[3..], &bag_before[..3]].concat();
    assert_eq!(game.rack(0).unwrap(), expected_rack);
    let unshuffled: Vec<Tile> = [&bag_before[3..], &returned[..]].concat();
    assert_eq!(game.bag().len(), 86);
    assert_eq!(sorted(game.bag()), sorted(&unshuffled));
    assert_ne!(game.bag(), unshuffled);
    assert_eq!(game.scores(), [0, 0]);
    assert_eq!(game.to_move(), 1);
}

// spec: bag-and-racks/exchange-and-pass
#[test]
fn a_low_bag_refuses_an_exchange() {
    let mut game = Game::new(classic(), 2, seed(11)).unwrap();
    for line in classic_lines() {
        play_from_rack(&mut game, &line);
    }
    play(&mut game, Move::Pass);
    assert_eq!(game.bag().len(), 6);
    let before = game.clone();
    let one = vec![game.rack(1).unwrap()[0]];

    let error = game.apply(1, &Move::Exchange(one), &AnyWord).unwrap_err();

    assert_eq!(error, MoveError::BagTooLow { bag: 6, needed: 7 });
    assert_eq!(
        error.to_string(),
        "the bag holds 6 tiles, and an exchange needs 7"
    );
    assert_eq!(game, before);
}

// spec: bag-and-racks/exchange-and-pass
#[test]
fn an_exchange_of_no_tiles_is_refused() {
    let mut game = Game::new(classic(), 2, seed(5)).unwrap();
    let before = game.clone();

    let outcome = game.apply(0, &Move::Exchange(Vec::new()), &AnyWord);

    assert_eq!(outcome, Err(MoveError::ExchangeEmpty));
    assert_eq!(game, before);
    assert_eq!(game.apply(0, &Move::Pass, &AnyWord), Ok(Outcome::Passed));
}

// spec: bag-and-racks/exchange-and-pass
#[test]
fn an_exchange_is_deterministic() {
    let mut first = Game::new(classic(), 2, seed(6)).unwrap();
    let mut second = Game::new(classic(), 2, seed(6)).unwrap();

    for game in [&mut first, &mut second] {
        play(game, Move::Pass);
        let two = game.rack(1).unwrap()[..2].to_vec();
        play(game, Move::Exchange(two));
        let four = game.rack(0).unwrap()[3..].to_vec();
        play(game, Move::Exchange(four));
    }

    assert_eq!(first.bag(), second.bag());
    assert_eq!(first, second);
}

// spec: bag-and-racks/exchange-and-pass
#[test]
fn a_pass_moves_only_the_turn() {
    let mut game = Game::new(classic(), 2, seed(5)).unwrap();
    play_from_rack(&mut game, &cells("F8", true, 4));
    play_from_rack(&mut game, &cells("H9", false, 3));
    let before = game.clone();

    let outcome = game.apply(0, &Move::Pass, &AnyWord);

    assert_eq!(outcome, Ok(Outcome::Passed));
    assert_eq!(game.board(), before.board());
    assert_eq!(game.rack(0), before.rack(0));
    assert_eq!(game.rack(1), before.rack(1));
    assert_eq!(game.bag(), before.bag());
    assert_eq!(game.scores(), before.scores());
    assert_eq!(game.to_move(), 1);
    assert!(game.result().is_none());
}
