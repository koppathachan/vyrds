#![allow(
    dead_code,
    clippy::unwrap_used,
    clippy::expect_used,
    reason = "shared test helpers"
)]

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Arc;

use vyrds_lexicon::WordList;
use vyrds_proto::Message;
use vyrds_proto::v1;
use vyrds_rules::{
    Cell, CellBonus, LetterSpec, Move, PlacedTile, Placement, Ruleset, RulesetSpec, Tile,
};
use vyrds_table::{GameId, Table, ViewError};

pub mod fixtures;

pub const CLASSIC: &str = "data/classic.json";

/// The folder of the wire fixtures the Dart tests of the widget read.
pub const WIRE_FIXTURES: &str = "flutter/vyrds_ui/test/fixtures/wire";

/// The manifest of the workspace, which names every member and version.
pub const WORKSPACE_MANIFEST: &str = "Cargo.toml";

/// The lock file Cargo reads beside the workspace manifest.
pub const WORKSPACE_LOCK: &str = "Cargo.lock";

/// The files and folders outside this crate that its tests read, and the
/// one folder they write when asked to. A test reaches them only through
/// [`outside`], so this list cannot drift from what is read. The manifest
/// and the lock file are read by Cargo, through [`dependency_tree`], with
/// the manifests they lead to.
const OUTSIDE_PATHS: [&str; 4] = [CLASSIC, WIRE_FIXTURES, WORKSPACE_MANIFEST, WORKSPACE_LOCK];

pub const GAME_ID: GameId = [0x11; 16];

/// The words of [`small_words`].
pub const SMALL_WORDS: [&str; 10] = [
    "AT", "TA", "AS", "CAT", "CATS", "EAT", "TEA", "TEAS", "SEA", "CASTERS",
];

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .expect("the crate sits two folders below the repository root")
        .to_owned()
}

/// The full path of a declared path outside this crate.
pub fn outside(path: &str) -> PathBuf {
    assert!(
        OUTSIDE_PATHS.contains(&path),
        "{path} is not a declared outside path of the vyrds-table tests"
    );
    repo_root().join(path)
}

/// The classic ruleset, read from its file.
pub fn classic() -> Ruleset {
    vyrds_ruleset_file::load(&outside(CLASSIC)).expect("the classic file loads")
}

/// The names of the crates in the dependency tree of a package of this
/// workspace, as `cargo tree` lists them with every kind of edge, from the
/// lock file and with nothing fetched.
pub fn dependency_tree(package: &str) -> Vec<String> {
    assert!(
        outside(WORKSPACE_LOCK).is_file(),
        "the workspace has no lock file"
    );
    let output = Command::new(env!("CARGO"))
        .args(["tree", "--locked", "--offline", "--prefix", "none"])
        .args(["-p", package, "--manifest-path"])
        .arg(outside(WORKSPACE_MANIFEST))
        .output()
        .expect("cargo runs");
    assert!(
        output.status.success(),
        "cargo tree failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout)
        .expect("cargo tree prints text")
        .lines()
        .filter_map(|line| line.split_whitespace().next())
        .filter(|name| !name.starts_with('['))
        .map(str::to_owned)
        .collect()
}

/// True for a crate a program without gRPC, TLS, SQLite and an async
/// runtime must not build.
pub fn is_banned(name: &str) -> bool {
    const FAMILIES: [&str; 6] = ["tonic", "tokio", "rustls", "hyper", "openssl", "webpki"];
    const CRATES: [&str; 8] = [
        "rusqlite",
        "libsqlite3-sys",
        "rcgen",
        "ring",
        "aws-lc-rs",
        "aws-lc-sys",
        "native-tls",
        "h2",
    ];
    FAMILIES.iter().any(|family| name.starts_with(family)) || CRATES.contains(&name)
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

/// A names function for views whose name bytes are the name itself, as
/// UTF-8. Bytes that are no text, and no bytes at all, are an unknown name.
pub fn plain_name(bytes: &[u8]) -> Option<String> {
    if bytes.is_empty() {
        return None;
    }
    String::from_utf8(bytes.to_vec()).ok()
}

/// A running game of two seats, Asha and Ben, as seat 0 sees it on its
/// turn: nothing on the board, no move made, pinned to [`small_words`].
/// The name bytes are the names themselves.
pub fn active_view(rack_tiles: &str) -> v1::GameView {
    v1::GameView {
        game_id: GAME_ID.to_vec(),
        state: v1::GameState::Active.into(),
        seat: 0,
        seats: vec![
            v1::Seat {
                joined: true,
                name: b"Asha".to_vec(),
                score: 0,
            },
            v1::Seat {
                joined: true,
                name: b"Ben".to_vec(),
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

/// Reads a view of the test game with the test ruleset and plain names.
pub fn table(view: &v1::GameView) -> Table {
    Table::read(view, &GAME_ID, &small_ruleset(), &plain_name).expect("the view is a game")
}

/// Why a view of the test game is refused.
pub fn refused(view: &v1::GameView) -> ViewError {
    Table::read(view, &GAME_ID, &small_ruleset(), &plain_name)
        .err()
        .expect("the view is refused")
}

/// The bytes of a move's message.
pub fn move_bytes(mv: &Move) -> Vec<u8> {
    v1::Move::try_from(mv)
        .expect("the move fits the wire")
        .encode_to_vec()
}

/// The bytes of the message of a placement.
pub fn placement_bytes(placements: &[Placement]) -> Vec<u8> {
    move_bytes(&Move::Place(placements.to_vec()))
}

/// The preview a table gives for the bytes of a move, read back from its
/// bytes; with [`small_words`] or with no word list.
pub fn preview_of(table: &Table, mv: &[u8], with_words: bool) -> v1::MovePreview {
    let words = small_words();
    let bytes = table.preview_bytes(mv, with_words.then_some(&words));
    v1::MovePreview::decode(bytes.as_slice()).expect("the preview bytes are a preview")
}
