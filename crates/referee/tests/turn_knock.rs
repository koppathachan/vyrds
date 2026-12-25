mod support;

use prost::Message;
use support::desk::Desk;
use support::{Player, all_a_ruleset, all_a_words, holds, library};
use vyrds_referee::Change;
use vyrds_rules::Move;

fn desk(players: u32) -> Desk {
    Desk::seated(&all_a_ruleset(), library([all_a_words()]), players, [6; 32])
}

// spec: turn-knock/a-seat-may-register-a-knock-handle
#[test]
fn a_handle_is_in_no_view_and_changes_no_view() {
    let mut desk = desk(2);
    let before = [desk.view(0), desk.view(1)];
    let handle = b"a handle that no seat is shown";

    let signed = desk.players[1].knock_handle(&desk.game_id(), 1, handle);
    let decision = desk.set_handle_signed(&signed).unwrap();

    assert_eq!(
        decision.change,
        Some(Change::SetKnockHandle {
            seat: 1,
            handle: handle.to_vec()
        })
    );
    assert!(!decision.change.unwrap().shows_in_views());
    assert_eq!(decision.knock, None);
    assert_eq!(decision.answer.encode_to_vec(), Vec::<u8>::new());
    assert_eq!([desk.view(0), desk.view(1)], before);
    for seat in [0, 1] {
        assert!(!holds(&desk.sync(seat).encode_to_vec(), handle));
    }
    let after_move = desk.play(0, &Move::Pass);
    assert!(!holds(&after_move.answer.encode_to_vec(), handle));
    assert_eq!(after_move.knock.unwrap().handle, handle);
}

// spec: turn-knock/the-server-knocks-when-a-seats-turn-begins
#[test]
fn the_referee_names_the_handle_and_the_move_number_and_nothing_else() {
    let mut desk = desk(3);
    desk.set_handle(1, b"handle of seat 1");

    let decision = desk.play(0, &Move::Pass);
    let knock = decision.knock.unwrap();
    assert_eq!(knock.handle, b"handle of seat 1");
    assert_eq!(knock.move_number, 1);
    assert_eq!(
        format!("{knock:?}"),
        "Knock { handle_bytes: 16, move_number: 1 }"
    );

    let to_a_seat_without_a_handle = desk.play(1, &Move::Pass);
    assert!(to_a_seat_without_a_handle.change.is_some());
    assert_eq!(to_a_seat_without_a_handle.knock, None);
    let retry = desk.play_numbered(1, 1, &Move::Pass);
    assert_eq!(retry.answer.refusal, None);
    assert_eq!(retry.knock, None);
}

// spec: turn-knock/the-server-knocks-when-a-seats-turn-begins
#[test]
fn a_join_that_does_not_fill_the_game_knocks_no_one() {
    let mut desk = Desk::open(&all_a_ruleset(), library([all_a_words()]), 3, [6; 32]);
    desk.join(&Player::numbered(1)).unwrap();
    desk.set_handle(0, b"handle of seat 0");

    let second = desk.join(&Player::numbered(2)).unwrap();
    assert!(second.change.is_some());
    assert_eq!(second.knock, None);

    let third = desk.join(&Player::numbered(3)).unwrap();
    let knock = third.knock.unwrap();
    assert_eq!(knock.handle, b"handle of seat 0");
    assert_eq!(knock.move_number, 0);
}
