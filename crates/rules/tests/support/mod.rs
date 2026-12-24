#![allow(
    dead_code,
    clippy::unwrap_used,
    clippy::expect_used,
    reason = "shared test helpers"
)]

pub mod cases;
pub mod reference;
pub mod refusals;

use std::cell::RefCell;
use std::collections::BTreeSet;

use vyrds_rules::{
    Board, Cell, CellBonus, Game, LetterSpec, Lexicon, Move, PlacedTile, Placement, Ruleset,
    RulesetSpec, Seed, Tile,
};

/// The board of `data/classic.json`, row by row. `.` is a plain cell, `l` and
/// `L` multiply the letter by 2 and 3, `w` and `W` multiply the word by 2 and 3.
pub const CLASSIC_ROWS: [&str; 15] = [
    "W..l...W...l..W",
    ".w...L...L...w.",
    "..w...l.l...w..",
    "l..w...l...w..l",
    "....w.....w....",
    ".L...L...L...L.",
    "..l...l.l...l..",
    "W..l...w...l..W",
    "..l...l.l...l..",
    ".L...L...L...L.",
    "....w.....w....",
    "l..w...l...w..l",
    "..w...l.l...w..",
    ".w...L...L...w.",
    "W..l...W...l..W",
];

/// The letters of `data/classic.json` in file order: letter, count, points.
pub const CLASSIC_LETTERS: [(char, u32, u32); 26] = [
    ('A', 9, 1),
    ('B', 2, 3),
    ('C', 2, 3),
    ('D', 4, 2),
    ('E', 12, 1),
    ('F', 2, 4),
    ('G', 3, 2),
    ('H', 2, 4),
    ('I', 9, 1),
    ('J', 1, 8),
    ('K', 1, 5),
    ('L', 4, 1),
    ('M', 2, 3),
    ('N', 6, 1),
    ('O', 8, 1),
    ('P', 2, 3),
    ('Q', 1, 10),
    ('R', 6, 1),
    ('S', 4, 1),
    ('T', 6, 1),
    ('U', 4, 1),
    ('V', 2, 4),
    ('W', 2, 4),
    ('X', 1, 8),
    ('Y', 2, 4),
    ('Z', 1, 10),
];

pub const CLASSIC_BLANKS: u32 = 2;
pub const CLASSIC_RACK_SIZE: usize = 7;
pub const CLASSIC_ALL_TILES_BONUS: u32 = 50;

pub fn bonus(symbol: char) -> CellBonus {
    match symbol {
        '.' => CellBonus { letter: 1, word: 1 },
        'l' => CellBonus { letter: 2, word: 1 },
        'L' => CellBonus { letter: 3, word: 1 },
        'w' => CellBonus { letter: 1, word: 2 },
        'W' => CellBonus { letter: 1, word: 3 },
        other => panic!("unknown cell symbol {other:?}"),
    }
}

pub fn grid(rows: &[&str]) -> Vec<Vec<CellBonus>> {
    rows.iter()
        .map(|row| row.chars().map(bonus).collect())
        .collect()
}

pub fn plain_grid(rows: usize, cols: usize) -> Vec<Vec<CellBonus>> {
    vec![vec![CellBonus { letter: 1, word: 1 }; cols]; rows]
}

pub fn letters(list: &[(char, u32, u32)]) -> Vec<LetterSpec> {
    list.iter()
        .map(|&(letter, count, points)| LetterSpec {
            letter,
            count,
            points,
        })
        .collect()
}

pub fn classic_spec() -> RulesetSpec {
    RulesetSpec {
        board: grid(&CLASSIC_ROWS),
        letters: letters(&CLASSIC_LETTERS),
        blanks: CLASSIC_BLANKS,
        rack_size: CLASSIC_RACK_SIZE,
        all_tiles_bonus: CLASSIC_ALL_TILES_BONUS,
    }
}

pub fn classic() -> Ruleset {
    Ruleset::new(classic_spec()).expect("the classic ruleset is valid")
}

/// A square board with no bonus cell and the given tile set.
pub fn small_ruleset(
    size: usize,
    tiles: &[(char, u32, u32)],
    blanks: u32,
    rack_size: usize,
    all_tiles_bonus: u32,
) -> Ruleset {
    Ruleset::new(RulesetSpec {
        board: plain_grid(size, size),
        letters: letters(tiles),
        blanks,
        rack_size,
        all_tiles_bonus,
    })
    .expect("the test ruleset is valid")
}

pub fn cell(name: &str) -> Cell {
    Cell::from_name(name).unwrap_or_else(|| panic!("{name} is not a cell name"))
}

/// `count` cells in a line from `start`, along the row or down the column.
pub fn cells(start: &str, across: bool, count: usize) -> Vec<Cell> {
    let first = cell(start);
    (0..count)
        .map(|step| {
            if across {
                Cell::new(first.row, first.col + step)
            } else {
                Cell::new(first.row + step, first.col)
            }
        })
        .collect()
}

/// An upper-case symbol is a letter tile; a lower-case one is a blank that
/// stands for that letter.
pub fn placed(symbol: char) -> PlacedTile {
    if symbol.is_lowercase() {
        PlacedTile::Blank(symbol.to_uppercase().next().expect("an upper-case form"))
    } else {
        PlacedTile::Letter(symbol)
    }
}

fn line(start: &str, across: bool, word: &str) -> Vec<Placement> {
    cells(start, across, word.chars().count())
        .into_iter()
        .zip(word.chars())
        .map(|(cell, symbol)| Placement {
            cell,
            tile: placed(symbol),
        })
        .collect()
}

pub fn across(start: &str, word: &str) -> Vec<Placement> {
    line(start, true, word)
}

pub fn down(start: &str, word: &str) -> Vec<Placement> {
    line(start, false, word)
}

pub fn at(tiles: &[(&str, char)]) -> Vec<Placement> {
    tiles
        .iter()
        .map(|&(name, symbol)| Placement {
            cell: cell(name),
            tile: placed(symbol),
        })
        .collect()
}

pub fn board_with(ruleset: &Ruleset, turns: &[Vec<Placement>]) -> Board {
    let mut board = Board::empty(ruleset);
    for placement in turns.iter().flatten() {
        board
            .put(ruleset, *placement)
            .expect("the tile fits the board");
    }
    board
}

/// The five turns of the example game on the publisher's rules sheet.
pub fn example_turns() -> Vec<Vec<Placement>> {
    vec![
        across("F8", "HORN"),
        at(&[("H6", 'F'), ("H7", 'A'), ("H9", 'M')]),
        across("F10", "PASTE"),
        at(&[("I9", 'O'), ("J9", 'B')]),
        across("E11", "BIT"),
    ]
}

/// The board after the first `turns` turns of the example game.
pub fn example_board(ruleset: &Ruleset, turns: usize) -> Board {
    board_with(ruleset, &example_turns()[..turns])
}

pub fn word_list(words: &[&str]) -> BTreeSet<String> {
    words.iter().map(|word| (*word).to_owned()).collect()
}

/// A lexicon that accepts every word.
pub struct AnyWord;

impl Lexicon for AnyWord {
    fn contains(&self, _word: &str) -> bool {
        true
    }
}

/// A lexicon that refuses every word.
pub struct NoWord;

impl Lexicon for NoWord {
    fn contains(&self, _word: &str) -> bool {
        false
    }
}

/// A lexicon that remembers every word it was asked for.
pub struct Recording {
    words: BTreeSet<String>,
    asked: RefCell<Vec<String>>,
}

impl Recording {
    pub fn new(words: &[&str]) -> Recording {
        Recording {
            words: word_list(words),
            asked: RefCell::new(Vec::new()),
        }
    }

    pub fn asked(&self) -> Vec<String> {
        self.asked.borrow().clone()
    }
}

impl Lexicon for Recording {
    fn contains(&self, word: &str) -> bool {
        self.asked.borrow_mut().push(word.to_owned());
        self.words.contains(word)
    }
}

/// A seed whose first eight bytes are `number`, little-endian.
pub fn seed(number: u64) -> Seed {
    let mut bytes = [0u8; 32];
    bytes[..8].copy_from_slice(&number.to_le_bytes());
    Seed(bytes)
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

pub fn game_where(ruleset: &Ruleset, players: usize, wanted: impl Fn(&Game) -> bool) -> Game {
    let seed = seed_where(ruleset, players, wanted);
    Game::new(ruleset.clone(), players, seed).expect("the game starts")
}

/// A fresh game whose opening racks are exactly these, one text per player,
/// in any order within a rack. `?` is a blank.
pub fn game_with_racks(ruleset: &Ruleset, racks: &[&str]) -> Game {
    game_where(ruleset, racks.len(), |game| {
        racks
            .iter()
            .enumerate()
            .all(|(player, rack)| rack_text(game, player) == sorted_text(rack))
    })
}

pub fn tile_symbol(tile: Tile) -> char {
    match tile {
        Tile::Letter(letter) => letter,
        Tile::Blank => '?',
    }
}

/// Tiles as text in the order given, `?` for a blank.
pub fn tiles_text(tiles: &[Tile]) -> String {
    tiles.iter().copied().map(tile_symbol).collect()
}

pub fn sorted_text(text: &str) -> String {
    let mut symbols: Vec<char> = text.chars().collect();
    symbols.sort_unstable();
    symbols.into_iter().collect()
}

/// A player's rack as sorted text.
pub fn rack_text(game: &Game, player: usize) -> String {
    sorted_text(&tiles_text(game.rack(player).expect("the player exists")))
}

pub fn sorted(tiles: &[Tile]) -> Vec<Tile> {
    let mut tiles = tiles.to_vec();
    tiles.sort_unstable();
    tiles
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

/// A placement of the first tiles of the player's rack on these cells. A
/// blank is played as the first letter of the ruleset.
pub fn from_rack(game: &Game, player: usize, cells: &[Cell]) -> Move {
    let stand_in = game
        .ruleset()
        .letters()
        .first()
        .expect("the ruleset has a letter")
        .letter;
    let rack = game.rack(player).expect("the player exists");
    assert!(cells.len() <= rack.len(), "the rack is too short");
    Move::Place(
        cells
            .iter()
            .zip(rack)
            .map(|(cell, tile)| Placement {
                cell: *cell,
                tile: match tile {
                    Tile::Letter(letter) => PlacedTile::Letter(*letter),
                    Tile::Blank => PlacedTile::Blank(stand_in),
                },
            })
            .collect(),
    )
}

/// Plays a move for the player to move with a lexicon that accepts every
/// word, and returns it as it would be stored.
pub fn play(game: &mut Game, mv: Move) -> (usize, Move) {
    let player = game.to_move();
    game.apply(player, &mv, &AnyWord)
        .unwrap_or_else(|error| panic!("player {player}'s move is refused: {error}"));
    (player, mv)
}

/// Plays the first tiles of the mover's rack on these cells.
pub fn play_from_rack(game: &mut Game, cells: &[Cell]) -> (usize, Move) {
    let mv = from_rack(game, game.to_move(), cells);
    play(game, mv)
}

/// Resigns for a player, whoever's turn it is, and returns the move as it
/// would be stored.
pub fn resign(game: &mut Game, player: usize) -> (usize, Move) {
    game.apply(player, &Move::Resign, &AnyWord)
        .unwrap_or_else(|error| panic!("player {player}'s resignation is refused: {error}"));
    (player, Move::Resign)
}

/// Twelve lines that can be played in this order on the classic board with
/// any tiles: eight of 7 tiles, then four of 6. They take 80 tiles in all.
pub fn classic_lines() -> Vec<Vec<Cell>> {
    vec![
        cells("B8", true, 7),
        cells("H9", false, 7),
        cells("H1", false, 7),
        cells("I8", true, 7),
        cells("A1", true, 7),
        cells("I1", true, 7),
        cells("A15", true, 7),
        cells("I15", true, 7),
        cells("A2", false, 6),
        cells("O2", false, 6),
        cells("A9", false, 6),
        cells("O9", false, 6),
    ]
}

/// Passes for the player to move, `times` times in a row.
pub fn pass(game: &mut Game, times: usize) {
    for _ in 0..times {
        play(game, Move::Pass);
    }
}

/// The 32-bit little-endian words of a keystream given as hex.
pub fn le_words(hex: &str) -> Vec<u32> {
    let bytes: Vec<u8> = (0..hex.len())
        .step_by(2)
        .map(|at| u8::from_str_radix(&hex[at..at + 2], 16).expect("a hex byte"))
        .collect();
    bytes
        .as_chunks::<4>()
        .0
        .iter()
        .map(|chunk| u32::from_le_bytes(*chunk))
        .collect()
}

/// A classic two-player game of 12 accepted moves, ten placements with an
/// exchange and a pass among them, with its seed and its moves as stored.
pub fn stored_game() -> (Seed, Game, Vec<(usize, Move)>) {
    let seed = seed(42);
    let mut game = Game::new(classic(), 2, seed).expect("the game starts");
    let lines = classic_lines();
    let mut moves = Vec::new();
    for line in &lines[..2] {
        moves.push(play_from_rack(&mut game, line));
    }
    let three = game.rack(0).expect("player 0 exists")[..3].to_vec();
    moves.push(play(&mut game, Move::Exchange(three)));
    moves.push(play(&mut game, Move::Pass));
    for line in &lines[2..10] {
        moves.push(play_from_rack(&mut game, line));
    }
    (seed, game, moves)
}

pub fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}
