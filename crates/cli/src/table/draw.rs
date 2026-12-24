use std::io::{self, Write};

use vyrds_lexicon::ListId;
use vyrds_rules::{Cell, CellBonus, Game, PlacedTile, Seed, Tile};

const PLAIN: char = '.';
const LETTER_TWICE: char = '\'';
const LETTER_THRICE: char = '"';
const WORD_TWICE: char = '-';
const WORD_THRICE: char = '=';
const OTHER_BONUS: char = '*';

/// What the person to move sees: board, scores, bag and their own rack.
pub(super) fn turn(output: &mut impl Write, game: &Game, player: usize) -> io::Result<()> {
    board(output, game)?;
    write!(output, "Scores:")?;
    scores(output, game.scores())?;
    writeln!(output, "Bag: {} tiles", game.bag().len())?;
    let rack: Vec<String> = game
        .rack(player)
        .unwrap_or_default()
        .iter()
        .map(|tile| match tile {
            Tile::Letter(letter) => letter.to_string(),
            Tile::Blank => "?".to_owned(),
        })
        .collect();
    writeln!(output, "Player {}'s rack: {}", player + 1, rack.join(" "))
}

/// The last screen: how the game ended, the final scores, who won, and what
/// replays the game: the word list it was judged by and the seed, which is
/// safe to show now.
pub(super) fn ending(
    output: &mut impl Write,
    game: &Game,
    seed: &Seed,
    word_list: Option<&ListId>,
) -> io::Result<()> {
    let Some(result) = game.result() else {
        return Ok(());
    };
    match (result.resigned, result.went_out) {
        (Some(player), _) => {
            writeln!(output, "The game is over: Player {} resigned.", player + 1)?;
        }
        (None, Some(player)) => {
            writeln!(output, "The game is over: Player {} went out.", player + 1)?;
        }
        (None, None) => writeln!(
            output,
            "The game is over: every player passed twice in a row."
        )?,
    }
    board(output, game)?;
    write!(output, "Final scores, unplayed tiles counted:")?;
    scores(output, &result.final_scores)?;
    let winners: Vec<String> = result
        .winners
        .iter()
        .map(|player| format!("Player {}", player + 1))
        .collect();
    match winners.as_slice() {
        [winner] => writeln!(output, "Winner: {winner}")?,
        shared => writeln!(output, "Shared win: {}", shared.join(" and "))?,
    }
    match word_list {
        Some(id) => writeln!(
            output,
            "Word list: version {}, sha256 {}",
            id.version,
            id.hash_hex()
        )?,
        None => writeln!(output, "Word list: a plain text list, which has no version")?,
    }
    write!(output, "Seed: ")?;
    for byte in seed.0 {
        write!(output, "{byte:02x}")?;
    }
    writeln!(output)
}

fn scores(output: &mut impl Write, scores: &[i32]) -> io::Result<()> {
    for (player, score) in scores.iter().enumerate() {
        write!(output, "   Player {}: {score}", player + 1)?;
    }
    writeln!(output)
}

fn board(output: &mut impl Write, game: &Game) -> io::Result<()> {
    let board = game.board();
    let ruleset = game.ruleset();
    let labels: Vec<String> = (0..board.cols()).map(column_label).collect();
    let cell_width = labels.iter().map(String::len).max().unwrap_or(1);
    let row_width = board.rows().to_string().len();
    let mut other_bonus = false;

    write!(output, "{:row_width$}", "")?;
    for label in &labels {
        write!(output, "  {label:>cell_width$}")?;
    }
    writeln!(output)?;
    for row in 0..board.rows() {
        write!(output, "{:>row_width$}", row + 1)?;
        for col in 0..board.cols() {
            let cell = Cell::new(row, col);
            let symbol = match board.get(cell) {
                Some(PlacedTile::Letter(letter)) => letter,
                Some(PlacedTile::Blank(letter)) => letter.to_lowercase().next().unwrap_or(letter),
                None => {
                    let symbol = ruleset.bonus(cell).map_or(PLAIN, bonus_symbol);
                    other_bonus |= symbol == OTHER_BONUS;
                    symbol
                }
            };
            write!(output, "  {symbol:>cell_width$}")?;
        }
        writeln!(output)?;
    }
    write!(
        output,
        "Key: {LETTER_TWICE} letter x2   {LETTER_THRICE} letter x3   \
         {WORD_TWICE} word x2   {WORD_THRICE} word x3"
    )?;
    if other_bonus {
        write!(output, "   {OTHER_BONUS} another bonus")?;
    }
    writeln!(output, "   lower case: a blank")
}

fn bonus_symbol(bonus: CellBonus) -> char {
    match (bonus.letter, bonus.word) {
        (1, 1) => PLAIN,
        (2, 1) => LETTER_TWICE,
        (3, 1) => LETTER_THRICE,
        (1, 2) => WORD_TWICE,
        (1, 3) => WORD_THRICE,
        _ => OTHER_BONUS,
    }
}

/// The letters of a column, as the rules crate names cells.
fn column_label(col: usize) -> String {
    Cell::new(0, col)
        .to_string()
        .trim_end_matches(|symbol: char| symbol.is_ascii_digit())
        .to_owned()
}
