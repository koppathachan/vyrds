use ed25519_dalek::{Signer, Verifier};
use vyrds_client::RootSecret;
use vyrds_client::keys::{GAME_ID_LEN, GameId, ROOT_SECRET_LEN, SEAT_KEY_INFO, seat_key};

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

const COUNTING: [u8; ROOT_SECRET_LEN] = [
    0x00, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0x0A, 0x0B, 0x0C, 0x0D, 0x0E, 0x0F,
    0x10, 0x11, 0x12, 0x13, 0x14, 0x15, 0x16, 0x17, 0x18, 0x19, 0x1A, 0x1B, 0x1C, 0x1D, 0x1E, 0x1F,
];

fn counting_root() -> RootSecret {
    RootSecret::from_bytes(COUNTING)
}

const FIXED_GAME: GameId = [
    0xA0, 0xA1, 0xA2, 0xA3, 0xA4, 0xA5, 0xA6, 0xA7, 0xA8, 0xA9, 0xAA, 0xAB, 0xAC, 0xAD, 0xAE, 0xAF,
];

// spec: game-client/a-seat-key-comes-from-the-root-secret-and-the-game-id
#[test]
fn the_formula_is_fixed() {
    // The root secret is the bytes 0x00 to 0x1F and the game id 0xA0 to
    // 0xAF. The seed and the public key were worked out apart from this
    // crate, with HMAC-SHA256 by hand and another Ed25519 library. A change
    // here locks every player out of their running games.
    let key = seat_key(&counting_root(), &FIXED_GAME).unwrap();

    assert_eq!(SEAT_KEY_INFO, b"vyrds seat key v1");
    assert_eq!((ROOT_SECRET_LEN, GAME_ID_LEN), (32, 16));
    assert_eq!(
        hex(&key.to_bytes()),
        "8fb975f5a0cac29d4531246c521e394cffb39580c32636b56f6433f6f23255b9"
    );
    assert_eq!(
        hex(key.verifying_key().as_bytes()),
        "b317a2e98f1cfa8be23b98a4fa7790a168e1e6646f82d657798b8bfe54edc3c2"
    );
}

// spec: game-client/a-seat-key-comes-from-the-root-secret-and-the-game-id
#[test]
fn the_same_inputs_always_give_the_same_key() {
    let first = seat_key(&counting_root(), &FIXED_GAME).unwrap();
    let second = seat_key(&counting_root(), &FIXED_GAME).unwrap();

    assert_eq!(first.to_bytes(), second.to_bytes());
    let signature = first.sign(b"a request");
    assert!(
        second
            .verifying_key()
            .verify(b"a request", &signature)
            .is_ok()
    );
}

// spec: game-client/a-seat-key-comes-from-the-root-secret-and-the-game-id
#[test]
fn another_game_gives_another_key() {
    let root = counting_root();
    let mut other_game = FIXED_GAME;
    other_game[15] ^= 1;

    let one = seat_key(&root, &FIXED_GAME).unwrap().verifying_key();
    let other = seat_key(&root, &other_game).unwrap().verifying_key();

    assert_ne!(one, other);
}

// spec: game-client/a-seat-key-comes-from-the-root-secret-and-the-game-id
#[test]
fn another_root_secret_gives_another_key() {
    let mut bytes = counting_root().to_bytes();
    bytes[0] ^= 1;

    let one = seat_key(&counting_root(), &FIXED_GAME)
        .unwrap()
        .verifying_key();
    let other = seat_key(&RootSecret::from_bytes(bytes), &FIXED_GAME)
        .unwrap()
        .verifying_key();

    assert_ne!(one, other);
}

// spec: game-client/a-seat-key-comes-from-the-root-secret-and-the-game-id
#[test]
fn a_root_secret_is_never_printed() {
    let root = RootSecret::from_bytes([0xAB; 32]);

    let printed = format!("{root:?}").to_lowercase();

    assert_eq!(root.to_bytes(), [0xAB; 32]);
    assert!(!printed.contains("ab"), "{printed}");
    assert!(!printed.contains("171"), "{printed}");
}

// spec: game-client/a-seat-key-comes-from-the-root-secret-and-the-game-id
#[test]
fn a_made_root_secret_is_new_each_time() {
    let one = RootSecret::generate().unwrap();
    let other = RootSecret::generate().unwrap();

    assert_ne!(one.to_bytes(), other.to_bytes());
    assert_ne!(one.to_bytes(), [0u8; 32]);
}
