mod support;

use std::future::Future;
use std::pin::pin;
use std::task::{Context, Waker};

use prost::Message;
use rusqlite::Connection;
use rusqlite::types::Value;
use support::database::every_value;
use support::desk::{DESK_GAME_ID, DESK_JOIN_SECRET, Desk};
use support::world::{Seated, World, next_view};
use support::{
    PATIENCE, Player, a_row, across_the_centre, all_a_ruleset, all_a_words, blank, classic, holds,
    index, letter, library, reason, seed_where, shipped_words, small_ruleset, state, wire_move,
    wire_tiles, word_in_rack, words,
};
use tokio_stream::StreamExt;
use tonic::{Code, Request};
use vyrds_lexicon::{ListId, WordList};
use vyrds_proto::convert::ConvertError;
use vyrds_proto::signing::Call;
use vyrds_proto::v1;
use vyrds_proto::v1::MoveRefusalReason as Reason;
use vyrds_proto::v1::game_service_server::GameService;
use vyrds_rules::{
    Cell, Game, Move, MoveError, PlacedTile, PlacementError, ReplayError, Seed, StartError, Tile,
    evaluate,
};
use vyrds_server::referee::{
    self, Change, GameId, OpeningBytes, RefereeError, StoredGame, refusal_for,
};
use vyrds_server::service::{Hub, Subscription, status_for};
use vyrds_server::store::{FILE_NAME, Store};

fn all_a_desk(players: u32) -> Desk {
    Desk::seated(&all_a_ruleset(), library([all_a_words()]), players, [5; 32])
}

fn all_a_world() -> World {
    World::new(&all_a_ruleset(), library([all_a_words()]), 100)
}

// spec: game-server/creating-a-game-returns-its-id-and-a-join-secret
#[test]
fn the_referee_opens_a_game_from_the_bytes_it_is_given() {
    let drawn = OpeningBytes {
        game_id: [1; 16],
        join_secret: [2; 32],
        seed: [3; 32],
    };
    let list = all_a_words().id();

    let opened = referee::open(3, 7, 8, &drawn, [9; 32], list).unwrap();

    assert_eq!(opened.answer.game_id, [1; 16]);
    assert_eq!(opened.answer.join_secret, [2; 32]);
    let record = opened.record;
    assert_eq!(record.id, GameId([1; 16]));
    assert_eq!(record.players, 3);
    assert_eq!(record.seed, Seed([3; 32]));
    assert_eq!(record.join_secret_hash, referee::sha256(&[2; 32]));
    assert_ne!(record.join_secret_hash, [2; 32]);
    assert_eq!(record.ruleset_hash, [9; 32]);
    assert_eq!(record.word_list, list);
    assert!(record.seats.is_empty());
    assert!(record.moves.is_empty());
}

// spec: game-server/creating-a-game-returns-its-id-and-a-join-secret
#[tokio::test]
async fn a_game_is_opened() {
    let world = all_a_world();

    let opened = world.create(2).await.unwrap();

    assert_eq!(opened.game_id.len(), 16);
    assert_eq!(opened.join_secret.len(), 32);
    let stored = world.stored(&opened.game_id);
    assert_eq!(stored.record.players, 2);
    assert!(stored.record.seats.is_empty());
    assert!(stored.record.moves.is_empty());
    assert_eq!(stored.record.word_list, all_a_words().id());
    assert_eq!(stored.record.ruleset_hash, world.service.ruleset_hash());
    assert_eq!(
        stored.ruleset,
        referee::ruleset_message(&all_a_ruleset()).unwrap()
    );
    for players in [3, 4] {
        let opened = world.create(players).await.unwrap();
        assert_eq!(world.stored(&opened.game_id).record.players, index(players));
    }
}

// spec: game-server/creating-a-game-returns-its-id-and-a-join-secret
#[tokio::test]
async fn two_games_differ() {
    let world = all_a_world();

    let one = world.create(2).await.unwrap();
    let other = world.create(2).await.unwrap();

    assert_ne!(one.game_id, other.game_id);
    assert_ne!(one.join_secret, other.join_secret);
    let seeds = [&one, &other].map(|opened| world.stored(&opened.game_id).record.seed);
    assert_ne!(seeds[0], seeds[1]);
    for opened in [&one, &other] {
        let seed = world.stored(&opened.game_id).record.seed.0;
        assert_ne!(seed.to_vec(), opened.join_secret);
        assert_ne!(seed, [0; 32]);
        assert_ne!(opened.game_id, [0; 16]);
        assert_ne!(opened.join_secret, [0; 32]);
    }
}

// spec: game-server/creating-a-game-returns-its-id-and-a-join-secret
#[tokio::test]
async fn the_secret_is_not_stored() {
    let world = all_a_world();
    let opened = world.create(2).await.unwrap();
    let hash = referee::sha256(&opened.join_secret);

    let database = Connection::open(world.folder.path().join(FILE_NAME)).unwrap();
    let values = every_value(&database);

    assert!(values.len() > 8, "the rows were not read");
    for value in &values {
        if let Value::Blob(bytes) = value {
            assert!(!holds(bytes, &opened.join_secret));
        }
    }
    let stored_hash: Vec<u8> = database
        .query_row(
            "SELECT join_secret_hash FROM games WHERE id = ?1",
            [&opened.game_id],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(stored_hash, hash);
    drop(database);
    for entry in std::fs::read_dir(world.folder.path()).unwrap() {
        let file = std::fs::read(entry.unwrap().path()).unwrap();
        assert!(!holds(&file, &opened.join_secret));
    }
}

// spec: game-server/creating-a-game-returns-its-id-and-a-join-secret
#[tokio::test]
async fn a_bad_player_count_is_refused() {
    let world = all_a_world();
    let drawn = OpeningBytes {
        game_id: [1; 16],
        join_secret: [2; 32],
        seed: [3; 32],
    };

    for players in [0, 1, 5, 6, u32::MAX] {
        let error = referee::open(players, 0, 10, &drawn, [9; 32], all_a_words().id()).unwrap_err();
        assert_eq!(error, RefereeError::PlayerCount { players });

        let status = world.create(players).await.unwrap_err();
        assert_eq!(status.code(), Code::InvalidArgument, "{players} players");
    }
    assert_eq!(world.store().game_count().unwrap(), 0);
}

// spec: game-server/creating-a-game-returns-its-id-and-a-join-secret
#[tokio::test]
async fn the_cap_is_kept() {
    let world = World::new(&all_a_ruleset(), library([all_a_words()]), 2);
    world.create(2).await.unwrap();
    world.create(4).await.unwrap();

    let status = world.create(2).await.unwrap_err();

    assert_eq!(status.code(), Code::ResourceExhausted);
    assert_eq!(world.store().game_count().unwrap(), 2);

    let drawn = OpeningBytes {
        game_id: [1; 16],
        join_secret: [2; 32],
        seed: [3; 32],
    };
    let list = all_a_words().id();
    assert_eq!(
        referee::open(2, 2, 2, &drawn, [9; 32], list).unwrap_err(),
        RefereeError::GameCapReached { limit: 2 }
    );
    assert_eq!(
        referee::open(2, 3, 2, &drawn, [9; 32], list).unwrap_err(),
        RefereeError::GameCapReached { limit: 2 }
    );
    assert!(referee::open(2, 1, 2, &drawn, [9; 32], list).is_ok());
}

// spec: game-server/creating-a-game-returns-its-id-and-a-join-secret
#[test]
fn the_store_counts_the_games_inside_the_transaction_that_opens_one() {
    let folder = support::work_folder();
    let store = Store::open(folder.path()).unwrap();
    let ruleset = referee::ruleset_message(&all_a_ruleset()).unwrap();
    let ruleset_hash = store.put_ruleset(&ruleset).unwrap();
    assert_eq!(ruleset_hash, referee::sha256(&ruleset));
    assert_eq!(store.put_ruleset(&ruleset).unwrap(), ruleset_hash);
    assert_eq!(store.ruleset(&ruleset_hash).unwrap(), Some(ruleset.clone()));
    assert_eq!(store.ruleset(&[0; 32]).unwrap(), None);

    let mut seen = Vec::new();
    for number in 0u8..3 {
        let drawn = OpeningBytes {
            game_id: [number; 16],
            join_secret: [number; 32],
            seed: [number; 32],
        };
        let outcome = store
            .open_game(|stored| {
                seen.push(stored);
                match referee::open(2, stored, 2, &drawn, ruleset_hash, all_a_words().id()) {
                    Ok(opened) => (Some(opened.record), Ok(opened.answer)),
                    Err(error) => (None, Err(error)),
                }
            })
            .unwrap();
        assert_eq!(outcome.is_ok(), number < 2);
    }

    assert_eq!(seen, [0, 1, 2]);
    assert_eq!(store.game_count().unwrap(), 2);
    let stored = store.game(&GameId([1; 16])).unwrap().unwrap();
    assert_eq!(stored.record.seed, Seed([1; 32]));
    assert_eq!(stored.record.join_secret_hash, referee::sha256(&[1; 32]));
    assert_eq!(stored.ruleset, ruleset);
    assert_eq!(store.game(&GameId([2; 16])).unwrap(), None);
}

// spec: game-server/a-seat-is-joined-with-the-join-secret
#[test]
fn seats_fill_in_join_order() {
    let mut desk = Desk::open(&all_a_ruleset(), library([all_a_words()]), 2, [5; 32]);
    let (first, second) = (Player::numbered(1), Player::numbered(2));

    let one = desk.join(&first).unwrap();
    let waiting = one.answer.view.clone().unwrap();
    assert_eq!(waiting.seat, 0);
    assert_eq!(state(&waiting), v1::GameState::Waiting);
    assert_eq!(
        waiting
            .seats
            .iter()
            .map(|seat| seat.joined)
            .collect::<Vec<_>>(),
        [true, false]
    );
    assert!(matches!(one.change, Some(Change::TakeSeat { seat: 0, .. })));

    let two = desk.join(&second).unwrap();
    let active = two.answer.view.unwrap();
    assert_eq!(active.seat, 1);
    assert_eq!(state(&active), v1::GameState::Active);
    assert_eq!(active.to_move, 0);
    assert_eq!(active.move_number, 0);
    assert!(active.seats.iter().all(|seat| seat.joined));
    assert_eq!(desk.stored.record.seats[0].public_key, first.public_key());
    assert_eq!(desk.stored.record.seats[1].public_key, second.public_key());
    assert_eq!(state(&desk.view(0)), v1::GameState::Active);
}

// spec: game-server/a-seat-is-joined-with-the-join-secret
#[test]
fn a_wrong_secret_is_refused() {
    let mut desk = Desk::open(&all_a_ruleset(), library([all_a_words()]), 2, [5; 32]);
    let player = Player::numbered(1);

    for at in [0, 17, 31] {
        let mut secret = DESK_JOIN_SECRET;
        secret[at] ^= 1;
        let error = desk
            .join_signed(&player, &player.join(&DESK_GAME_ID, &secret))
            .unwrap_err();
        assert_eq!(error, RefereeError::WrongJoinSecret);
        assert_eq!(status_for(&error).code(), Code::PermissionDenied);
    }
    assert!(desk.stored.record.seats.is_empty());

    let short = player.join(&DESK_GAME_ID, &DESK_JOIN_SECRET[..31]);
    let error = desk.join_signed(&player, &short).unwrap_err();
    assert_eq!(error, RefereeError::JoinSecretLength { length: 31 });
    assert_eq!(status_for(&error).code(), Code::InvalidArgument);
    let hash = desk.stored.record.join_secret_hash;
    let error = desk
        .join_signed(&player, &player.join(&DESK_GAME_ID, &hash))
        .unwrap_err();
    assert_eq!(error, RefereeError::WrongJoinSecret);
}

// spec: game-server/a-seat-is-joined-with-the-join-secret
#[test]
fn a_repeated_join_is_the_same_seat() {
    let mut desk = Desk::open(&all_a_ruleset(), library([all_a_words()]), 3, [5; 32]);
    let first = Player::numbered(1);
    desk.join(&first).unwrap();
    let before = desk.stored.clone();

    let again = desk.join(&first.clone().named(b"another name")).unwrap();

    assert_eq!(again.change, None);
    assert_eq!(again.knock, None);
    assert_eq!(again.answer.view.unwrap().seat, 0);
    assert_eq!(desk.stored, before);
    assert_eq!(desk.stored.record.seats.len(), 1);

    desk.join(&Player::numbered(2)).unwrap();
    desk.join(&Player::numbered(3)).unwrap();
    let full = desk.join(&first).unwrap();
    assert_eq!(full.change, None);
    assert_eq!(full.answer.view.unwrap().seat, 0);
}

// spec: game-server/a-seat-is-joined-with-the-join-secret
#[test]
fn a_full_game_takes_no_one_else() {
    let mut desk = all_a_desk(2);
    let before = desk.stored.clone();

    let error = desk.join(&Player::numbered(3)).unwrap_err();

    assert_eq!(error, RefereeError::GameFull);
    assert_eq!(status_for(&error).code(), Code::FailedPrecondition);
    assert_eq!(desk.stored, before);
}

// spec: game-server/a-seat-is-joined-with-the-join-secret
#[tokio::test]
async fn an_unknown_game_is_not_found() {
    let world = all_a_world();
    let opened = world.create(2).await.unwrap();
    let player = Player::fresh();
    let mut other_id = opened.game_id.clone();
    other_id[0] ^= 1;

    let status = world
        .join(player.join(&other_id, &opened.join_secret))
        .await
        .unwrap_err();

    assert_eq!(status.code(), Code::NotFound);
    assert!(world.stored(&opened.game_id).record.seats.is_empty());

    let request = referee::read_join(Some(&player.join(&other_id, &opened.join_secret))).unwrap();
    assert_eq!(
        referee::join(None, &world.library, &request).unwrap_err(),
        RefereeError::NoSuchGame
    );
    let short_id = player.join(&other_id[..15], &opened.join_secret);
    assert_eq!(
        referee::read_join(Some(&short_id)).err(),
        Some(RefereeError::GameIdLength { length: 15 })
    );
}

// spec: game-server/a-seat-is-joined-with-the-join-secret
#[test]
fn a_long_name_is_refused() {
    let mut desk = Desk::open(&all_a_ruleset(), library([all_a_words()]), 2, [5; 32]);

    let error = desk
        .join(&Player::numbered(1).named(&[7; 257]))
        .unwrap_err();

    assert_eq!(
        error,
        RefereeError::NameTooLong {
            length: 257,
            limit: 256
        }
    );
    assert_eq!(status_for(&error).code(), Code::InvalidArgument);
    assert!(desk.stored.record.seats.is_empty());

    desk.join(&Player::numbered(1).named(&[7; 256])).unwrap();
    assert_eq!(desk.stored.record.seats[0].name, [7; 256]);
}

// spec: game-server/the-server-referees-every-move
#[test]
fn a_placement_is_accepted_and_scored() {
    let (mut desk, word) = Desk::classic_with_a_word();
    let ruleset = classic();
    let mv = across_the_centre(&ruleset, &word);
    let Move::Place(placements) = &mv else {
        unreachable!("the helper places tiles");
    };
    let expected = evaluate(desk.game().board(), &ruleset, placements, &shipped_words()).unwrap();

    let decision = desk.play(0, &mv);

    assert_eq!(decision.answer.refusal, None);
    assert!(matches!(
        decision.change,
        Some(Change::AppendMove {
            number: 0,
            seat: 0,
            ..
        })
    ));
    let view = decision.answer.view.unwrap();
    let centre = ruleset.centre();
    let on_board: String = view
        .board
        .iter()
        .inspect(|placed| assert_eq!(index(placed.row), centre.row))
        .map(|placed| placed.letter.as_str())
        .collect();
    assert_eq!(on_board, word);
    assert_eq!(index(view.board[0].col), centre.col);
    assert!(expected.score > 0);
    assert_eq!(view.seats[0].score, i32::try_from(expected.score).unwrap());
    assert_eq!(view.seats[1].score, 0);
    assert_eq!(view.rack.len(), 7);
    assert_eq!(view.to_move, 1);
    assert_eq!(view.move_number, 1);
    assert_eq!(index(view.bag_count), 100 - 14 - word.len());
    assert_eq!(state(&view), v1::GameState::Active);
    let Some(v1::move_record::Kind::Place(placed)) = &view.history[0].kind else {
        panic!("the history holds the placement");
    };
    assert_eq!(view.history[0].seat, 0);
    assert_eq!(placed.score, expected.score);
    assert_eq!(placed.words.len(), 1);
    assert_eq!(placed.words[0].word, word);
    assert!(placed.words[0].across);
    assert_eq!(placed.placements.len(), word.len());
    assert_eq!(desk.view(1).board, view.board);
    assert_eq!(desk.moves(), 1);
}

// spec: game-server/the-server-referees-every-move
#[test]
fn a_word_the_list_lacks_is_refused() {
    let ruleset = all_a_ruleset();
    let mut desk = Desk::seated(&ruleset, library([words(1, &["AA"])]), 2, [5; 32]);
    let before = desk.view(0);

    let decision = desk.play(0, &a_row(&ruleset, 3, 3));

    let refusal = decision.answer.refusal.clone().unwrap();
    assert_eq!(reason(&decision.answer), Some(Reason::NotAWord));
    assert_eq!(refusal.word, "AAA");
    assert_eq!(refusal.detail, "AAA is not in the lexicon");
    assert_eq!(decision.change, None);
    assert_eq!(decision.answer.view, Some(before));
    assert_eq!(desk.moves(), 0);
}

fn cell_of(refusal: &v1::MoveRefusal) -> Option<(u32, u32)> {
    refusal.row.zip(refusal.col)
}

// spec: game-server/the-server-referees-every-move
#[test]
fn every_refusal_of_the_rules_has_its_reason() {
    let ruleset = all_a_ruleset();
    let mut desk = Desk::seated(&ruleset, library([words(1, &["AA"])]), 2, [5; 32]);
    let place = |placements: &[vyrds_rules::Placement]| Move::Place(placements.to_vec());

    let no_cell = desk.refuse(0, &place(&[]), Reason::NoTiles);
    assert_eq!(cell_of(&no_cell), None);
    assert_eq!(no_cell.word, "");
    assert_eq!(no_cell.detail, "the placement has no tiles");
    let off = desk.refuse(0, &place(&[letter(7, 2, 'A')]), Reason::OffBoard);
    assert_eq!(cell_of(&off), Some((7, 2)));
    let twice = [letter(3, 3, 'A'), letter(3, 3, 'A')];
    let duplicate = desk.refuse(0, &place(&twice), Reason::DuplicateCell);
    assert_eq!(cell_of(&duplicate), Some((3, 3)));
    let diagonal = [letter(3, 3, 'A'), letter(4, 4, 'A')];
    desk.refuse(0, &place(&diagonal), Reason::NotOneLine);
    let apart = [letter(3, 3, 'A'), letter(3, 5, 'A')];
    let gap = desk.refuse(0, &place(&apart), Reason::Gap);
    assert_eq!(cell_of(&gap), Some((3, 4)));
    let corner = [letter(0, 0, 'A'), letter(0, 1, 'A')];
    let misses = desk.refuse(0, &place(&corner), Reason::MissesCentre);
    assert_eq!(cell_of(&misses), Some((3, 3)));
    desk.refuse(0, &place(&[letter(3, 3, 'A')]), Reason::FirstMoveTooShort);
    let not_a_word = desk.refuse(0, &a_row(&ruleset, 3, 3), Reason::NotAWord);
    assert_eq!(not_a_word.word, "AAA");
    desk.refuse(0, &a_row(&ruleset, 2, 4), Reason::TooManyTiles);
    desk.refuse(
        0,
        &Move::Exchange(vec![Tile::Letter('A'); 4]),
        Reason::TooManyTiles,
    );
    desk.refuse(
        0,
        &place(&[letter(3, 3, 'B'), letter(3, 4, 'A')]),
        Reason::NotInRack,
    );
    desk.refuse(0, &Move::Exchange(vec![Tile::Blank]), Reason::NotInRack);
    desk.refuse(0, &Move::Exchange(Vec::new()), Reason::ExchangeEmpty);
    let out_of_turn = desk.refuse(1, &Move::Pass, Reason::NotYourTurn);
    assert_eq!(out_of_turn.detail, "it is player 0's turn");

    desk.accept(0, &a_row(&ruleset, 3, 2));
    let occupied = desk.refuse(1, &place(&[letter(3, 3, 'A')]), Reason::Occupied);
    assert_eq!(cell_of(&occupied), Some((3, 3)));
    desk.refuse(1, &place(&[letter(0, 0, 'A')]), Reason::NotConnected);

    desk.accept(0, &Move::Resign);
    for seat in [0, 1] {
        let over = desk.refuse(seat, &Move::Pass, Reason::GameOver);
        assert_eq!(over.detail, "the game is over");
    }
}

// spec: game-server/the-server-referees-every-move
#[test]
fn a_letter_the_ruleset_lacks_and_a_low_bag_are_refused() {
    let with_blanks = small_ruleset(7, &[('A', 10, 1)], 30, 3);
    let seed = seed_where(&with_blanks, 2, |game| {
        game.rack(0).unwrap().contains(&Tile::Blank)
    });
    let mut desk = Desk::seated(&with_blanks, library([all_a_words()]), 2, seed);
    let unknown = Move::Place(vec![blank(3, 3, 'Z')]);
    desk.refuse(0, &unknown, Reason::UnknownLetter);

    let few_tiles = small_ruleset(7, &[('A', 8, 1)], 0, 3);
    let mut desk = Desk::seated(&few_tiles, library([all_a_words()]), 2, [5; 32]);
    assert_eq!(desk.view(0).bag_count, 2);
    let low = desk.refuse(
        0,
        &Move::Exchange(vec![Tile::Letter('A')]),
        Reason::BagTooLow,
    );
    assert_eq!(low.detail, "the bag holds 2 tiles, and an exchange needs 3");
}

// spec: game-server/the-server-referees-every-move
#[test]
fn every_refusal_of_the_rules_crate_maps_to_one_reason() {
    let cell = Cell::new(4, 9);
    let placement = |error: PlacementError| MoveError::Placement(error);
    type Case = (MoveError, Reason, &'static str, Option<(u32, u32)>);
    let cases: Vec<Case> = vec![
        (MoveError::GameOver, Reason::GameOver, "", None),
        (
            MoveError::NoSuchPlayer { player: 9 },
            Reason::Malformed,
            "",
            None,
        ),
        (
            MoveError::NotYourTurn { to_move: 2 },
            Reason::NotYourTurn,
            "",
            None,
        ),
        (MoveError::TooManyTiles, Reason::TooManyTiles, "", None),
        (
            MoveError::NotInRack { tile: Tile::Blank },
            Reason::NotInRack,
            "",
            None,
        ),
        (MoveError::ExchangeEmpty, Reason::ExchangeEmpty, "", None),
        (
            MoveError::BagTooLow { bag: 3, needed: 7 },
            Reason::BagTooLow,
            "",
            None,
        ),
        (
            placement(PlacementError::NoTiles),
            Reason::NoTiles,
            "",
            None,
        ),
        (
            placement(PlacementError::OffBoard { cell }),
            Reason::OffBoard,
            "",
            Some((4, 9)),
        ),
        (
            placement(PlacementError::Occupied { cell }),
            Reason::Occupied,
            "",
            Some((4, 9)),
        ),
        (
            placement(PlacementError::DuplicateCell { cell }),
            Reason::DuplicateCell,
            "",
            Some((4, 9)),
        ),
        (
            placement(PlacementError::NotOneLine),
            Reason::NotOneLine,
            "",
            None,
        ),
        (
            placement(PlacementError::Gap { cell }),
            Reason::Gap,
            "",
            Some((4, 9)),
        ),
        (
            placement(PlacementError::MissesCentre { centre: cell }),
            Reason::MissesCentre,
            "",
            Some((4, 9)),
        ),
        (
            placement(PlacementError::FirstMoveTooShort),
            Reason::FirstMoveTooShort,
            "",
            None,
        ),
        (
            placement(PlacementError::NotConnected),
            Reason::NotConnected,
            "",
            None,
        ),
        (
            placement(PlacementError::UnknownLetter { letter: 'Q' }),
            Reason::UnknownLetter,
            "",
            None,
        ),
        (
            placement(PlacementError::NoWordFormed),
            Reason::NoWordFormed,
            "",
            None,
        ),
        (
            placement(PlacementError::NotAWord {
                word: "ZZXQ".to_owned(),
            }),
            Reason::NotAWord,
            "ZZXQ",
            None,
        ),
    ];

    let mut reasons = Vec::new();
    for (error, expected, word, cell) in &cases {
        let refusal = refusal_for(error);
        assert_eq!(Reason::try_from(refusal.reason), Ok(*expected), "{error:?}");
        assert_eq!(refusal.word, *word, "{error:?}");
        assert_eq!(cell_of(&refusal), *cell, "{error:?}");
        assert_eq!(refusal.detail, error.to_string());
        reasons.push(*expected);
    }

    reasons.extend([
        Reason::try_from(referee::not_started().reason).unwrap(),
        Reason::try_from(referee::stale(1, 4).reason).unwrap(),
    ]);
    reasons.sort();
    reasons.dedup();
    let every_reason: Vec<Reason> = (1..=21).map(|n| Reason::try_from(n).unwrap()).collect();
    assert_eq!(reasons, every_reason);
    assert!(Reason::try_from(22).is_err());
}

// spec: game-server/the-server-referees-every-move
#[test]
fn a_move_that_is_no_move_is_refused_as_malformed() {
    let mut desk = all_a_desk(2);
    let before = desk.stored.clone();
    let two_letters = v1::Move {
        kind: Some(v1::r#move::Kind::Place(v1::PlaceMove {
            placements: vec![v1::Placement {
                row: 3,
                col: 3,
                letter: "AA".to_owned(),
                blank: false,
            }],
        })),
    };
    let lettered_blank = v1::Move {
        kind: Some(v1::r#move::Kind::Exchange(v1::ExchangeMove {
            tiles: vec![v1::Tile {
                letter: "A".to_owned(),
                blank: true,
            }],
        })),
    };

    for (message, detail) in [
        (None, ConvertError::MoveWithoutKind),
        (Some(v1::Move { kind: None }), ConvertError::MoveWithoutKind),
        (Some(two_letters), ConvertError::LongLetter { chars: 2 }),
        (Some(lettered_blank), ConvertError::BlankWithLetter),
    ] {
        let signed = desk.players[0].move_message(&desk.game_id(), 0, 0, message);
        let decision = desk.play_signed(&signed).unwrap();
        assert_eq!(reason(&decision.answer), Some(Reason::Malformed));
        assert_eq!(decision.answer.refusal.unwrap().detail, detail.to_string());
        assert_eq!(decision.change, None);
        assert_eq!(decision.answer.view.unwrap().move_number, 0);
    }
    assert_eq!(desk.stored, before);

    let unreadable = v1::SignedPayload {
        payload: vec![0xFF, 0xFF, 0xFF],
        signature: vec![0; 64],
    };
    let error = desk.play_signed(&unreadable).unwrap_err();
    assert_eq!(error, RefereeError::UnreadableBody { call: "MakeMove" });
    assert_eq!(status_for(&error).code(), Code::InvalidArgument);
}

// spec: game-server/the-server-referees-every-move
#[test]
fn a_move_out_of_turn_is_refused() {
    let mut desk = all_a_desk(3);

    desk.refuse(1, &Move::Pass, Reason::NotYourTurn);
    desk.refuse(2, &a_row(&all_a_ruleset(), 3, 2), Reason::NotYourTurn);
    desk.accept(0, &Move::Pass);
    desk.refuse(0, &Move::Pass, Reason::NotYourTurn);
    desk.refuse(2, &Move::Pass, Reason::NotYourTurn);
    desk.accept(1, &Move::Pass);
}

// spec: game-server/the-server-referees-every-move
#[test]
fn a_waiting_game_takes_no_move() {
    let mut desk = Desk::open(&all_a_ruleset(), library([all_a_words()]), 2, [5; 32]);
    desk.join(&Player::numbered(1)).unwrap();

    for (number, mv) in [(0, Move::Pass), (0, Move::Resign), (3, Move::Pass)] {
        let decision = desk.play_numbered(0, number, &mv);
        assert_eq!(reason(&decision.answer), Some(Reason::NotStarted));
        assert_eq!(decision.change, None);
        let view = decision.answer.view.unwrap();
        assert_eq!(state(&view), v1::GameState::Waiting);
        assert_eq!(view.move_number, 0);
    }
    assert_eq!(desk.moves(), 0);
}

// spec: game-server/the-server-referees-every-move
#[test]
fn an_exchange_and_a_pass_are_played() {
    let (mut desk, _) = Desk::classic_with_a_word();
    let before = desk.game();
    let rack_before = before.rack(0).unwrap().to_vec();
    let bag_before = desk.view(0).bag_count;
    let given: Vec<Tile> = rack_before[..2].to_vec();

    let after_exchange = desk.accept(0, &Move::Exchange(given.clone()));
    let after_pass = desk.accept(1, &Move::Pass);

    assert_eq!(bag_before, 86);
    assert_eq!(after_exchange.bag_count, 86);
    assert_eq!(after_exchange.to_move, 1);
    assert_eq!(after_exchange.rack.len(), 7);
    assert_eq!(after_exchange.rack[..5], wire_tiles(&rack_before[2..]));
    assert_eq!(
        after_exchange.rack[5..],
        wire_tiles(&before.bag()[..2]),
        "the two new tiles are the next two of the bag"
    );
    assert_eq!(
        after_exchange.rack,
        wire_tiles(desk.game().rack(0).unwrap())
    );
    assert_eq!(after_pass.bag_count, 86);
    assert_eq!(after_pass.to_move, 0);
    assert_eq!(after_pass.move_number, 2);
    assert_eq!(desk.view(0).rack, after_exchange.rack);
    assert_eq!(desk.view(0).to_move, 0);
}

// spec: game-server/the-server-referees-every-move
#[test]
fn a_resignation_ends_the_game() {
    let mut desk = all_a_desk(2);
    assert_eq!(desk.view(0).to_move, 0);

    let view = desk.accept(1, &Move::Resign);

    assert_eq!(state(&view), v1::GameState::Ended);
    let result = view.result.clone().unwrap();
    assert_eq!(result.resigned, Some(1));
    assert_eq!(result.winners, [0]);
    assert_eq!(result.went_out, None);
    assert_eq!(result.final_scores, [-3, -3]);
    assert_eq!(
        view.history[0],
        v1::MoveRecord {
            seat: 1,
            kind: Some(v1::move_record::Kind::Resign(v1::ResignMove {})),
        }
    );
    let other = desk.view(0);
    assert_eq!(state(&other), v1::GameState::Ended);
    assert_eq!(other.result, Some(result));
}

// spec: game-server/a-move-names-the-move-number-it-follows
#[test]
fn a_retry_is_not_played_twice() {
    let mut desk = all_a_desk(2);
    let first = desk.play_numbered(0, 0, &Move::Pass);
    assert!(first.change.is_some());

    let again = desk.play_numbered(0, 0, &Move::Pass);

    assert_eq!(again.answer.refusal, None);
    assert_eq!(again.change, None);
    assert_eq!(again.knock, None);
    assert_eq!(again.answer.view, first.answer.view);
    assert_eq!(desk.moves(), 1);

    let exchange = Move::Exchange(vec![Tile::Letter('A')]);
    let other_move = desk.play_numbered(0, 0, &exchange);
    assert_eq!(reason(&other_move.answer), Some(Reason::Stale));
    let other_seat = desk.play_numbered(1, 0, &Move::Pass);
    assert_eq!(reason(&other_seat.answer), Some(Reason::Stale));
    assert_eq!(desk.moves(), 1);

    desk.accept(1, &Move::Resign);
    let resigned_again = desk.play_numbered(1, 1, &Move::Resign);
    assert_eq!(resigned_again.answer.refusal, None);
    assert_eq!(resigned_again.change, None);
    assert_eq!(desk.moves(), 2);
}

// spec: game-server/a-move-names-the-move-number-it-follows
#[test]
fn an_old_move_is_stale() {
    let mut desk = all_a_desk(2);
    for seat in [0, 1, 0, 1] {
        desk.accept(seat, &Move::Exchange(vec![Tile::Letter('A')]));
    }
    let before = desk.stored.clone();

    let decision = desk.play_numbered(0, 1, &Move::Pass);

    assert_eq!(reason(&decision.answer), Some(Reason::Stale));
    assert_eq!(decision.change, None);
    let view = decision.answer.view.unwrap();
    assert_eq!(view.move_number, 4);
    assert_eq!(view.history.len(), 4);
    assert_eq!(desk.stored, before);
    let late_by_one = desk.play_numbered(0, 3, &Move::Pass);
    assert_eq!(reason(&late_by_one.answer), Some(Reason::Stale));
    assert_eq!(
        late_by_one.answer.refusal.unwrap().detail,
        "the move follows move 3, and the game has 4 moves"
    );
}

// spec: game-server/a-move-names-the-move-number-it-follows
#[test]
fn a_move_from_the_future_is_stale() {
    let mut desk = all_a_desk(2);

    for number in [1, 3, usize::try_from(u32::MAX).unwrap()] {
        let decision = desk.play_numbered(0, number, &Move::Pass);
        assert_eq!(reason(&decision.answer), Some(Reason::Stale), "{number}");
        assert_eq!(decision.change, None);
        assert_eq!(decision.answer.view.unwrap().move_number, 0);
    }
    assert_eq!(desk.moves(), 0);
    desk.accept(0, &Move::Pass);
}

// spec: game-server/a-seat-sees-its-own-rack-and-never-anothers
#[test]
fn two_seats_see_different_racks() {
    let (desk, _) = Desk::classic_with_a_word();
    let dealt = Game::new(classic(), 2, desk.stored.record.seed).unwrap();
    let racks = [0, 1].map(|seat| wire_tiles(dealt.rack(seat).unwrap()));

    let views = [0, 1].map(|seat| desk.view(seat));

    assert_ne!(racks[0], racks[1]);
    for seat in [0, 1] {
        assert_eq!(views[seat].rack.len(), 7);
        assert_eq!(views[seat].rack, racks[seat]);
        assert_ne!(views[seat].rack, racks[1 - seat]);
        assert_eq!(index(views[seat].seat), seat);
        assert_eq!(views[seat].bag_count, 86);
        assert_eq!(views[seat].game_id, desk.game_id());
    }
}

// spec: game-server/a-seat-sees-its-own-rack-and-never-anothers
#[test]
fn a_waiting_game_shows_no_rack() {
    let mut desk = Desk::open(&classic(), library([shipped_words()]), 2, [8; 32]);
    let first = Player::numbered(1);

    let waiting = desk.join(&first).unwrap().answer.view.unwrap();

    assert_eq!(state(&waiting), v1::GameState::Waiting);
    assert!(waiting.rack.is_empty());
    assert_eq!(waiting.result, None);
    assert!(desk.view(0).rack.is_empty());
    desk.join(&Player::numbered(2)).unwrap();
    assert_eq!(desk.view(0).rack.len(), 7);
}

// spec: game-server/a-seat-sees-its-own-rack-and-never-anothers
#[test]
fn an_exchange_hides_its_tiles() {
    let (mut desk, _) = Desk::classic_with_a_word();
    let given = desk.game().rack(0).unwrap()[..3].to_vec();

    desk.accept(0, &Move::Exchange(given));

    let exchange = v1::MoveRecord {
        seat: 0,
        kind: Some(v1::move_record::Kind::Exchange(v1::ExchangeRecord {
            count: 3,
        })),
    };
    assert_eq!(exchange.encode_to_vec(), [0x1A, 0x02, 0x08, 0x03]);
    for seat in [0, 1] {
        assert_eq!(desk.view(seat).history, std::slice::from_ref(&exchange));
    }
}

// spec: game-server/a-seat-sees-its-own-rack-and-never-anothers
#[tokio::test]
async fn nothing_secret_is_in_an_answer() {
    let world = World::classic();
    let mut answers: Vec<Vec<u8>> = Vec::new();
    let opened = world.create(2).await.unwrap();
    answers.push(opened.encode_to_vec());
    let mut seated = Seated {
        game_id: opened.game_id,
        join_secret: opened.join_secret,
        players: Vec::new(),
    };
    for _ in 0..2 {
        answers.push(world.take_seat(&mut seated).await.encode_to_vec());
    }
    let handles = [b"the knock handle of seat 0", b"the knock handle of seat 1"];
    for (seat, handle) in handles.iter().enumerate() {
        let answer = world
            .set_knock_handle(seated.players[seat].knock_handle(
                &seated.game_id,
                seat,
                handle.as_slice(),
            ))
            .await
            .unwrap();
        answers.push(answer.encode_to_vec());
    }
    let mut stream = world
        .watch(seated.players[1].watch(&seated.game_id, 1))
        .await
        .unwrap();
    answers.push(next_view(&mut stream).await.encode_to_vec());

    let rack = world.game(&seated.game_id).rack(0).unwrap().to_vec();
    let mut moves = vec![(0, Move::Exchange(rack[..2].to_vec()))];
    if let Some(word) = word_in_rack(
        &shipped_words(),
        world.game(&seated.game_id).rack(1).unwrap(),
    ) {
        moves.push((1, across_the_centre(&classic(), &word)));
    }
    let next = moves.len() % 2;
    moves.extend((0..4).map(|turn| ((next + turn) % 2, Move::Pass)));
    for (seat, mv) in &moves {
        let answer = world.play(&seated, *seat, mv).await;
        assert_eq!(answer.refusal, None);
        answers.push(answer.encode_to_vec());
        answers.push(next_view(&mut stream).await.encode_to_vec());
        for seat in [0, 1] {
            let synced = world
                .sync(seated.players[seat].sync(&seated.game_id, seat))
                .await
                .unwrap();
            answers.push(synced.encode_to_vec());
        }
    }
    let refused = world.play(&seated, 0, &Move::Pass).await;
    assert_eq!(reason(&refused), Some(Reason::GameOver));
    answers.push(refused.encode_to_vec());
    let view = world.view(&seated, 0).await;
    assert_eq!(state(&view), v1::GameState::Ended);
    let list = world
        .service
        .get_word_list(Request::new(v1::GetWordListRequest { id: view.word_list }))
        .await
        .unwrap()
        .into_inner();
    answers.push(list.encode_to_vec());

    let stored = world.stored(&seated.game_id);
    assert_eq!(stored.record.seats[0].knock_handle, handles[0]);
    let mut secrets: Vec<(&str, Vec<u8>)> = vec![
        ("the seed", stored.record.seed.0.to_vec()),
        (
            "the hash of the join secret",
            stored.record.join_secret_hash.to_vec(),
        ),
    ];
    for (seat, player) in seated.players.iter().enumerate() {
        assert_eq!(stored.record.seats[seat].public_key, player.public_key());
        secrets.push(("a public key", player.public_key().to_vec()));
        secrets.push(("a knock handle", handles[seat].to_vec()));
    }
    assert!(answers.len() > 20, "only {} answers", answers.len());
    for answer in &answers {
        for (what, secret) in &secrets {
            assert!(!holds(answer, secret), "an answer holds {what}");
        }
    }
    let name = &seated.players[0].name;
    assert!(
        answers.iter().any(|answer| holds(answer, name)),
        "the search finds what an answer does hold"
    );
}

// spec: game-server/a-seat-sees-its-own-rack-and-never-anothers
#[test]
fn the_ruleset_comes_with_join_and_sync() {
    let ruleset = classic();
    let mut desk = Desk::open(&ruleset, library([shipped_words()]), 2, [8; 32]);
    let message = v1::Ruleset::try_from(&ruleset).unwrap();

    let joined = desk.join(&Player::numbered(1)).unwrap().answer;
    desk.join(&Player::numbered(2)).unwrap();
    let synced = desk.sync(1);

    for (carried, view) in [
        (joined.ruleset, joined.view.unwrap()),
        (synced.ruleset, synced.view.unwrap()),
    ] {
        let carried = carried.unwrap();
        assert_eq!(carried, message);
        assert_eq!(vyrds_rules::Ruleset::try_from(&carried).unwrap(), ruleset);
        let hash = referee::sha256(&carried.encode_to_vec());
        assert_eq!(view.ruleset_hash, hash);
        assert_eq!(desk.stored.record.ruleset_hash, hash);
        assert_eq!(
            view.word_list,
            Some(v1::WordListId::from(shipped_words().id()))
        );
    }
    assert_eq!(
        referee::sha256(&desk.stored.ruleset),
        desk.stored.record.ruleset_hash
    );
}

// spec: game-server/a-game-replays-from-its-stored-seed-and-moves
#[tokio::test]
async fn a_second_service_on_the_same_store_shows_the_same_game() {
    let ruleset = all_a_ruleset();
    let world = World::new(&ruleset, library([all_a_words()]), 100);
    let seated = world.seated(3).await;
    world.play(&seated, 0, &a_row(&ruleset, 3, 2)).await;
    world
        .play(&seated, 1, &Move::Exchange(vec![Tile::Letter('A')]))
        .await;
    world.play(&seated, 2, &Move::Pass).await;
    world.set_handle(&seated, 1, b"kept over the restart").await;
    let mut before = Vec::new();
    for seat in 0..3 {
        before.push(world.view(&seated, seat).await);
    }
    assert_eq!(before[0].move_number, 3);

    let world = world.again(&ruleset, library([all_a_words()]));

    for (seat, view) in before.iter().enumerate() {
        assert_eq!(world.view(&seated, seat).await, *view, "seat {seat}");
    }
    let answer = world.play(&seated, 0, &a_row(&ruleset, 5, 1)).await;
    assert_eq!(answer.refusal, None);
    let view = answer.view.unwrap();
    assert_eq!(view.move_number, 4);
    assert_eq!(view.to_move, 1);
    assert_eq!(view.board.len(), 3);
    assert_eq!(world.knocks.next().await, b"kept over the restart");
}

// spec: game-server/a-game-replays-from-its-stored-seed-and-moves
#[tokio::test]
async fn the_stored_record_is_the_game() {
    let world = World::classic();
    let seated = world.seated(2).await;
    let dealt = world.game(&seated.game_id);
    let first = match word_in_rack(&shipped_words(), dealt.rack(0).unwrap()) {
        Some(word) => across_the_centre(&classic(), &word),
        None => Move::Exchange(dealt.rack(0).unwrap()[..4].to_vec()),
    };
    for (seat, mv) in [
        (0, first),
        (1, Move::Exchange(dealt.rack(1).unwrap()[..3].to_vec())),
        (0, Move::Pass),
    ] {
        assert_eq!(world.play(&seated, seat, &mv).await.refusal, None);
    }

    let stored = world.stored(&seated.game_id);
    let mut game = Game::new(classic(), 2, stored.record.seed).unwrap();
    for stored_move in &stored.record.moves {
        let message = v1::Move::decode(stored_move.message.as_slice()).unwrap();
        game.apply(
            stored_move.seat,
            &Move::try_from(&message).unwrap(),
            &shipped_words(),
        )
        .unwrap();
    }

    assert_eq!(stored.record.moves.len(), 3);
    for seat in [0, 1] {
        let view = world.view(&seated, seat).await;
        let board: Vec<v1::Placement> = game
            .board()
            .tiles()
            .map(|placed| v1::Placement::try_from(placed).unwrap())
            .collect();
        assert_eq!(view.board, board);
        let scores: Vec<i32> = view.seats.iter().map(|seat| seat.score).collect();
        assert_eq!(scores, game.scores());
        assert_eq!(view.rack, wire_tiles(game.rack(seat).unwrap()));
        assert_eq!(index(view.bag_count), game.bag().len());
        assert_eq!(index(view.to_move), game.to_move());
    }
}

/// A game opened under version 1 of a word list, with the two versions:
/// version 1 lacks `AAA` and version 2 has it.
async fn a_game_under_version_1() -> (World, Seated, WordList, WordList) {
    let version_1 = words(1, &["AA"]);
    let version_2 = words(2, &["AA", "AAA"]);
    let world = World::new(&all_a_ruleset(), library([version_1.clone()]), 100);
    let seated = world.seated(2).await;
    (world, seated, version_1, version_2)
}

// spec: game-server/a-game-replays-from-its-stored-seed-and-moves
#[tokio::test]
async fn a_game_keeps_its_word_list() {
    let ruleset = all_a_ruleset();
    let (world, seated, version_1, version_2) = a_game_under_version_1().await;

    let world = world.again(&ruleset, library([version_1.clone(), version_2.clone()]));

    assert_eq!(world.service.newest_list(), version_2.id());
    let old = world.play(&seated, 0, &a_row(&ruleset, 3, 3)).await;
    assert_eq!(reason(&old), Some(Reason::NotAWord));
    assert_eq!(
        old.view.unwrap().word_list,
        Some(v1::WordListId::from(version_1.id()))
    );
    assert_eq!(
        world.stored(&seated.game_id).record.word_list,
        version_1.id()
    );

    let new = world.seated(2).await;
    let accepted = world.play(&new, 0, &a_row(&ruleset, 3, 3)).await;
    assert_eq!(accepted.refusal, None);
    assert_eq!(
        accepted.view.unwrap().word_list,
        Some(v1::WordListId::from(version_2.id()))
    );
}

// spec: game-server/a-game-replays-from-its-stored-seed-and-moves
#[tokio::test]
async fn a_game_without_its_list_is_not_judged() {
    let ruleset = all_a_ruleset();
    let (world, seated, version_1, version_2) = a_game_under_version_1().await;

    let world = world.again(&ruleset, library([version_2]));

    let player = &seated.players[0];
    let game_id = &seated.game_id;
    let synced = world.sync(player.sync(game_id, 0)).await.unwrap_err();
    assert_eq!(synced.code(), Code::FailedPrecondition);
    assert!(synced.message().contains(&version_1.id().to_string()));
    let moved = world
        .make_move(player.make_move(game_id, 0, 0, &Move::Pass))
        .await
        .unwrap_err();
    assert_eq!(moved.code(), Code::FailedPrecondition);
    let watched = world.watch(player.watch(game_id, 0)).await.err().unwrap();
    assert_eq!(watched.code(), Code::FailedPrecondition);
    let joined = world
        .join(player.join(game_id, &seated.join_secret))
        .await
        .unwrap_err();
    assert_eq!(joined.code(), Code::FailedPrecondition);
    assert!(world.stored(game_id).record.moves.is_empty());

    let same_version_other_words = words(1, &["AA", "AAAA"]);
    let world = world.again(&ruleset, library([same_version_other_words]));
    let synced = world.sync(player.sync(game_id, 0)).await.unwrap_err();
    assert_eq!(synced.code(), Code::FailedPrecondition);
}

// spec: game-server/a-game-replays-from-its-stored-seed-and-moves
#[test]
fn a_stored_game_that_cannot_be_read_is_not_served() {
    let desk = all_a_desk(2);
    let request =
        referee::read_seat_request(Some(&desk.players[0].sync(&desk.game_id(), 0))).unwrap();
    let sync = |stored: StoredGame| referee::sync(Some(stored), &desk.library, &request);

    let mut no_ruleset = desk.stored.clone();
    no_ruleset.ruleset = vec![0xFF; 9];
    let error = sync(no_ruleset).unwrap_err();
    assert_eq!(error, RefereeError::RulesetGone);
    assert_eq!(status_for(&error).code(), Code::FailedPrecondition);

    let mut unplayable_ruleset = desk.stored.clone();
    unplayable_ruleset.ruleset = v1::Ruleset::default().encode_to_vec();
    assert_eq!(
        sync(unplayable_ruleset).unwrap_err(),
        RefereeError::RulesetGone
    );

    let stored_move = |seat: usize, message: Vec<u8>| {
        let mut stored = desk.stored.clone();
        Change::AppendMove {
            number: 0,
            seat,
            message,
        }
        .apply_to(&mut stored.record);
        stored
    };
    let error = sync(stored_move(0, vec![0xFF; 3])).unwrap_err();
    assert_eq!(error, RefereeError::StoredMove { number: 0 });
    assert_eq!(status_for(&error).code(), Code::Internal);

    let out_of_turn = wire_move(&Move::Pass).encode_to_vec();
    let error = sync(stored_move(1, out_of_turn)).unwrap_err();
    assert_eq!(
        error,
        RefereeError::Unplayable(ReplayError::Move {
            index: 0,
            error: MoveError::NotYourTurn { to_move: 0 },
        })
    );
    let status = status_for(&error);
    assert_eq!(status.code(), Code::Internal);
    assert_eq!(status.message(), "the stored game cannot be read");

    let mut too_few_tiles = desk.stored.clone();
    too_few_tiles.ruleset =
        referee::ruleset_message(&small_ruleset(7, &[('A', 4, 1)], 0, 3)).unwrap();
    assert_eq!(
        sync(too_few_tiles).unwrap_err(),
        RefereeError::Unplayable(ReplayError::Start(StartError::TooFewTiles {
            tiles: 4,
            needed: 6,
        }))
    );
}

// spec: game-server/a-seat-can-follow-a-game
#[tokio::test]
async fn a_watcher_sees_the_other_seats_move() {
    let ruleset = all_a_ruleset();
    let world = all_a_world();
    let seated = world.seated(2).await;
    let mut stream = world
        .watch(seated.players[1].watch(&seated.game_id, 1))
        .await
        .unwrap();
    let first = next_view(&mut stream).await;
    assert_eq!(first.move_number, 0);
    assert_eq!(first.seat, 1);

    let answer = world.play(&seated, 0, &a_row(&ruleset, 3, 2)).await;
    assert_eq!(answer.refusal, None);

    let view = next_view(&mut stream).await;
    assert_eq!(view.move_number, 1);
    assert_eq!(view.to_move, 1);
    assert_eq!(view.seat, 1);
    assert_eq!(view.history, answer.view.unwrap().history);
    assert!(matches!(
        view.history[0].kind,
        Some(v1::move_record::Kind::Place(_))
    ));
    assert_eq!(view, world.view(&seated, 1).await);
}

// spec: game-server/a-seat-can-follow-a-game
#[tokio::test]
async fn the_stream_starts_with_the_present() {
    let world = all_a_world();
    let seated = world.seated(3).await;
    for seat in 0..3 {
        world.play(&seated, seat, &Move::Pass).await;
    }

    let mut stream = world
        .watch(seated.players[2].watch(&seated.game_id, 2))
        .await
        .unwrap();

    let first = next_view(&mut stream).await;
    assert_eq!(first.move_number, 3);
    assert_eq!(first.history.len(), 3);
    assert_eq!(first, world.view(&seated, 2).await);
}

// spec: game-server/a-seat-can-follow-a-game
#[tokio::test]
async fn the_stream_ends_with_the_game() {
    let world = all_a_world();
    let seated = world.seated(2).await;
    let mut stream = world
        .watch(seated.players[0].watch(&seated.game_id, 0))
        .await
        .unwrap();
    next_view(&mut stream).await;

    world.play(&seated, 1, &Move::Resign).await;

    let ended = next_view(&mut stream).await;
    assert_eq!(state(&ended), v1::GameState::Ended);
    assert_eq!(ended.result.unwrap().resigned, Some(1));
    let end = tokio::time::timeout(PATIENCE, stream.next()).await.unwrap();
    assert!(end.is_none(), "the stream goes on after the ended view");

    let mut late = world
        .watch(seated.players[1].watch(&seated.game_id, 1))
        .await
        .unwrap();
    assert_eq!(state(&next_view(&mut late).await), v1::GameState::Ended);
    let end = tokio::time::timeout(PATIENCE, late.next()).await.unwrap();
    assert!(end.is_none());
}

// spec: game-server/a-seat-can-follow-a-game
#[tokio::test]
async fn a_watcher_sees_a_seat_join_and_nothing_for_a_refused_move() {
    let world = all_a_world();
    let mut seated = world.waiting_for_one(2).await;
    let mut stream = world
        .watch(seated.players[0].watch(&seated.game_id, 0))
        .await
        .unwrap();
    let waiting = next_view(&mut stream).await;
    assert_eq!(state(&waiting), v1::GameState::Waiting);

    world.take_seat(&mut seated).await;

    let active = next_view(&mut stream).await;
    assert_eq!(state(&active), v1::GameState::Active);
    assert!(active.seats[1].joined);
    assert_eq!(active.seats[1].name, seated.players[1].name);
    assert_eq!(active.rack.len(), 3);

    let refused = world.play(&seated, 1, &Move::Pass).await;
    assert_eq!(reason(&refused), Some(Reason::NotYourTurn));
    world.set_handle(&seated, 1, b"no view shows this").await;
    let accepted = world.play(&seated, 0, &Move::Pass).await;
    assert_eq!(accepted.refusal, None);

    let next = next_view(&mut stream).await;
    assert_eq!(next.move_number, 1);
    assert_eq!(next, accepted.view.unwrap());
}

// spec: game-server/a-seat-can-follow-a-game
#[tokio::test]
async fn a_watcher_that_falls_behind_skips_to_the_newest_view() {
    let hub = Hub::new();
    let game = GameId([4; 16]);
    let other_game = GameId([5; 16]);
    assert_eq!(hub.watched_games(), 0);
    hub.signal(&game);

    let mut behind = hub.subscribe(game);
    let mut second = hub.subscribe(game);
    let mut elsewhere = hub.subscribe(other_game);
    assert_eq!(hub.watched_games(), 2);
    for _ in 0..100 {
        hub.signal(&game);
    }

    assert!(
        tokio::time::timeout(PATIENCE, behind.changed())
            .await
            .unwrap()
    );
    let still = |subscription: &mut Subscription| {
        let mut context = Context::from_waker(Waker::noop());
        pin!(subscription.changed()).poll(&mut context).is_pending()
    };
    assert!(still(&mut behind), "a hundred changes are one wake");
    assert!(still(&mut elsewhere), "another game was not signalled");
    hub.signal(&game);
    assert!(
        tokio::time::timeout(PATIENCE, behind.changed())
            .await
            .unwrap()
    );
    assert!(
        tokio::time::timeout(PATIENCE, second.changed())
            .await
            .unwrap()
    );

    drop(behind);
    assert_eq!(hub.watched_games(), 2);
    drop(second);
    assert_eq!(hub.watched_games(), 1);
    drop(elsewhere);
    assert_eq!(hub.watched_games(), 0);
}

// spec: game-server/a-seat-can-follow-a-game
#[tokio::test]
async fn a_stopping_server_sends_its_watchers_away() {
    let world = all_a_world();
    let seated = world.seated(2).await;
    let mut stream = world
        .watch(seated.players[0].watch(&seated.game_id, 0))
        .await
        .unwrap();
    next_view(&mut stream).await;

    world.service.close_watchers();

    let last = tokio::time::timeout(PATIENCE, stream.next())
        .await
        .unwrap()
        .unwrap();
    assert_eq!(last.unwrap_err().code(), Code::Unavailable);
    let end = tokio::time::timeout(PATIENCE, stream.next()).await.unwrap();
    assert!(end.is_none());
}

// spec: game-server/a-word-list-can-be-fetched-by-its-identity
#[tokio::test]
async fn the_pinned_list_is_fetched_and_checked() {
    let world = World::classic();
    let seated = world.seated(2).await;
    let pinned = world.view(&seated, 0).await.word_list.unwrap();

    let answer = world
        .service
        .get_word_list(Request::new(v1::GetWordListRequest {
            id: Some(pinned.clone()),
        }))
        .await
        .unwrap()
        .into_inner();

    let id = ListId::try_from(&pinned).unwrap();
    let list = WordList::from_bytes_pinned(&answer.file, &id).unwrap();
    assert_eq!(list.id(), id);
    assert_eq!(list, shipped_words());
    assert_eq!(referee::sha256(&answer.file), id.hash);
}

// spec: game-server/a-word-list-can-be-fetched-by-its-identity
#[tokio::test]
async fn an_unknown_list_is_not_found() {
    let world = all_a_world();
    let held = all_a_words().id();
    let ask = |id: Option<v1::WordListId>| {
        let service = world.service.clone();
        async move {
            service
                .get_word_list(Request::new(v1::GetWordListRequest { id }))
                .await
                .map(|answer| answer.into_inner().file)
        }
    };

    let other_hash = v1::WordListId {
        version: held.version,
        hash: vec![0xAB; 32],
    };
    assert_eq!(
        ask(Some(other_hash)).await.unwrap_err().code(),
        Code::NotFound
    );
    let other_version = v1::WordListId {
        version: held.version + 1,
        hash: held.hash.to_vec(),
    };
    assert_eq!(
        ask(Some(other_version)).await.unwrap_err().code(),
        Code::NotFound
    );
    let short_hash = v1::WordListId {
        version: held.version,
        hash: vec![0xAB; 5],
    };
    assert_eq!(
        ask(Some(short_hash)).await.unwrap_err().code(),
        Code::InvalidArgument
    );
    assert_eq!(ask(None).await.unwrap_err().code(), Code::InvalidArgument);
    assert_eq!(
        ask(Some(v1::WordListId::from(held))).await.unwrap(),
        all_a_words().as_bytes()
    );
}

// spec: game-server/the-server-referees-every-move
#[tokio::test]
async fn the_service_answers_with_the_status_codes_of_the_design() {
    let world = World::new(&all_a_ruleset(), library([all_a_words()]), 2);
    let seated = world.seated(2).await;
    let (game_id, player) = (&seated.game_id, &seated.players[0]);
    let stranger = Player::fresh();
    let mut unknown_game = game_id.clone();
    unknown_game[15] ^= 1;
    let short_signature = |mut signed: v1::SignedPayload| {
        signed.signature.truncate(10);
        signed
    };
    let unreadable = || v1::SignedPayload {
        payload: vec![0xFF; 4],
        signature: vec![0; 64],
    };

    let mut invalid = vec![
        world.create(1).await.err(),
        world.create(5).await.err(),
        world.join(unreadable()).await.err(),
        world.make_move(unreadable()).await.err(),
        world.sync(unreadable()).await.err(),
        world.watch(unreadable()).await.err(),
        world.set_knock_handle(unreadable()).await.err(),
        world
            .sync(short_signature(player.sync(game_id, 0)))
            .await
            .err(),
        world.sync(player.sync(&game_id[..9], 0)).await.err(),
        world
            .join(
                stranger
                    .clone()
                    .named(&[1; 257])
                    .join(game_id, &seated.join_secret),
            )
            .await
            .err(),
        world
            .join(stranger.join(game_id, &seated.join_secret[..8]))
            .await
            .err(),
        world
            .set_knock_handle(player.knock_handle(game_id, 0, &[1; 129]))
            .await
            .err(),
    ];
    let no_payload = world
        .service
        .sync_game(Request::new(v1::SyncGameRequest { signed: None }))
        .await
        .err();
    invalid.push(no_payload);
    for (at, status) in invalid.into_iter().enumerate() {
        assert_eq!(
            status.map(|status| status.code()),
            Some(Code::InvalidArgument),
            "case {at}"
        );
    }

    let not_found = [
        world.sync(player.sync(&unknown_game, 0)).await.err(),
        world.sync(player.sync(game_id, 3)).await.err(),
        world.watch(player.watch(&unknown_game, 0)).await.err(),
        world
            .make_move(player.make_move(&unknown_game, 0, 0, &Move::Pass))
            .await
            .err(),
        world
            .set_knock_handle(player.knock_handle(&unknown_game, 0, b"handle"))
            .await
            .err(),
        world
            .join(stranger.join(&unknown_game, &seated.join_secret))
            .await
            .err(),
    ];
    for (at, status) in not_found.into_iter().enumerate() {
        assert_eq!(
            status.map(|status| status.code()),
            Some(Code::NotFound),
            "case {at}"
        );
    }

    let unauthenticated = [
        world.sync(stranger.sync(game_id, 0)).await.err(),
        world.watch(seated.players[1].watch(game_id, 0)).await.err(),
        world
            .make_move(stranger.make_move(game_id, 0, 0, &Move::Pass))
            .await
            .err(),
        world
            .set_knock_handle(stranger.knock_handle(game_id, 0, b"handle"))
            .await
            .err(),
        world
            .join(stranger.signed(
                Call::SyncGame,
                &v1::JoinGameBody {
                    game_id: game_id.clone(),
                    join_secret: seated.join_secret.clone(),
                    public_key: stranger.public_key().to_vec(),
                    name: Vec::new(),
                },
            ))
            .await
            .err(),
    ];
    for (at, status) in unauthenticated.into_iter().enumerate() {
        assert_eq!(
            status.map(|status| status.code()),
            Some(Code::Unauthenticated),
            "case {at}"
        );
    }

    let mut wrong_secret = seated.join_secret.clone();
    wrong_secret[0] ^= 1;
    let denied = world.join(stranger.join(game_id, &wrong_secret)).await;
    assert_eq!(denied.unwrap_err().code(), Code::PermissionDenied);
    let full = world
        .join(stranger.join(game_id, &seated.join_secret))
        .await;
    assert_eq!(full.unwrap_err().code(), Code::FailedPrecondition);

    world.create(2).await.unwrap();
    let capped = world.create(2).await;
    assert_eq!(capped.unwrap_err().code(), Code::ResourceExhausted);

    let stored = world.stored(game_id);
    assert_eq!(stored.record.seats.len(), 2);
    assert!(stored.record.moves.is_empty());
    assert!(
        stored
            .record
            .seats
            .iter()
            .all(|seat| seat.knock_handle.is_empty())
    );
    let refused = world.play(&seated, 1, &Move::Pass).await;
    assert_eq!(reason(&refused), Some(Reason::NotYourTurn));
}

// spec: game-server/the-server-referees-every-move
#[test]
fn every_refusal_of_the_referee_has_its_status_code() {
    let list = all_a_words().id();
    let cases = [
        (
            RefereeError::PlayerCount { players: 9 },
            Code::InvalidArgument,
        ),
        (RefereeError::NoPayload, Code::InvalidArgument),
        (
            RefereeError::SignatureLength { length: 1 },
            Code::InvalidArgument,
        ),
        (RefereeError::KeyLength { length: 1 }, Code::InvalidArgument),
        (
            RefereeError::GameIdLength { length: 1 },
            Code::InvalidArgument,
        ),
        (
            RefereeError::JoinSecretLength { length: 1 },
            Code::InvalidArgument,
        ),
        (
            RefereeError::NameTooLong {
                length: 257,
                limit: 256,
            },
            Code::InvalidArgument,
        ),
        (
            RefereeError::HandleTooLong {
                length: 129,
                limit: 128,
            },
            Code::InvalidArgument,
        ),
        (
            RefereeError::UnreadableBody { call: "SyncGame" },
            Code::InvalidArgument,
        ),
        (RefereeError::NoSuchGame, Code::NotFound),
        (RefereeError::NoSuchSeat { seat: 3 }, Code::NotFound),
        (RefereeError::BadSignature, Code::Unauthenticated),
        (RefereeError::WrongJoinSecret, Code::PermissionDenied),
        (RefereeError::GameFull, Code::FailedPrecondition),
        (RefereeError::RulesetGone, Code::FailedPrecondition),
        (
            RefereeError::WordListGone { id: list },
            Code::FailedPrecondition,
        ),
        (
            RefereeError::GameCapReached { limit: 2 },
            Code::ResourceExhausted,
        ),
        (RefereeError::StoredMove { number: 0 }, Code::Internal),
        (
            RefereeError::Unplayable(ReplayError::Move {
                index: 0,
                error: MoveError::NotInRack {
                    tile: Tile::Letter('Q'),
                },
            }),
            Code::Internal,
        ),
        (
            RefereeError::Convert(ConvertError::NumberTooLarge { field: "row" }),
            Code::Internal,
        ),
    ];

    for (error, code) in cases {
        let status = status_for(&error);
        assert_eq!(status.code(), code, "{error:?}");
        if code == Code::Internal {
            assert!(!status.message().contains('Q'), "{}", status.message());
        } else {
            assert_eq!(status.message(), error.to_string());
        }
    }
}

// spec: game-server/the-server-referees-every-move
#[tokio::test]
async fn two_requests_cannot_both_append_the_same_move() {
    let world = all_a_world();
    let seated = world.seated(2).await;
    let (game_id, player) = (&seated.game_id, &seated.players[0]);
    let pass = player.make_move(game_id, 0, 0, &Move::Pass);
    let exchange = player.make_move(game_id, 0, 0, &Move::Exchange(vec![Tile::Letter('A')]));

    let (one, other) = tokio::join!(world.make_move(pass), world.make_move(exchange));

    let answers = [one.unwrap(), other.unwrap()];
    let refusals: Vec<Option<Reason>> = answers.iter().map(reason).collect();
    assert!(
        refusals == [None, Some(Reason::Stale)] || refusals == [Some(Reason::Stale), None],
        "{refusals:?}"
    );
    assert_eq!(world.stored(game_id).record.moves.len(), 1);
    for answer in answers {
        assert_eq!(answer.view.unwrap().move_number, 1);
    }

    let store = world.store();
    let id = GameId(game_id.as_slice().try_into().unwrap());
    let twice = store.change_game(&id, |stored| {
        let stored = stored.unwrap();
        let change = Change::AppendMove {
            number: 0,
            seat: 1,
            message: wire_move(&Move::Pass).encode_to_vec(),
        };
        (Some(change), stored.record.moves.len())
    });
    assert!(twice.is_err(), "move 0 was stored a second time");
    assert_eq!(world.stored(game_id).record.moves.len(), 1);
    let unknown = store
        .change_game(&GameId([0; 16]), |stored| (None, stored.is_none()))
        .unwrap();
    assert!(unknown);
}

// spec: game-server/a-seat-sees-its-own-rack-and-never-anothers
#[test]
fn a_blank_is_shown_with_the_letter_it_stands_for() {
    let ruleset = small_ruleset(7, &[('A', 10, 1)], 30, 3);
    let seed = seed_where(&ruleset, 2, |game| {
        let rack = game.rack(0).unwrap();
        rack.contains(&Tile::Blank) && rack.contains(&Tile::Letter('A'))
    });
    let mut desk = Desk::seated(&ruleset, library([all_a_words()]), 2, seed);
    let mv = Move::Place(vec![letter(3, 3, 'A'), blank(3, 4, 'A')]);

    let view = desk.accept(0, &mv);

    assert_eq!(view.seats[0].score, 1);
    let placed: Vec<(u32, &str, bool)> = view
        .board
        .iter()
        .map(|placed| (placed.col, placed.letter.as_str(), placed.blank))
        .collect();
    assert_eq!(placed, [(3, "A", false), (4, "A", true)]);
    assert_eq!(
        desk.game().board().get(Cell::new(3, 4)),
        Some(PlacedTile::Blank('A'))
    );
}
