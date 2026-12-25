mod support;

use prost::Message;
use support::desk::Desk;
use support::world::World;
use support::{Player, a_row, all_a_ruleset, all_a_words, holds, library, reason, work_folder};
use tonic::Code;
use vyrds_proto::v1;
use vyrds_proto::v1::MoveRefusalReason as Reason;
use vyrds_rules::{Move, Tile};
use vyrds_server::Settings;
use vyrds_server::knock::{GrpcKnock, KnockError};
use vyrds_server::referee::{self, Change, RefereeError};
use vyrds_server::service::status_for;

fn world() -> World {
    World::new(&all_a_ruleset(), library([all_a_words()]), 100)
}

fn desk(players: u32) -> Desk {
    Desk::seated(&all_a_ruleset(), library([all_a_words()]), players, [6; 32])
}

// spec: turn-knock/a-seat-may-register-a-knock-handle
#[tokio::test]
async fn a_handle_is_stored_and_replaced() {
    let world = world();
    let seated = world.seated(2).await;
    world.set_handle(&seated, 1, b"the first handle").await;
    assert_eq!(
        world.stored(&seated.game_id).record.seats[1].knock_handle,
        b"the first handle"
    );

    world.set_handle(&seated, 1, b"the second handle").await;
    let answer = world.play(&seated, 0, &Move::Pass).await;

    assert_eq!(answer.refusal, None);
    assert_eq!(world.knocks_so_far().await, [b"the second handle"]);
    let stored = world.stored(&seated.game_id);
    assert_eq!(stored.record.seats[1].knock_handle, b"the second handle");
    assert!(stored.record.seats[0].knock_handle.is_empty());
}

// spec: turn-knock/a-seat-may-register-a-knock-handle
#[tokio::test]
async fn a_handle_is_cleared() {
    let world = world();
    let seated = world.seated(2).await;
    world.set_handle(&seated, 1, b"a handle").await;

    world.set_handle(&seated, 1, b"").await;
    let answer = world.play(&seated, 0, &Move::Pass).await;

    assert_eq!(answer.refusal, None);
    assert_eq!(world.knocks_so_far().await, Vec::<Vec<u8>>::new());
    assert!(
        world.stored(&seated.game_id).record.seats[1]
            .knock_handle
            .is_empty()
    );
}

// spec: turn-knock/a-seat-may-register-a-knock-handle
#[tokio::test]
async fn a_long_handle_is_refused() {
    let world = world();
    let seated = world.seated(2).await;
    let (game_id, player) = (&seated.game_id, &seated.players[0]);

    let status = world
        .set_knock_handle(player.knock_handle(game_id, 0, &[7; 129]))
        .await
        .unwrap_err();

    assert_eq!(status.code(), Code::InvalidArgument);
    assert!(
        world.stored(game_id).record.seats[0]
            .knock_handle
            .is_empty()
    );
    let error = referee::read_seat_request::<v1::SetKnockHandleBody>(Some(
        &player.knock_handle(game_id, 0, &[7; 129]),
    ))
    .err()
    .unwrap();
    assert_eq!(
        error,
        RefereeError::HandleTooLong {
            length: 129,
            limit: 128
        }
    );
    assert_eq!(status_for(&error).code(), Code::InvalidArgument);

    world
        .set_knock_handle(player.knock_handle(game_id, 0, &[7; 128]))
        .await
        .unwrap();
    assert_eq!(world.stored(game_id).record.seats[0].knock_handle, [7; 128]);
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
#[tokio::test]
async fn a_move_knocks_the_next_seat() {
    let world = world();
    let seated = world.seated(3).await;
    world.set_handle(&seated, 0, b"handle of seat 0").await;
    world.set_handle(&seated, 1, b"handle of seat 1").await;
    world.set_handle(&seated, 2, b"handle of seat 2").await;

    let answer = world.play(&seated, 0, &a_row(&all_a_ruleset(), 3, 2)).await;

    assert_eq!(answer.refusal, None);
    assert_eq!(world.knocks_so_far().await, [b"handle of seat 1"]);

    world
        .play(&seated, 1, &Move::Exchange(vec![Tile::Letter('A')]))
        .await;
    world.play(&seated, 2, &Move::Pass).await;
    assert_eq!(
        world.knocks_so_far().await,
        [b"handle of seat 2", b"handle of seat 0"]
    );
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
#[tokio::test]
async fn the_start_of_the_game_knocks_seat_0() {
    let world = world();
    let mut seated = world.waiting_for_one(3).await;
    world.set_handle(&seated, 0, b"handle of seat 0").await;
    world.set_handle(&seated, 1, b"handle of seat 1").await;
    assert_eq!(world.knocks_so_far().await, Vec::<Vec<u8>>::new());

    world.take_seat(&mut seated).await;

    assert_eq!(world.knocks_so_far().await, [b"handle of seat 0"]);
    let again = world
        .join(seated.players[2].join(&seated.game_id, &seated.join_secret))
        .await
        .unwrap();
    assert_eq!(again.view.unwrap().seat, 2);
    assert_eq!(world.knocks_so_far().await, Vec::<Vec<u8>>::new());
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

// spec: turn-knock/the-server-knocks-when-a-seats-turn-begins
#[tokio::test]
async fn a_refused_move_knocks_no_one() {
    let world = world();
    let seated = world.seated(2).await;
    world.set_handle(&seated, 0, b"handle of seat 0").await;
    world.set_handle(&seated, 1, b"handle of seat 1").await;

    let refused = world.play(&seated, 0, &a_row(&all_a_ruleset(), 0, 2)).await;
    let out_of_turn = world.play(&seated, 1, &Move::Pass).await;
    let stale = world
        .make_move(seated.players[0].make_move(&seated.game_id, 0, 5, &Move::Pass))
        .await
        .unwrap();

    assert_eq!(reason(&refused), Some(Reason::MissesCentre));
    assert_eq!(reason(&out_of_turn), Some(Reason::NotYourTurn));
    assert_eq!(reason(&stale), Some(Reason::Stale));
    assert_eq!(world.knocks_so_far().await, Vec::<Vec<u8>>::new());
    assert!(world.stored(&seated.game_id).record.moves.is_empty());
}

// spec: turn-knock/the-server-knocks-when-a-seats-turn-begins
#[tokio::test]
async fn the_end_of_the_game_knocks_no_one() {
    let world = world();
    let resigned = world.seated(2).await;
    let passed_out = world.seated(2).await;
    for seated in [&resigned, &passed_out] {
        world.set_handle(seated, 0, b"handle of seat 0").await;
        world.set_handle(seated, 1, b"handle of seat 1").await;
    }

    let answer = world.play(&resigned, 0, &Move::Resign).await;

    assert_eq!(answer.refusal, None);
    assert!(answer.view.unwrap().result.is_some());
    assert_eq!(world.knocks_so_far().await, Vec::<Vec<u8>>::new());

    for seat in [0, 1, 0] {
        world.play(&passed_out, seat, &Move::Pass).await;
    }
    assert_eq!(
        world.knocks_so_far().await,
        [
            b"handle of seat 1",
            b"handle of seat 0",
            b"handle of seat 1"
        ]
    );
    let last = world.play(&passed_out, 1, &Move::Pass).await;
    assert!(last.view.unwrap().result.is_some());
    assert_eq!(world.knocks_so_far().await, Vec::<Vec<u8>>::new());
}

// spec: turn-knock/the-server-knocks-when-a-seats-turn-begins
#[tokio::test]
async fn a_failing_knock_does_not_undo_a_move() {
    let world = World::with_failing_knocks(&all_a_ruleset(), library([all_a_words()]));
    let seated = world.seated(2).await;
    world.set_handle(&seated, 1, b"handle of seat 1").await;

    let answer = world.play(&seated, 0, &Move::Pass).await;

    assert_eq!(answer.refusal, None);
    assert_eq!(answer.view.unwrap().move_number, 1);
    assert_eq!(world.knocks.next().await, b"handle of seat 1");
    assert_eq!(world.stored(&seated.game_id).record.moves.len(), 1);
    let next = world.play(&seated, 1, &Move::Pass).await;
    assert_eq!(next.refusal, None);
    assert_eq!(world.knocks_so_far().await, Vec::<Vec<u8>>::new());
}

// spec: turn-knock/the-knock-target-is-a-configured-call
#[tokio::test]
async fn no_target_no_call() {
    let folder = work_folder();
    let text = "
        listen = \"127.0.0.1:0\"
        data_dir = \"data\"
        ruleset = \"ruleset.json\"
        word_lists = [\"words.vwl\"]
        [tls]
        certificate = \"cert.pem\"
        private_key = \"key.pem\"
    ";
    let settings = Settings::parse(text, &folder.path().join("settings.toml")).unwrap();
    assert_eq!(settings.knock, None);

    let silent = World::without_a_knock_target(&all_a_ruleset(), library([all_a_words()]));
    let seated = silent.seated(2).await;
    silent.set_handle(&seated, 1, b"handle of seat 1").await;

    let answer = silent.play(&seated, 0, &Move::Pass).await;

    assert_eq!(answer.refusal, None);
    assert_eq!(answer.view.unwrap().to_move, 1);
}

// spec: turn-knock/the-knock-target-is-a-configured-call
#[tokio::test]
async fn a_knock_address_that_is_no_web_address_is_refused() {
    for address in ["ftp://knock.example.invalid", "knock.example.invalid:1", ""] {
        let error = GrpcKnock::new(address, None).unwrap_err();
        assert!(
            matches!(&error, KnockError::Address { address: named } if named == address),
            "{address}: {error}"
        );
    }
}
