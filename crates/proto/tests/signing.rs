mod support;

use std::collections::BTreeSet;

use ed25519_dalek::{Signer, SigningKey};
use prost::Message;
use support::{proto_files, without_comments};
use vyrds_proto::signing::{Call, SIGNATURE_LEN, TAG, signed_bytes, signed_payload};
use vyrds_proto::v1;

fn seat_key() -> SigningKey {
    SigningKey::from_bytes(&[7u8; 32])
}

// spec: wire-contract/a-seat-request-is-a-signed-payload
#[test]
fn the_signed_bytes_are_fixed() {
    let bytes = signed_bytes(Call::MakeMove, &[1, 2, 3]);

    assert_eq!(bytes, b"vyrds.v1\x00MakeMove\x00\x01\x02\x03");
    assert_eq!(TAG, b"vyrds.v1");
    assert_eq!(
        signed_bytes(Call::SyncGame, &[]),
        b"vyrds.v1\x00SyncGame\x00"
    );
}

// spec: wire-contract/a-seat-request-is-a-signed-payload
#[test]
fn every_call_has_its_own_signed_bytes() {
    let payload = [0u8, 9, 0, 9];
    let mut seen = BTreeSet::new();

    for call in Call::ALL {
        let bytes = signed_bytes(call, &payload);

        let expected = [TAG, &[0], call.name().as_bytes(), &[0], &payload].concat();
        assert_eq!(bytes, expected, "{call:?}");
        assert!(!call.name().as_bytes().contains(&0), "{call:?}");
        assert!(seen.insert(bytes), "{call:?}");
    }

    assert_eq!(
        Call::ALL.map(Call::name),
        [
            "JoinGame",
            "MakeMove",
            "SyncGame",
            "WatchGame",
            "SetKnockHandle"
        ]
    );
}

// spec: wire-contract/a-seat-request-is-a-signed-payload
#[test]
fn the_calls_are_the_ones_that_carry_a_signed_payload() {
    let contract: String = proto_files()
        .iter()
        .map(|file| without_comments(&file.text))
        .collect::<Vec<String>>()
        .join("\n");
    let lines: Vec<&str> = contract.lines().collect();

    let signed: BTreeSet<&str> = lines
        .windows(2)
        .filter(|pair| pair[1] == "SignedPayload signed = 1;")
        .filter_map(|pair| pair[0].strip_prefix("message ")?.strip_suffix("Request {"))
        .collect();

    assert_eq!(signed, Call::ALL.map(Call::name).into_iter().collect());
    for call in Call::ALL {
        let name = call.name();
        assert!(
            lines
                .iter()
                .any(|line| line.starts_with(&format!("rpc {name}({name}Request)"))),
            "{name} is not a call of the contract"
        );
        assert!(
            lines.contains(&format!("message {name}Body {{").as_str()),
            "{name} has no body message"
        );
    }
}

// spec: wire-contract/a-seat-request-is-a-signed-payload
#[test]
fn a_signature_does_not_move_between_calls() {
    let key = seat_key();
    let payload = v1::SyncGameBody {
        game_id: vec![5; 16],
        seat: 1,
    }
    .encode_to_vec();
    let same_shape = v1::WatchGameBody::decode(payload.as_slice()).unwrap();
    assert_eq!((same_shape.game_id, same_shape.seat), (vec![5; 16], 1));

    let signature = key.sign(&signed_bytes(Call::SyncGame, &payload));

    let verifier = key.verifying_key();
    assert!(
        verifier
            .verify_strict(&signed_bytes(Call::SyncGame, &payload), &signature)
            .is_ok()
    );
    assert!(
        verifier
            .verify_strict(&signed_bytes(Call::WatchGame, &payload), &signature)
            .is_err()
    );
    for other in Call::ALL.into_iter().filter(|call| *call != Call::SyncGame) {
        assert!(
            verifier
                .verify_strict(&signed_bytes(other, &payload), &signature)
                .is_err(),
            "{other:?}"
        );
    }
}

// spec: wire-contract/a-seat-request-is-a-signed-payload
#[test]
fn the_verified_bytes_are_the_bytes_read_as_the_body() {
    let key = seat_key();
    let body = v1::MakeMoveBody {
        game_id: vec![5; 16],
        seat: 1,
        move_number: 12,
        r#move: Some(v1::Move {
            kind: Some(v1::r#move::Kind::Pass(v1::PassMove {})),
        }),
    };
    let payload = body.encode_to_vec();
    let request = v1::MakeMoveRequest {
        signed: Some(v1::SignedPayload {
            signature: key
                .sign(&signed_bytes(Call::MakeMove, &payload))
                .to_bytes()
                .to_vec(),
            payload,
        }),
    };

    let received = v1::MakeMoveRequest::decode(request.encode_to_vec().as_slice()).unwrap();
    let signed = received.signed.unwrap();
    let signature = ed25519_dalek::Signature::from_slice(&signed.signature).unwrap();

    assert!(
        key.verifying_key()
            .verify_strict(&signed_bytes(Call::MakeMove, &signed.payload), &signature)
            .is_ok()
    );
    assert_eq!(
        v1::MakeMoveBody::decode(signed.payload.as_slice()).unwrap(),
        body
    );
    let mut changed = signed.payload.clone();
    *changed.last_mut().unwrap() ^= 1;
    assert!(
        key.verifying_key()
            .verify_strict(&signed_bytes(Call::MakeMove, &changed), &signature)
            .is_err()
    );
}

// spec: wire-contract/a-seat-request-is-a-signed-payload
#[test]
fn a_signature_does_not_move_between_keys() {
    let payload = [1u8, 2, 3];
    let signature = seat_key().sign(&signed_bytes(Call::JoinGame, &payload));
    let another_seat = SigningKey::from_bytes(&[8u8; 32]);

    assert!(
        another_seat
            .verifying_key()
            .verify_strict(&signed_bytes(Call::JoinGame, &payload), &signature)
            .is_err()
    );
}

// spec: wire-contract/a-signed-payload-is-built-with-any-signer
#[test]
fn a_built_payload_verifies_for_its_call_and_decodes_to_its_body() {
    let key = seat_key();
    let body = v1::MakeMoveBody {
        game_id: vec![5; 16],
        seat: 1,
        move_number: 12,
        r#move: Some(v1::Move {
            kind: Some(v1::r#move::Kind::Pass(v1::PassMove {})),
        }),
    };

    let signed = signed_payload(Call::MakeMove, &body, |bytes| key.sign(bytes).to_bytes());

    assert_eq!(signed.signature.len(), SIGNATURE_LEN);
    let signature = ed25519_dalek::Signature::from_slice(&signed.signature).unwrap();
    assert!(
        key.verifying_key()
            .verify_strict(&signed_bytes(Call::MakeMove, &signed.payload), &signature)
            .is_ok()
    );
    assert_eq!(signed.payload, body.encode_to_vec());
    assert_eq!(
        v1::MakeMoveBody::decode(signed.payload.as_slice()).unwrap(),
        body
    );
    for other in Call::ALL.into_iter().filter(|call| *call != Call::MakeMove) {
        assert!(
            key.verifying_key()
                .verify_strict(&signed_bytes(other, &signed.payload), &signature)
                .is_err(),
            "{other:?}"
        );
    }
}

// spec: wire-contract/a-signed-payload-is-built-with-any-signer
#[test]
fn the_signer_is_handed_the_signed_bytes_of_the_call_once() {
    let body = v1::SyncGameBody {
        game_id: vec![9; 16],
        seat: 3,
    };
    let mut handed = Vec::new();

    let signed = signed_payload(Call::SyncGame, &body, |bytes| {
        handed.push(bytes.to_vec());
        [0xAB; SIGNATURE_LEN]
    });

    assert_eq!(
        handed,
        [signed_bytes(Call::SyncGame, &body.encode_to_vec())]
    );
    assert_eq!(signed.signature, [0xAB; 64]);
    assert_eq!(signed.payload, body.encode_to_vec());
}
