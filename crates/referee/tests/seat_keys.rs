mod support;

use support::desk::{DESK_JOIN_SECRET, Desk};
use support::{Player, all_a_ruleset, all_a_words, library};
use vyrds_proto::signing::Call;
use vyrds_proto::v1;
use vyrds_referee::RefereeError;

fn desk(players: u32) -> Desk {
    Desk::seated(&all_a_ruleset(), library([all_a_words()]), players, [3; 32])
}

// spec: seat-keys/the-server-has-no-accounts
#[test]
fn a_name_is_stored_as_it_came() {
    let mut desk = Desk::open(&all_a_ruleset(), library([all_a_words()]), 3, [3; 32]);
    let name = [0x9F, 0x02, 0xC4];

    desk.join(&Player::numbered(1).named(&name)).unwrap();
    desk.join(&Player::numbered(2).named(&[])).unwrap();
    desk.join(&Player::numbered(3)).unwrap();

    assert_eq!(desk.stored.record.seats[0].name, name);
    for seat in [1, 2] {
        let view = desk.view(seat);
        assert_eq!(view.seats[0].name, name, "seat {seat}");
        assert!(view.seats[0].joined);
        assert_eq!(view.seats[1].name, Vec::<u8>::new());
    }
}

// spec: seat-keys/every-seat-request-is-signed-by-the-seats-key
#[test]
fn a_request_signed_by_the_seat_is_served() {
    let desk = desk(2);

    let answer = desk
        .sync_signed(&desk.players[1].sync(&desk.game_id(), 1))
        .unwrap();

    let view = answer.view.unwrap();
    assert_eq!(view.seat, 1);
    assert_eq!(view.rack, support::wire_tiles(desk.game().rack(1).unwrap()));
}

// spec: seat-keys/every-seat-request-is-signed-by-the-seats-key
#[test]
fn a_seat_that_is_not_taken_yet_is_refused() {
    let mut desk = Desk::open(&all_a_ruleset(), library([all_a_words()]), 2, [3; 32]);
    let first = Player::numbered(1);
    desk.join(&first).unwrap();

    let error = desk
        .sync_signed(&first.sync(&desk.game_id(), 1))
        .unwrap_err();

    assert_eq!(error, RefereeError::NoSuchSeat { seat: 1 });
}

// spec: seat-keys/joining-proves-the-key
#[test]
fn a_join_signed_by_its_own_key_is_accepted() {
    let mut desk = Desk::open(&all_a_ruleset(), library([all_a_words()]), 2, [3; 32]);
    let joiner = Player::fresh();

    let decision = desk.join(&joiner).unwrap();

    let view = decision.answer.view.unwrap();
    assert_eq!(view.seat, 0);
    assert_eq!(desk.stored.record.seats[0].public_key, joiner.public_key());
    let later = desk.sync_signed(&joiner.sync(&desk.game_id(), 0)).unwrap();
    assert_eq!(later.view.unwrap().seat, 0);
}

// spec: seat-keys/joining-proves-the-key
#[test]
fn key_bytes_that_are_no_key_are_refused() {
    let mut desk = Desk::open(&all_a_ruleset(), library([all_a_words()]), 2, [3; 32]);
    let player = Player::numbered(1);

    for bytes in [[0u8; 32], [0xFF; 32], [2; 32]] {
        let body = v1::JoinGameBody {
            game_id: desk.game_id(),
            join_secret: DESK_JOIN_SECRET.to_vec(),
            public_key: bytes.to_vec(),
            name: Vec::new(),
        };
        let error = desk
            .join_signed(&player, &player.signed(Call::JoinGame, &body))
            .unwrap_err();
        assert_eq!(error, RefereeError::BadSignature, "{bytes:?}");
    }
    assert!(desk.stored.record.seats.is_empty());
}
