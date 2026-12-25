mod support;

use std::collections::{BTreeMap, BTreeSet};

use prost::Message;
use rusqlite::Connection;
use rusqlite::types::Value;
use support::database::{rows_of, schema};
use support::desk::{DESK_JOIN_SECRET, Desk};
use support::world::World;
use support::{Player, all_a_ruleset, all_a_words, holds, library, work_folder};
use tonic::Code;
use vyrds_proto::signing::Call;
use vyrds_proto::v1;
use vyrds_rules::{Move, Tile};
use vyrds_server::referee::{self, RefereeError};
use vyrds_server::service::status_for;
use vyrds_server::store::{FILE_NAME, Store};

fn desk(players: u32) -> Desk {
    Desk::seated(&all_a_ruleset(), library([all_a_words()]), players, [3; 32])
}

fn code(error: &RefereeError) -> Code {
    status_for(error).code()
}

// spec: seat-keys/the-server-has-no-accounts
#[test]
fn the_database_has_no_place_for_a_person() {
    let folder = work_folder();
    drop(Store::open(folder.path()).unwrap());
    let database = Connection::open(folder.path().join(FILE_NAME)).unwrap();

    let schema = schema(&database);

    let columns = |names: &[(&str, &str)]| -> Vec<(String, String)> {
        names
            .iter()
            .map(|(name, kind)| ((*name).to_owned(), (*kind).to_owned()))
            .collect()
    };
    let expected: BTreeMap<String, Vec<(String, String)>> = [
        ("meta", columns(&[("key", "TEXT"), ("value", "INTEGER")])),
        (
            "rulesets",
            columns(&[("hash", "BLOB"), ("message", "BLOB")]),
        ),
        (
            "games",
            columns(&[
                ("id", "BLOB"),
                ("players", "INTEGER"),
                ("seed", "BLOB"),
                ("join_secret_hash", "BLOB"),
                ("ruleset_hash", "BLOB"),
                ("word_list", "TEXT"),
            ]),
        ),
        (
            "seats",
            columns(&[
                ("game_id", "BLOB"),
                ("seat", "INTEGER"),
                ("public_key", "BLOB"),
                ("name", "BLOB"),
                ("knock_handle", "BLOB"),
            ]),
        ),
        (
            "moves",
            columns(&[
                ("game_id", "BLOB"),
                ("number", "INTEGER"),
                ("seat", "INTEGER"),
                ("message", "BLOB"),
            ]),
        ),
    ]
    .into_iter()
    .map(|(table, columns)| (table.to_owned(), columns))
    .collect();
    assert_eq!(schema, expected);

    let personal: BTreeSet<&str> = [
        "user",
        "users",
        "account",
        "accounts",
        "person",
        "owner",
        "device",
        "devices",
        "phone",
        "email",
        "address",
        "addr",
        "ip",
        "host",
        "peer",
        "time",
        "timestamp",
        "date",
        "day",
        "created",
        "updated",
        "joined",
        "started",
        "ended",
        "at",
        "when",
        "seen",
        "clock",
    ]
    .into();
    for (table, columns) in &schema {
        for word in table
            .split('_')
            .chain(columns.iter().flat_map(|(name, _)| name.split('_')))
        {
            assert!(!personal.contains(word), "{table} has a place for {word}");
        }
    }
}

// spec: seat-keys/the-server-has-no-accounts
#[tokio::test]
async fn two_games_of_one_person_share_nothing() {
    let world = World::new(&all_a_ruleset(), library([all_a_words()]), 10);
    let mut games = Vec::new();
    for handle in [[0xC1u8; 24], [0xC2u8; 24]] {
        let seated = world.seated(2).await;
        world.set_handle(&seated, 0, &handle).await;
        world
            .set_handle(&seated, 1, &handle.map(|byte| byte ^ 0x0F))
            .await;
        let answer = world
            .play(&seated, 0, &Move::Exchange(vec![Tile::Letter('A')]))
            .await;
        assert_eq!(answer.refusal, None);
        games.push(seated);
    }
    assert_ne!(
        games[0].players[0].public_key(),
        games[1].players[0].public_key()
    );

    let database = Connection::open(world.folder.path().join(FILE_NAME)).unwrap();
    let first = rows_of(&database, &games[0].game_id);
    let second = rows_of(&database, &games[1].game_id);
    assert_eq!(first.len(), second.len());
    assert!(
        first.len() >= 6 + 2 * 5 + 4,
        "the rows of a game were not read"
    );

    // What two games may share says nothing of a person: the ruleset and
    // the word list every game of this server is pinned to, the player
    // count, the seat and move numbers, and a move that is the same move.
    let of_the_person = |column: &str| {
        ![
            "games.players",
            "games.ruleset_hash",
            "games.word_list",
            "seats.seat",
            "moves.number",
            "moves.seat",
            "moves.message",
        ]
        .contains(&column)
    };
    let bytes = |value: &Value| match value {
        Value::Blob(bytes) => bytes.clone(),
        Value::Text(text) => text.clone().into_bytes(),
        other => panic!("a value of the person that is no bytes: {other:?}"),
    };
    let mut compared = 0;
    for (column, value) in first.iter().filter(|(column, _)| of_the_person(column)) {
        let value = bytes(value);
        assert!(
            value.len() >= 12,
            "{column} is too short to tell games apart"
        );
        for (other_column, other) in second.iter().filter(|(column, _)| of_the_person(column)) {
            let other = bytes(other);
            assert_ne!(value, other, "{column} equals {other_column}");
            assert!(!holds(&other, &value), "{other_column} names {column}");
            assert!(!holds(&value, &other), "{column} names {other_column}");
            compared += 1;
        }
    }
    assert!(
        compared >= 100,
        "only {compared} pairs of values were compared"
    );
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
fn a_request_signed_by_another_key_is_refused() {
    let mut desk = desk(2);
    let game_id = desk.game_id();
    let other_seat = desk.players[0].clone();
    let stranger = Player::numbered(77);

    for signer in [&other_seat, &stranger] {
        let error = desk.sync_signed(&signer.sync(&game_id, 1)).unwrap_err();
        assert_eq!(error, RefereeError::BadSignature);
        assert_eq!(code(&error), Code::Unauthenticated);

        let error = desk
            .play_signed(&signer.make_move(&game_id, 1, 0, &Move::Resign))
            .unwrap_err();
        assert_eq!(error, RefereeError::BadSignature);

        let error = desk
            .set_handle_signed(&signer.knock_handle(&game_id, 1, b"mine"))
            .unwrap_err();
        assert_eq!(error, RefereeError::BadSignature);
    }
    assert_eq!(desk.moves(), 0);
    assert_eq!(desk.stored.record.seats[1].knock_handle, Vec::<u8>::new());
}

// spec: seat-keys/every-seat-request-is-signed-by-the-seats-key
#[test]
fn a_changed_payload_is_refused() {
    let mut desk = desk(2);
    desk.accept(0, &Move::Pass);
    let before = desk.stored.clone();
    let signed = desk.players[1].make_move(&desk.game_id(), 1, 1, &Move::Pass);
    let move_number_at = signed
        .payload
        .windows(2)
        .position(|pair| pair == [0x18, 0x01])
        .expect("the payload holds the move number 1")
        + 1;

    let mut renumbered = signed.clone();
    renumbered.payload[move_number_at] = 0x00;
    assert_eq!(
        v1::MakeMoveBody::decode(renumbered.payload.as_slice())
            .unwrap()
            .move_number,
        0
    );
    let error = desk.play_signed(&renumbered).unwrap_err();
    assert_eq!(error, RefereeError::BadSignature);
    assert_eq!(code(&error), Code::Unauthenticated);

    for at in 0..signed.payload.len() {
        for flipped in [0x01u8, 0x80] {
            let mut changed = signed.clone();
            changed.payload[at] ^= flipped;
            let error = desk
                .play_signed(&changed)
                .expect_err("a changed payload is never served");
            assert!(
                matches!(
                    error,
                    RefereeError::BadSignature
                        | RefereeError::UnreadableBody { .. }
                        | RefereeError::GameIdLength { .. }
                        | RefereeError::NoSuchSeat { .. }
                ),
                "byte {at}: {error}"
            );
        }
    }
    assert_eq!(desk.stored, before);

    assert_eq!(desk.play_signed(&signed).unwrap().answer.refusal, None);
    assert_eq!(desk.moves(), 2);
}

// spec: seat-keys/every-seat-request-is-signed-by-the-seats-key
#[test]
fn a_payload_signed_for_another_call_is_refused() {
    let mut desk = desk(2);
    desk.set_handle(1, b"the handle of seat 1");
    let for_sync = desk.players[1].sync(&desk.game_id(), 1);
    assert!(desk.sync_signed(&for_sync).is_ok());

    let error = desk.set_handle_signed(&for_sync).unwrap_err();

    assert_eq!(error, RefereeError::BadSignature);
    assert_eq!(code(&error), Code::Unauthenticated);
    assert_eq!(
        desk.stored.record.seats[1].knock_handle,
        b"the handle of seat 1"
    );

    let for_watch = desk.players[1].watch(&desk.game_id(), 1);
    assert_eq!(
        desk.sync_signed(&for_watch).unwrap_err(),
        RefereeError::BadSignature
    );
    let for_move = desk.players[1].make_move(&desk.game_id(), 1, 0, &Move::Pass);
    let as_watch = referee::read_seat_request::<v1::WatchGameBody>(Some(&for_move)).unwrap();
    assert_eq!(
        referee::watch(Some(desk.stored.clone()), &desk.library, &as_watch).unwrap_err(),
        RefereeError::BadSignature
    );
}

// spec: seat-keys/every-seat-request-is-signed-by-the-seats-key
#[test]
fn a_signature_of_the_wrong_length_is_refused() {
    let desk = desk(2);
    let player = &desk.players[0];
    let game_id = desk.game_id();
    let short = |mut signed: v1::SignedPayload, length: usize| {
        signed.signature.resize(length, 7);
        signed
    };
    let wrong = |length: usize| RefereeError::SignatureLength { length };

    for length in [0, 10, 63, 65] {
        assert_eq!(
            referee::read_seat_request::<v1::SyncGameBody>(Some(&short(
                player.sync(&game_id, 0),
                length
            )))
            .err(),
            Some(wrong(length))
        );
        assert_eq!(
            referee::read_seat_request::<v1::WatchGameBody>(Some(&short(
                player.watch(&game_id, 0),
                length
            )))
            .err(),
            Some(wrong(length))
        );
        assert_eq!(
            referee::read_seat_request::<v1::MakeMoveBody>(Some(&short(
                player.make_move(&game_id, 0, 0, &Move::Pass),
                length
            )))
            .err(),
            Some(wrong(length))
        );
        assert_eq!(
            referee::read_seat_request::<v1::SetKnockHandleBody>(Some(&short(
                player.knock_handle(&game_id, 0, b"handle"),
                length
            )))
            .err(),
            Some(wrong(length))
        );
        assert_eq!(
            referee::read_join(Some(&short(
                player.join(&game_id, &DESK_JOIN_SECRET),
                length
            )))
            .err(),
            Some(wrong(length))
        );
    }
    assert_eq!(code(&wrong(10)), Code::InvalidArgument);
    assert_eq!(
        referee::read_seat_request::<v1::SyncGameBody>(None).err(),
        Some(RefereeError::NoPayload)
    );
}

// spec: seat-keys/every-seat-request-is-signed-by-the-seats-key
#[test]
fn a_key_of_the_wrong_length_is_refused() {
    let desk = desk(2);
    let player = Player::numbered(9);

    for length in [0, 31, 33] {
        let body = v1::JoinGameBody {
            game_id: desk.game_id(),
            join_secret: DESK_JOIN_SECRET.to_vec(),
            public_key: vec![4; length],
            name: Vec::new(),
        };
        let error = referee::read_join(Some(&player.signed(Call::JoinGame, &body)))
            .err()
            .unwrap();
        assert_eq!(error, RefereeError::KeyLength { length });
        assert_eq!(code(&error), Code::InvalidArgument);
    }
}

// spec: seat-keys/every-seat-request-is-signed-by-the-seats-key
#[test]
fn a_seat_that_does_not_exist_is_refused() {
    let desk = desk(2);

    let error = desk
        .sync_signed(&desk.players[0].sync(&desk.game_id(), 3))
        .unwrap_err();

    assert_eq!(error, RefereeError::NoSuchSeat { seat: 3 });
    assert_eq!(code(&error), Code::NotFound);
    assert_eq!(
        desk.sync_signed(&desk.players[1].sync(&desk.game_id(), 2))
            .unwrap_err(),
        RefereeError::NoSuchSeat { seat: 2 }
    );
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
fn a_join_for_a_key_the_joiner_does_not_hold_is_refused() {
    let mut desk = Desk::open(&all_a_ruleset(), library([all_a_words()]), 2, [3; 32]);
    let holder = Player::numbered(1);
    let thief = Player::numbered(2);
    let body = v1::JoinGameBody {
        game_id: desk.game_id(),
        join_secret: DESK_JOIN_SECRET.to_vec(),
        public_key: holder.public_key().to_vec(),
        name: b"not mine".to_vec(),
    };

    let error = desk
        .join_signed(&thief, &thief.signed(Call::JoinGame, &body))
        .unwrap_err();

    assert_eq!(error, RefereeError::BadSignature);
    assert_eq!(code(&error), Code::Unauthenticated);
    assert!(desk.stored.record.seats.is_empty());

    let mut signed_for_sync = holder.signed(Call::SyncGame, &body);
    assert_eq!(
        desk.join_signed(&holder, &signed_for_sync).unwrap_err(),
        RefereeError::BadSignature
    );
    signed_for_sync.signature = holder.signature(Call::JoinGame, &signed_for_sync.payload);
    assert!(desk.join_signed(&holder, &signed_for_sync).is_ok());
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
