mod support;

use support::host::{GAME_ID, Host, JOIN_SECRET};
use support::{
    a_row, all_a_ruleset, all_a_words, classic, letter, library, replay_outside, seed_where,
    shipped_words, small_ruleset, wire_move, wire_tiles, words,
};
use vyrds_lexicon::ListId;
use vyrds_proto::v1;
use vyrds_proto::v1::MoveRefusalReason as Reason;
use vyrds_referee::{
    Change, GameId, GameRecord, OpeningBytes, RefereeError, SeatRecord, StoredGame, StoredMove,
    open,
};
use vyrds_rules::{Game, Move, Ruleset, Seed};

/// Ten tiles that are all `A` on a 7×7 board, racks of three: after the
/// two racks the bag holds four tiles, so a game is over in a few moves.
fn ten_a_ruleset() -> Ruleset {
    small_ruleset(7, &[('A', 10, 1)], 0, 3)
}

/// A whole game on [`ten_a_ruleset`]: seat 1 puts down its last tile when
/// the bag is empty.
fn whole_game() -> Vec<(usize, Move)> {
    let place = |cells: &[(usize, usize)]| {
        Move::Place(
            cells
                .iter()
                .map(|(row, col)| letter(*row, *col, 'A'))
                .collect(),
        )
    };
    vec![
        (0, place(&[(3, 2), (3, 3), (3, 4)])),
        (1, Move::Pass),
        (0, place(&[(2, 2), (4, 2)])),
        (1, place(&[(2, 4), (4, 4)])),
        (0, place(&[(2, 3)])),
        (1, place(&[(4, 3)])),
    ]
}

// spec: game-referee/a-host-judges-a-whole-game-in-process
#[test]
fn a_game_is_played_to_its_end_with_no_server() {
    let ruleset = ten_a_ruleset();
    let mut host = Host::with_two_seats(&ruleset, all_a_words(), [4; 32]);
    assert_eq!(host.changes_stored, 2, "each seat taken is one change");
    assert_eq!(host.view(0).state, i32::from(v1::GameState::Active));
    let script = whole_game();

    let mut last = None;
    for (number, (seat, mv)) in script.iter().enumerate() {
        let decision = host.play(*seat, mv);

        assert_eq!(decision.answer.refusal, None, "move {number}");
        let Some(Change::AppendMove {
            number: stored_as,
            seat: stored_seat,
            message,
        }) = &decision.change
        else {
            panic!("move {number} is not one move to store");
        };
        assert_eq!((*stored_as, *stored_seat), (number, *seat));
        assert_eq!(*message, prost::Message::encode_to_vec(&wire_move(mv)));
        assert_eq!(host.moves(), number + 1);
        assert_eq!(host.changes_stored, 2 + number + 1);
        assert_eq!(decision.knock, None, "no seat set a handle");
        last = decision.answer.view;
    }

    let last = last.unwrap();
    assert_eq!(last.state, i32::from(v1::GameState::Ended));
    assert_eq!(last.move_number, 6);
    assert_eq!(last.bag_count, 0);
    assert_eq!(last.board.len(), 9);
    assert!(last.rack.is_empty(), "seat 1 went out");
    let outside = replay_outside(&host.stored, &host.library);
    let result = outside.result().expect("the rules say the game is over");
    assert_eq!(result.went_out, Some(1));
    assert_eq!(result.winners, [0]);
    assert_eq!(last.result, Some(v1::GameResult::try_from(result).unwrap()));
    let scores: Vec<i32> = last.seats.iter().map(|seat| seat.score).collect();
    assert_eq!(scores, outside.scores());
    assert_eq!(result.final_scores, [10, 10]);
    for seat in [0, 1] {
        let view = host.view(seat);
        assert_eq!(view.state, last.state);
        assert_eq!(view.result, last.result);
        assert_eq!(view.board, last.board);
    }
    assert_eq!(host.view(0).rack.len(), 1);
}

// spec: game-referee/a-host-judges-a-whole-game-in-process
#[test]
fn a_refused_move_gives_nothing_to_store() {
    let ruleset = all_a_ruleset();
    let mut host = Host::with_two_seats(&ruleset, words(1, &["AA"]), [4; 32]);
    let before = host.stored.clone();
    let view_before = host.view(0);

    let decision = host.play(0, &a_row(&ruleset, 3, 3));

    assert_eq!(decision.change, None);
    assert_eq!(decision.knock, None);
    assert_eq!(decision.answer.view, Some(view_before));
    let refusal = decision.answer.refusal.unwrap();
    assert_eq!(refusal.reason, i32::from(Reason::NotAWord));
    assert_eq!(refusal.word, "AAA");
    assert_eq!(host.stored, before);
    assert_eq!(host.changes_stored, 2);
}

// spec: game-referee/a-host-judges-a-whole-game-in-process
#[test]
fn a_seat_sees_its_own_rack_only() {
    let ruleset = classic();
    let seed = seed_where(&ruleset, 2, |game| game.rack(0) != game.rack(1));
    let mut host = Host::with_two_seats(&ruleset, shipped_words(), seed);
    let dealt = Game::new(ruleset, 2, Seed(seed)).unwrap();
    let given = dealt.rack(0).unwrap()[..2].to_vec();
    host.play(0, &Move::Exchange(given));
    let game = replay_outside(&host.stored, &host.library);

    let views = [0, 1].map(|seat| host.view(seat));

    for seat in [0, 1] {
        assert_eq!(views[seat].seat, u32::try_from(seat).unwrap());
        assert_eq!(views[seat].rack, wire_tiles(game.rack(seat).unwrap()));
        assert_eq!(views[seat].rack.len(), 7);
    }
    assert_ne!(views[0].rack, views[1].rack);
    let (one, other) = (&views[0], &views[1]);
    assert_eq!(one.board, other.board);
    assert_eq!(one.seats, other.seats);
    assert_eq!(one.to_move, other.to_move);
    assert_eq!(one.to_move, 1);
    assert_eq!(one.move_number, other.move_number);
    assert_eq!(one.bag_count, other.bag_count);
    assert_eq!(one.history, other.history);
    assert_eq!(one.state, other.state);
    let mut without_what_differs = one.clone();
    without_what_differs.seat = other.seat;
    without_what_differs.rack = other.rack.clone();
    assert_eq!(&without_what_differs, other);
}

/// What a host writes down of a game, as plain bytes and numbers: the
/// record field by field, and the bytes of the ruleset.
struct Kept {
    id: [u8; 16],
    players: usize,
    seed: [u8; 32],
    join_secret_hash: [u8; 32],
    ruleset_hash: [u8; 32],
    word_list: (u32, [u8; 32]),
    seats: Vec<([u8; 32], Vec<u8>, Vec<u8>)>,
    moves: Vec<(usize, Vec<u8>)>,
    ruleset: Vec<u8>,
}

impl Kept {
    fn of(stored: &StoredGame) -> Kept {
        let record = &stored.record;
        Kept {
            id: record.id.0,
            players: record.players,
            seed: record.seed.0,
            join_secret_hash: record.join_secret_hash,
            ruleset_hash: record.ruleset_hash,
            word_list: (record.word_list.version, record.word_list.hash),
            seats: record
                .seats
                .iter()
                .map(|seat| {
                    (
                        seat.public_key,
                        seat.name.clone(),
                        seat.knock_handle.clone(),
                    )
                })
                .collect(),
            moves: record
                .moves
                .iter()
                .map(|stored| (stored.seat, stored.message.clone()))
                .collect(),
            ruleset: stored.ruleset.clone(),
        }
    }

    fn stored_game(self) -> StoredGame {
        StoredGame {
            record: GameRecord {
                id: GameId(self.id),
                players: self.players,
                seed: Seed(self.seed),
                join_secret_hash: self.join_secret_hash,
                ruleset_hash: self.ruleset_hash,
                word_list: ListId {
                    version: self.word_list.0,
                    hash: self.word_list.1,
                },
                seats: self
                    .seats
                    .into_iter()
                    .map(|(public_key, name, knock_handle)| SeatRecord {
                        public_key,
                        name,
                        knock_handle,
                    })
                    .collect(),
                moves: self
                    .moves
                    .into_iter()
                    .map(|(seat, message)| StoredMove { seat, message })
                    .collect(),
            },
            ruleset: self.ruleset,
        }
    }
}

// spec: game-referee/a-host-judges-a-whole-game-in-process
#[test]
fn a_stored_game_goes_on_after_a_restart() {
    let script = whole_game();
    let (played, to_come) = script.split_at(3);
    let mut host = Host::with_two_seats(&ten_a_ruleset(), all_a_words(), [4; 32]);
    for (seat, mv) in played {
        assert_eq!(host.play(*seat, mv).answer.refusal, None);
    }

    let kept = Kept::of(&host.stored);
    let mut restarted = Host {
        library: library([all_a_words()]),
        stored: kept.stored_game(),
        seat_keys: host.seat_keys.clone(),
        changes_stored: 0,
    };

    assert_eq!(restarted.stored, host.stored);
    for seat in [0, 1] {
        assert_eq!(restarted.view(seat), host.view(seat), "seat {seat}");
    }
    let refused = Move::Place(vec![letter(0, 0, 'A')]);
    assert_eq!(
        restarted.judge(1, 1, &refused).unwrap(),
        host.judge(1, 1, &refused).unwrap()
    );
    for (seat, mv) in to_come {
        let after_restart = restarted.play(*seat, mv);
        let never_dropped = host.play(*seat, mv);
        assert_eq!(after_restart, never_dropped);
        assert_eq!(after_restart.answer.refusal, None);
        assert!(after_restart.change.is_some());
    }
    assert_eq!(restarted.stored, host.stored);
    assert_eq!(
        restarted.view(0).state,
        i32::from(v1::GameState::Ended),
        "the restarted host judged the game to its end"
    );
}

// spec: game-referee/a-host-judges-a-whole-game-in-process
#[test]
fn a_request_signed_with_another_seats_key_is_not_served() {
    let mut host = Host::with_two_seats(&all_a_ruleset(), all_a_words(), [4; 32]);
    let before = host.stored.clone();

    let answer = host.judge(0, 1, &Move::Pass);

    assert_eq!(answer.unwrap_err(), RefereeError::BadSignature);
    assert_eq!(host.stored, before);
    assert_eq!(host.moves(), 0);
    let own_key = host.play(0, &Move::Pass);
    assert_eq!(own_key.answer.refusal, None);
    assert_eq!(host.moves(), 1);
}

// spec: game-referee/a-host-judges-a-whole-game-in-process
#[test]
fn a_host_with_no_cap_opens_a_game_however_many_it_stores() {
    let drawn = OpeningBytes {
        game_id: GAME_ID,
        join_secret: JOIN_SECRET,
        seed: [4; 32],
    };
    let list = all_a_words().id();

    for stored_games in [0, 1, 1_000_000, u64::MAX - 1] {
        let opened = open(2, stored_games, u64::MAX, &drawn, [9; 32], list).unwrap();
        assert_eq!(opened.record.id, GameId(GAME_ID));
        assert!(opened.record.seats.is_empty());
    }
}
