#![allow(
    dead_code,
    clippy::unwrap_used,
    clippy::expect_used,
    reason = "shared test helpers"
)]

pub mod fake;
pub mod live;

use std::sync::Arc;

use ed25519_dalek::SigningKey;
use vyrds_client::invite::Invite;
use vyrds_client::keys::seat_key;
use vyrds_client::keys::{GameId, RootSecret};
use vyrds_client::names::{self, NameKey};
use vyrds_client::table::{Table, ViewError};
use vyrds_lexicon::WordList;
use vyrds_proto::v1;
use vyrds_rules::{Cell, CellBonus, LetterSpec, PlacedTile, Placement, Ruleset, RulesetSpec, Tile};

pub const GAME_ID: GameId = [0x11; 16];
pub const JOIN_SECRET: [u8; 32] = [0x33; 32];
pub const NAME_KEY: NameKey = [0x22; 32];

/// The words of [`small_words`].
pub const SMALL_WORDS: [&str; 10] = [
    "AT", "TA", "AS", "CAT", "CATS", "EAT", "TEA", "TEAS", "SEA", "CASTERS",
];

pub fn root(byte: u8) -> RootSecret {
    RootSecret::from_bytes([byte; 32])
}

/// The key of the seat [`root`] of this byte holds in the test game.
pub fn seat_key_of(byte: u8) -> SigningKey {
    seat_key(&root(byte), &GAME_ID).expect("the seat key is worked out")
}

pub fn invite() -> Invite {
    Invite {
        game_id: GAME_ID,
        join_secret: JOIN_SECRET,
        name_key: NAME_KEY,
    }
}

/// A 9×9 board whose centre, E5, doubles a word and whose cell G5 triples
/// a letter; racks of seven and an all-tiles bonus of 50.
pub fn small_ruleset() -> Arc<Ruleset> {
    let mut board = vec![vec![CellBonus { letter: 1, word: 1 }; 9]; 9];
    board[4][4] = CellBonus { letter: 1, word: 2 };
    board[4][6] = CellBonus { letter: 3, word: 1 };
    let letters = [
        ('A', 9, 1),
        ('C', 2, 3),
        ('E', 12, 1),
        ('R', 6, 1),
        ('S', 4, 1),
        ('T', 6, 1),
        ('X', 1, 8),
    ];
    let spec = RulesetSpec {
        board,
        letters: letters
            .into_iter()
            .map(|(letter, count, points)| LetterSpec {
                letter,
                count,
                points,
            })
            .collect(),
        blanks: 2,
        rack_size: 7,
        all_tiles_bonus: 50,
    };
    Arc::new(Ruleset::new(spec).expect("the test ruleset is valid"))
}

pub fn small_ruleset_message() -> v1::Ruleset {
    v1::Ruleset::try_from(small_ruleset().as_ref()).expect("the test ruleset fits the wire")
}

/// A word list of version 1 with [`SMALL_WORDS`].
pub fn small_words() -> WordList {
    WordList::from_words(1, SMALL_WORDS).expect("the test words make a list")
}

pub fn letter(row: usize, col: usize, letter: char) -> Placement {
    Placement {
        cell: Cell::new(row, col),
        tile: PlacedTile::Letter(letter),
    }
}

pub fn blank(row: usize, col: usize, letter: char) -> Placement {
    Placement {
        cell: Cell::new(row, col),
        tile: PlacedTile::Blank(letter),
    }
}

/// The letters of `word` along a row, from `col` on.
pub fn across(row: usize, col: usize, word: &str) -> Vec<Placement> {
    word.chars()
        .enumerate()
        .map(|(offset, tile)| letter(row, col + offset, tile))
        .collect()
}

/// A rack from its letters; `?` is a blank.
pub fn rack(tiles: &str) -> Vec<Tile> {
    tiles
        .chars()
        .map(|tile| match tile {
            '?' => Tile::Blank,
            letter => Tile::Letter(letter),
        })
        .collect()
}

pub fn wire_placements(placements: &[Placement]) -> Vec<v1::Placement> {
    placements
        .iter()
        .map(|placement| v1::Placement::try_from(*placement).expect("the cell fits the wire"))
        .collect()
}

pub fn sealed_name(name: &str, nonce: u8) -> Vec<u8> {
    names::seal(name, &NAME_KEY, &GAME_ID, [nonce; 24]).expect("the name is short enough")
}

/// A running game of two seats, Asha and Ben, as seat 0 sees it on its
/// turn: nothing on the board, no move made, pinned to [`small_words`].
pub fn active_view(rack_tiles: &str) -> v1::GameView {
    v1::GameView {
        game_id: GAME_ID.to_vec(),
        state: v1::GameState::Active.into(),
        seat: 0,
        seats: vec![
            v1::Seat {
                joined: true,
                name: sealed_name("Asha", 1),
                score: 0,
            },
            v1::Seat {
                joined: true,
                name: sealed_name("Ben", 2),
                score: 0,
            },
        ],
        board: Vec::new(),
        rack: rack(rack_tiles).into_iter().map(v1::Tile::from).collect(),
        bag_count: 30,
        to_move: 0,
        move_number: 0,
        history: Vec::new(),
        result: None,
        word_list: Some(v1::WordListId::from(small_words().id())),
        ruleset_hash: vec![0x44; 32],
    }
}

/// [`active_view`] after `moves` more moves, with tiles on the board.
pub fn view_after(rack_tiles: &str, moves: u32, board: &[Placement]) -> v1::GameView {
    let mut view = active_view(rack_tiles);
    view.move_number = moves;
    view.board = wire_placements(board);
    view
}

/// The record of a pass by a seat.
pub fn passed(seat: u32) -> v1::MoveRecord {
    v1::MoveRecord {
        seat,
        kind: Some(v1::move_record::Kind::Pass(v1::PassMove {})),
    }
}

/// A view of the same game after it ended by a resignation of seat 1.
pub fn ended_view(rack_tiles: &str, moves: u32) -> v1::GameView {
    let mut view = view_after(rack_tiles, moves, &[]);
    view.state = v1::GameState::Ended.into();
    view.history = vec![v1::MoveRecord {
        seat: 1,
        kind: Some(v1::move_record::Kind::Resign(v1::ResignMove {})),
    }];
    view.result = Some(v1::GameResult {
        final_scores: vec![-7, -9],
        winners: vec![0],
        went_out: None,
        resigned: Some(1),
    });
    view
}

/// Reads a view of the test game with the test ruleset and name key.
pub fn table(view: &v1::GameView) -> Table {
    Table::read(view, &GAME_ID, &small_ruleset(), &NAME_KEY).expect("the view is a game")
}

/// Why a view of the test game is refused.
pub fn refused(view: &v1::GameView) -> ViewError {
    Table::read(view, &GAME_ID, &small_ruleset(), &NAME_KEY)
        .err()
        .expect("the view is refused")
}

/// Encrypts a plaintext as a name is encrypted, whatever it holds.
pub fn sealed_plaintext(
    plaintext: &[u8],
    key: &NameKey,
    game_id: &GameId,
    nonce: [u8; 24],
) -> Vec<u8> {
    use chacha20poly1305::aead::{Aead, KeyInit, Payload};
    use chacha20poly1305::{Key, XChaCha20Poly1305, XNonce};

    let ciphertext = XChaCha20Poly1305::new(&Key::from(*key))
        .encrypt(
            &XNonce::from(nonce),
            Payload {
                msg: plaintext,
                aad: game_id,
            },
        )
        .expect("the plaintext is encrypted");
    [&nonce[..], &ciphertext].concat()
}

/// True when `needle` is somewhere in `haystack`.
pub fn holds(haystack: &[u8], needle: &[u8]) -> bool {
    haystack
        .windows(needle.len())
        .any(|window| window == needle)
}
