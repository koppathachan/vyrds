#![allow(
    dead_code,
    clippy::unwrap_used,
    clippy::expect_used,
    reason = "shared test helpers"
)]

use std::io::{Cursor, ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

use tempfile::TempDir;
use vyrds_cli::LaunchError;
use vyrds_cli::table::CLEAR_SCREEN;
use vyrds_rules::{Game, Ruleset, Seed, Tile};

/// The files outside this crate that its tests read. A test reaches them
/// only through [`outside`], so this list cannot drift from what is read.
const OUTSIDE_PATHS: [&str; 4] = [
    "data/classic.json",
    "data/test-words.txt",
    SHIPPED_WORDS,
    SHIPPED_WORDS_HASH,
];

/// The compiled word list the terminal game reads by default.
pub const SHIPPED_WORDS: &str = "data/words/vyrds-words-1.vwl";

/// The hash file beside it: 64 hex digits, two spaces and the file name.
pub const SHIPPED_WORDS_HASH: &str = "data/words/vyrds-words-1.vwl.sha256";

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .expect("the crate sits two folders below the repository root")
        .to_owned()
}

/// The full path of a declared file outside this crate.
pub fn outside(path: &str) -> PathBuf {
    assert!(
        OUTSIDE_PATHS.contains(&path),
        "{path} is not a declared outside path of the vyrds-cli tests"
    );
    repo_root().join(path)
}

pub fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(name)
}

pub fn text(path: &Path) -> String {
    path.to_str().expect("the path is text").to_owned()
}

pub fn classic() -> Ruleset {
    vyrds_ruleset_file::load(&outside("data/classic.json")).expect("the classic file loads")
}

pub fn small() -> Ruleset {
    vyrds_ruleset_file::load(&fixture("small.json")).expect("the small fixture loads")
}

/// The options that start a game on the small fixture ruleset and word list.
pub fn small_game(seed: &Seed) -> Vec<String> {
    vec![
        "--ruleset".to_owned(),
        text(&fixture("small.json")),
        "--words".to_owned(),
        text(&fixture("small-words.txt")),
        "--seed".to_owned(),
        seed_hex(seed),
    ]
}

/// The options that start a game on the shipped classic ruleset and the
/// tiny test word list.
pub fn classic_game(seed: &Seed) -> Vec<String> {
    vec![
        "--ruleset".to_owned(),
        text(&outside("data/classic.json")),
        "--words".to_owned(),
        text(&outside("data/test-words.txt")),
        "--seed".to_owned(),
        seed_hex(seed),
    ]
}

/// The options that start a game on the shipped classic ruleset and the
/// shipped compiled word list.
pub fn real_game(seed: &Seed) -> Vec<String> {
    vec![
        "--ruleset".to_owned(),
        text(&outside("data/classic.json")),
        "--words".to_owned(),
        text(&outside(SHIPPED_WORDS)),
        "--seed".to_owned(),
        seed_hex(seed),
    ]
}

/// The 64 hex digits in the hash file of the shipped compiled word list.
pub fn shipped_words_hash() -> String {
    let hash_file =
        std::fs::read_to_string(outside(SHIPPED_WORDS_HASH)).expect("the hash file is read");
    let (hex, _) = hash_file
        .split_once("  ")
        .expect("the hash file holds a hash, two spaces and a file name");
    assert_eq!(hex.len(), 64, "{hex}");
    assert!(
        hex.chars()
            .all(|digit| digit.is_ascii_digit() || ('a'..='f').contains(&digit)),
        "{hex}"
    );
    hex.to_owned()
}

/// A fresh, empty folder for one test, under Cargo's folder for test files.
/// Its name is its own, so two test runs at once never share it, and it is
/// removed when the value is dropped.
pub fn work_folder() -> TempDir {
    tempfile::Builder::new()
        .prefix("vyrds-cli-")
        .tempdir_in(env!("CARGO_TARGET_TMPDIR"))
        .expect("the work folder is made")
}

/// What people type, one turn after another: each turn is an Enter to take
/// the seat, then its lines.
pub fn script(turns: &[&[&str]]) -> String {
    let mut typed = String::new();
    for turn in turns {
        typed.push('\n');
        for line in *turn {
            typed.push_str(line);
            typed.push('\n');
        }
    }
    typed
}

/// Turns in which everyone passes, `turns` of them.
pub fn passes(turns: usize) -> String {
    "\npass\n".repeat(turns)
}

/// Runs the terminal game inside the test, with the typed text as its input.
pub fn launch(args: &[String], typed: &str) -> (Result<(), LaunchError>, String) {
    let mut output = Vec::new();
    let outcome = vyrds_cli::run(args, Cursor::new(typed.as_bytes()), &mut output);
    (
        outcome,
        String::from_utf8(output).expect("the output is text"),
    )
}

/// Runs the built `vyrds` program in `folder`, with the typed text on its
/// standard input.
pub fn program_in(folder: &Path, args: &[String], typed: &str) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_vyrds"))
        .args(args)
        .current_dir(folder)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("the program starts");
    let fed = child
        .stdin
        .take()
        .expect("the program has an input")
        .write_all(typed.as_bytes());
    if let Err(error) = fed {
        assert_eq!(
            error.kind(),
            ErrorKind::BrokenPipe,
            "the program reads its input, or ends before it does"
        );
    }
    child.wait_with_output().expect("the program ends")
}

pub fn program(args: &[String], typed: &str) -> Output {
    program_in(Path::new(env!("CARGO_MANIFEST_DIR")), args, typed)
}

/// Runs the program from the repository root, where its default files are.
pub fn program_with_default_files(args: &[String], typed: &str) -> Output {
    for path in OUTSIDE_PATHS {
        assert!(outside(path).is_file(), "{path} is missing");
    }
    program_in(&repo_root(), args, typed)
}

pub fn stdout(output: &Output) -> String {
    String::from_utf8(output.stdout.clone()).expect("the output is text")
}

pub fn stderr(output: &Output) -> String {
    String::from_utf8(output.stderr.clone()).expect("the error output is text")
}

/// The screens of a game: the output split where the screen is cleared.
pub fn screens(output: &str) -> Vec<&str> {
    output.split(CLEAR_SCREEN).skip(1).collect()
}

pub fn seed(number: u64) -> Seed {
    let mut bytes = [0u8; 32];
    bytes[..8].copy_from_slice(&number.to_le_bytes());
    Seed(bytes)
}

pub fn seed_hex(seed: &Seed) -> String {
    seed.0.iter().map(|byte| format!("{byte:02x}")).collect()
}

/// A player's rack as sorted text, `?` for a blank.
pub fn rack_text(game: &Game, player: usize) -> String {
    let mut symbols: Vec<char> = game
        .rack(player)
        .expect("the player exists")
        .iter()
        .map(|tile| match tile {
            Tile::Letter(letter) => *letter,
            Tile::Blank => '?',
        })
        .collect();
    symbols.sort_unstable();
    symbols.into_iter().collect()
}

fn sorted_text(text: &str) -> String {
    let mut symbols: Vec<char> = text.chars().collect();
    symbols.sort_unstable();
    symbols.into_iter().collect()
}

/// True when the player's rack holds every tile of `wanted`, counting repeats.
pub fn holds(game: &Game, player: usize, wanted: &str) -> bool {
    let mut rack: Vec<char> = rack_text(game, player).chars().collect();
    wanted.chars().all(|symbol| {
        rack.iter()
            .position(|held| *held == symbol)
            .map(|position| rack.swap_remove(position))
            .is_some()
    })
}

/// A fresh classic game for two from a seed.
pub fn game(seed: &Seed) -> Game {
    Game::new(classic(), 2, *seed).expect("the game starts")
}

/// The first numbered seed whose fresh game fits `wanted`.
pub fn seed_where(ruleset: &Ruleset, players: usize, wanted: impl Fn(&Game) -> bool) -> Seed {
    (0..1_000_000)
        .map(seed)
        .find(|seed| {
            let game = Game::new(ruleset.clone(), players, *seed).expect("the game starts");
            wanted(&game)
        })
        .expect("a seed whose opening racks fit")
}

/// A seed that deals exactly these opening racks, one text per player.
pub fn seed_for_racks(ruleset: &Ruleset, racks: &[&str]) -> Seed {
    seed_where(ruleset, racks.len(), |game| {
        racks
            .iter()
            .enumerate()
            .all(|(player, rack)| rack_text(game, player) == sorted_text(rack))
    })
}

/// The seed of the small fixture game in which the first person holds
/// C, A, T, O and the second A, T, N and the blank.
pub fn small_seed() -> Seed {
    seed_for_racks(&small(), &["CATO", "ATN?"])
}
