mod support;

use prost::Message;
use support::desk::Desk;
use support::{
    Player, a_row, across_the_centre, all_a_ruleset, all_a_words, blank, classic, index, letter,
    library, reason, seed_where, shipped_words, small_ruleset, state, wire_tiles, words,
};
use vyrds_proto::v1;
use vyrds_proto::v1::MoveRefusalReason as Reason;
use vyrds_referee::{self as referee, Change, GameId, OpeningBytes, refusal_for};
use vyrds_rules::{Cell, Game, Move, MoveError, PlacedTile, PlacementError, Seed, Tile, evaluate};

fn all_a_desk(players: u32) -> Desk {
    Desk::seated(&all_a_ruleset(), library([all_a_words()]), players, [5; 32])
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
