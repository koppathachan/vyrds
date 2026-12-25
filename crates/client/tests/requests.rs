mod support;

use ed25519_dalek::{Signature, VerifyingKey};
use prost::Message;
use support::{GAME_ID, JOIN_SECRET, across, seat_key_of};
use vyrds_client::requests;
use vyrds_proto::signing::{Call, signed_bytes};
use vyrds_proto::v1;
use vyrds_rules::{Move, Tile};

fn verifies(public_key: &VerifyingKey, call: Call, signed: &v1::SignedPayload) -> bool {
    let Ok(signature) = Signature::from_slice(&signed.signature) else {
        return false;
    };
    public_key
        .verify_strict(&signed_bytes(call, &signed.payload), &signature)
        .is_ok()
}

// spec: game-client/the-client-signs-every-seat-request
#[test]
fn a_move_request_verifies_under_the_seats_public_key() {
    let key = seat_key_of(7);
    let placed = Move::Place(across(7, 7, "CAT"));

    let signed = requests::make_move(&key, &GAME_ID, 1, 12, &placed).unwrap();

    assert!(verifies(&key.verifying_key(), Call::MakeMove, &signed));
    assert_eq!(signed.signature.len(), 64);
    let body = v1::MakeMoveBody::decode(signed.payload.as_slice()).unwrap();
    assert_eq!(body.game_id, GAME_ID);
    assert_eq!((body.seat, body.move_number), (1, 12));
    assert_eq!(Move::try_from(&body.r#move.unwrap()), Ok(placed));
}

// spec: game-client/the-client-signs-every-seat-request
#[test]
fn every_kind_of_move_is_carried() {
    let key = seat_key_of(7);
    let moves = [
        Move::Place(across(7, 7, "AT")),
        Move::Exchange(vec![Tile::Letter('Q'), Tile::Blank]),
        Move::Pass,
        Move::Resign,
    ];

    for mv in moves {
        let signed = requests::make_move(&key, &GAME_ID, 0, 3, &mv).unwrap();

        assert!(verifies(&key.verifying_key(), Call::MakeMove, &signed));
        let body = v1::MakeMoveBody::decode(signed.payload.as_slice()).unwrap();
        assert_eq!(Move::try_from(&body.r#move.unwrap()), Ok(mv));
    }
}

// spec: game-client/the-client-signs-every-seat-request
#[test]
fn a_join_is_signed_by_the_key_it_names() {
    let key = seat_key_of(7);

    let signed = requests::join(&key, &GAME_ID, &JOIN_SECRET, b"opaque name bytes");

    let body = v1::JoinGameBody::decode(signed.payload.as_slice()).unwrap();
    assert_eq!(body.public_key, key.verifying_key().to_bytes());
    let named = VerifyingKey::from_bytes(&body.public_key.clone().try_into().unwrap()).unwrap();
    assert!(verifies(&named, Call::JoinGame, &signed));
    assert_eq!(body.game_id, GAME_ID);
    assert_eq!(body.join_secret, JOIN_SECRET);
    assert_eq!(body.name, b"opaque name bytes");
}

// spec: game-client/the-client-signs-every-seat-request
#[test]
fn every_seat_request_is_signed_for_its_own_call() {
    let key = seat_key_of(7);
    let public_key = key.verifying_key();
    let built = [
        (
            Call::JoinGame,
            requests::join(&key, &GAME_ID, &JOIN_SECRET, b"name"),
        ),
        (
            Call::MakeMove,
            requests::make_move(&key, &GAME_ID, 2, 0, &Move::Pass).unwrap(),
        ),
        (Call::SyncGame, requests::sync(&key, &GAME_ID, 2)),
        (Call::WatchGame, requests::watch(&key, &GAME_ID, 2)),
        (
            Call::SetKnockHandle,
            requests::set_knock_handle(&key, &GAME_ID, 2, b"a handle"),
        ),
    ];

    for (call, signed) in &built {
        for other in Call::ALL {
            assert_eq!(
                verifies(&public_key, other, signed),
                other == *call,
                "{call:?} checked as {other:?}"
            );
        }
        let stranger = seat_key_of(8).verifying_key();
        assert!(!verifies(&stranger, *call, signed), "{call:?}");
    }
    assert_eq!(built.len(), Call::ALL.len());
}

// spec: game-client/the-client-signs-every-seat-request
#[test]
fn the_bodies_name_the_game_and_the_seat() {
    let key = seat_key_of(7);

    let sync = requests::sync(&key, &GAME_ID, 3);
    let watch = requests::watch(&key, &GAME_ID, 3);
    let handle = requests::set_knock_handle(&key, &GAME_ID, 3, &[0x00, 0xFF]);
    let cleared = requests::set_knock_handle(&key, &GAME_ID, 3, &[]);

    let sync = v1::SyncGameBody::decode(sync.payload.as_slice()).unwrap();
    let watch = v1::WatchGameBody::decode(watch.payload.as_slice()).unwrap();
    let handle = v1::SetKnockHandleBody::decode(handle.payload.as_slice()).unwrap();
    let cleared = v1::SetKnockHandleBody::decode(cleared.payload.as_slice()).unwrap();
    assert_eq!((sync.game_id.as_slice(), sync.seat), (&GAME_ID[..], 3));
    assert_eq!((watch.game_id.as_slice(), watch.seat), (&GAME_ID[..], 3));
    assert_eq!((handle.game_id.as_slice(), handle.seat), (&GAME_ID[..], 3));
    assert_eq!(handle.handle, [0x00, 0xFF]);
    assert_eq!(cleared.handle, Vec::<u8>::new());
}
