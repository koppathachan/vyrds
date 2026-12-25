mod support;

use support::{GAME_ID, active_view, sealed_name, table};
use vyrds_client::Phase;
use vyrds_client::names::{MAX_NAME_LEN, NONCE_LEN, NameError, SEALED_NAME_LEN, open, seal};
use vyrds_proto::v1;

const KEY: [u8; 32] = [0x22; 32];
const GAME: [u8; 16] = [0x11; 16];
const NONCE: [u8; NONCE_LEN] = [0x77; NONCE_LEN];

// spec: game-client/names-are-encrypted-between-the-players
#[test]
fn another_player_reads_the_name() {
    let sealed = seal("Asha", &KEY, &GAME, NONCE).unwrap();

    let read_by_another_holder_of_the_invite = open(&sealed, &KEY, &GAME);

    assert_eq!(
        read_by_another_holder_of_the_invite.as_deref(),
        Some("Asha")
    );
    assert_eq!(sealed[..NONCE_LEN], NONCE);
    assert!(!sealed.windows(4).any(|window| window == b"Asha"));
}

// spec: game-client/names-are-encrypted-between-the-players
#[test]
fn every_name_has_the_same_size() {
    let longest = "é".repeat(24);
    assert_eq!(longest.len(), 48);

    for name in ["A", longest.as_str(), "", "Ben", "名前"] {
        let sealed = seal(name, &KEY, &GAME, NONCE).unwrap();

        assert_eq!(sealed.len(), 89, "{name}");
        assert_eq!(open(&sealed, &KEY, &GAME).as_deref(), Some(name));
    }
    assert_eq!((SEALED_NAME_LEN, MAX_NAME_LEN), (89, 48));
}

// spec: game-client/names-are-encrypted-between-the-players
#[test]
fn the_same_name_encrypts_differently_each_time() {
    let first = seal("Asha", &KEY, &GAME, [1; NONCE_LEN]).unwrap();
    let second = seal("Asha", &KEY, &GAME, [2; NONCE_LEN]).unwrap();

    assert_ne!(first, second);
    assert_ne!(first[NONCE_LEN..], second[NONCE_LEN..]);
    assert_eq!(open(&first, &KEY, &GAME), open(&second, &KEY, &GAME));
}

// spec: game-client/names-are-encrypted-between-the-players
#[test]
fn a_name_from_another_game_is_unknown() {
    let sealed = seal("Asha", &KEY, &GAME, NONCE).unwrap();
    let mut other_game = GAME;
    other_game[0] ^= 1;
    let mut other_key = KEY;
    other_key[31] ^= 1;

    assert_eq!(open(&sealed, &KEY, &other_game), None);
    assert_eq!(open(&sealed, &other_key, &GAME), None);
    for position in 0..sealed.len() {
        let mut changed = sealed.clone();
        changed[position] ^= 0x01;
        assert_eq!(open(&changed, &KEY, &GAME), None, "byte {position}");
    }
}

// spec: game-client/names-are-encrypted-between-the-players
#[test]
fn bytes_that_are_no_encrypted_name_are_unknown() {
    let sealed = seal("Asha", &KEY, &GAME, NONCE).unwrap();
    let mut longer = sealed.clone();
    longer.push(0);

    assert_eq!(open(&[], &KEY, &GAME), None);
    assert_eq!(open(b"script seat 0", &KEY, &GAME), None);
    assert_eq!(open(&sealed[..88], &KEY, &GAME), None);
    assert_eq!(open(&longer, &KEY, &GAME), None);
    assert_eq!(open(&[0u8; 89], &KEY, &GAME), None);
}

// spec: game-client/names-are-encrypted-between-the-players
#[test]
fn a_long_name_is_refused() {
    let too_long = "a".repeat(49);
    let cut_inside_a_letter = format!("{}é", "a".repeat(47));

    assert_eq!(
        seal(&too_long, &KEY, &GAME, NONCE),
        Err(NameError::TooLong {
            bytes: 49,
            limit: 48
        })
    );
    assert_eq!(
        seal(&cut_inside_a_letter, &KEY, &GAME, NONCE),
        Err(NameError::TooLong {
            bytes: 49,
            limit: 48
        })
    );
    assert!(seal(&"a".repeat(300), &KEY, &GAME, NONCE).is_err());
    assert!(seal(&"a".repeat(48), &KEY, &GAME, NONCE).is_ok());
}

/// Encrypts a plaintext as a name is encrypted, whatever it holds.
fn sealed_plaintext(plaintext: &[u8]) -> Vec<u8> {
    support::sealed_plaintext(plaintext, &KEY, &GAME, NONCE)
}

fn padded(length: u8, name: &[u8]) -> Vec<u8> {
    let mut plaintext = vec![length];
    plaintext.extend_from_slice(name);
    plaintext.resize(49, 0);
    plaintext
}

// spec: game-client/names-are-encrypted-between-the-players
#[test]
fn the_wire_form_is_the_nonce_and_the_padded_name_under_the_game_id() {
    let sealed = seal("Asha", &KEY, &GAME, NONCE).unwrap();

    assert_eq!(sealed, sealed_plaintext(&padded(4, b"Asha")));
    assert_eq!(sealed.len(), 24 + 49 + 16);
}

// spec: game-client/names-are-encrypted-between-the-players
#[test]
fn a_decrypted_text_that_is_no_padded_name_is_unknown() {
    let mut stray_byte = padded(4, b"Asha");
    stray_byte[48] = 1;
    let hidden_tail = padded(2, b"Asha");

    assert_eq!(
        open(&sealed_plaintext(&padded(4, b"Asha")), &KEY, &GAME).as_deref(),
        Some("Asha")
    );
    assert_eq!(open(&sealed_plaintext(&stray_byte), &KEY, &GAME), None);
    assert_eq!(open(&sealed_plaintext(&hidden_tail), &KEY, &GAME), None);
    assert_eq!(
        open(&sealed_plaintext(&padded(49, &[b'a'; 48])), &KEY, &GAME),
        None
    );
    assert_eq!(
        open(&sealed_plaintext(&padded(200, b"Asha")), &KEY, &GAME),
        None
    );
    assert_eq!(
        open(&sealed_plaintext(&padded(2, &[0xC3, 0x28])), &KEY, &GAME),
        None
    );
    assert_eq!(
        open(&sealed_plaintext(&padded(1, &[0xC3])), &KEY, &GAME),
        None
    );
    assert_eq!(open(&sealed_plaintext(&[0u8; 48]), &KEY, &GAME), None);
    assert_eq!(open(&sealed_plaintext(&[0u8; 50]), &KEY, &GAME), None);
}

// spec: game-client/names-are-encrypted-between-the-players
#[test]
fn a_name_that_does_not_decrypt_is_unknown_and_the_view_is_still_read() {
    let mut view = active_view("EATSCXR");
    view.seats[0].name = b"script seat 0".to_vec();
    view.seats[1].name = sealed_name("Ben", 9);
    view.seats[1].name[40] ^= 1;
    view.seats.push(v1::Seat {
        joined: true,
        name: seal("Cy", &[0x99; 32], &GAME_ID, [3; 24]).unwrap(),
        score: 0,
    });
    view.seats.push(v1::Seat {
        joined: false,
        name: sealed_name("Nobody yet", 4),
        score: 0,
    });
    view.state = v1::GameState::Waiting.into();
    view.rack.clear();

    let table = table(&view);
    let seats = &table.snapshot().seats;

    assert_eq!(seats.len(), 4);
    assert!(seats.iter().all(|seat| seat.name.is_none()));
    assert_eq!(
        seats.iter().map(|seat| seat.joined).collect::<Vec<_>>(),
        [true, true, true, false]
    );
    assert_eq!(table.snapshot().phase, Phase::Waiting);
}

// spec: game-client/names-are-encrypted-between-the-players
#[test]
fn a_view_is_read_with_the_names_the_name_key_opens() {
    let view = active_view("EATSCXR");

    let table = table(&view);

    let names: Vec<Option<&str>> = table
        .snapshot()
        .seats
        .iter()
        .map(|seat| seat.name.as_deref())
        .collect();
    assert_eq!(names, [Some("Asha"), Some("Ben")]);
    assert_eq!(table.snapshot().game_id, GAME_ID);
}
