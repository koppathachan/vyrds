//! The table: the turn loop of a hot-seat game and what it draws.
//!
//! People are numbered from 1 on screen; the rules crate counts from 0.

mod draw;
mod error;
mod layout;

use std::io::{self, BufRead, Write};

use vyrds_lexicon::ListId;
use vyrds_rules::{Game, Lexicon, Move, MoveError, Outcome, PlacementError, Ruleset, Seed, Tile};

use crate::command::{self, Command, CommandError};

pub use error::TableError;
pub use layout::{LayoutError, placements_for};

/// Clears the screen and puts the cursor at the top left.
pub const CLEAR_SCREEN: &str = "\x1b[2J\x1b[H";

enum Reply {
    Help,
    Accepted(String),
}

#[derive(Debug, thiserror::Error)]
enum Refusal {
    #[error("Not understood: {0}.")]
    Command(#[from] CommandError),
    #[error("Refused: {0}.")]
    Layout(#[from] LayoutError),
    #[error("Refused: {}.", reason(.0))]
    Move(#[from] MoveError),
}

/// Plays one game from the first turn until it ends or the input runs out,
/// and returns it as it stands.
///
/// Before each turn the screen is cleared and the person to move is asked to
/// press Enter, so the rack of the person before is gone when they sit down.
/// The seed is printed only once the game has ended, and with it the word
/// list the game was judged by: `word_list` is the identity of a compiled
/// list, and `None` says the words came from a plain text list.
pub fn play<R: BufRead, W: Write>(
    ruleset: Ruleset,
    players: usize,
    seed: Seed,
    lexicon: &dyn Lexicon,
    word_list: Option<ListId>,
    mut input: R,
    mut output: W,
) -> Result<Game, TableError> {
    let mut game = Game::new(ruleset, players, seed)?;
    let mut last_move: Option<String> = None;
    while game.result().is_none() {
        let player = game.to_move();
        write!(output, "{CLEAR_SCREEN}")?;
        if let Some(summary) = &last_move {
            writeln!(output, "{summary}")?;
        }
        writeln!(output, "Player {}: press Enter", player + 1)?;
        output.flush()?;
        if read_line(&mut input)?.is_none() {
            return leave(output, game);
        }
        draw::turn(&mut output, &game, player)?;
        let summary = loop {
            write!(output, "> ")?;
            output.flush()?;
            let Some(line) = read_line(&mut input)? else {
                return leave(output, game);
            };
            match take_turn(&mut game, player, &line, lexicon) {
                Ok(Reply::Accepted(summary)) => break summary,
                Ok(Reply::Help) => write!(output, "{}", command::HELP)?,
                Err(refusal) => writeln!(output, "{refusal}")?,
            }
        };
        last_move = Some(summary);
    }
    write!(output, "{CLEAR_SCREEN}")?;
    if let Some(summary) = &last_move {
        writeln!(output, "{summary}")?;
    }
    draw::ending(&mut output, &game, &seed, word_list.as_ref())?;
    output.flush()?;
    Ok(game)
}

fn leave<W: Write>(mut output: W, game: Game) -> Result<Game, TableError> {
    writeln!(output)?;
    writeln!(output, "The input ended before the game did. Goodbye.")?;
    output.flush()?;
    Ok(game)
}

/// One line of input without its line end, or `None` at the end of input.
/// Bytes that are not text are replaced, never refused.
fn read_line(input: &mut impl BufRead) -> io::Result<Option<String>> {
    let mut bytes = Vec::new();
    if input.read_until(b'\n', &mut bytes)? == 0 {
        return Ok(None);
    }
    Ok(Some(String::from_utf8_lossy(&bytes).trim().to_owned()))
}

fn take_turn(
    game: &mut Game,
    player: usize,
    line: &str,
    lexicon: &dyn Lexicon,
) -> Result<Reply, Refusal> {
    let mv = match command::parse(line)? {
        Command::Help => return Ok(Reply::Help),
        Command::Pass => Move::Pass,
        Command::Resign => Move::Resign,
        Command::Exchange(tiles) => Move::Exchange(tiles),
        Command::Place {
            start,
            across,
            word,
        } => Move::Place(placements_for(game.board(), start, across, &word)?),
    };
    let outcome = game.apply(player, &mv, lexicon)?;
    Ok(Reply::Accepted(summary(game, player, &mv, &outcome)))
}

fn summary(game: &Game, player: usize, mv: &Move, outcome: &Outcome) -> String {
    let name = player + 1;
    match outcome {
        Outcome::Passed => format!("Player {name} passed."),
        Outcome::Resigned => format!("Player {name} resigned."),
        Outcome::Exchanged { count } => {
            format!("Player {name} exchanged {}.", counted(*count, "tile"))
        }
        Outcome::Placed { play, .. } => {
            let words: Vec<String> = play
                .words
                .iter()
                .map(|word| format!("{} {}", word.word, word.score))
                .collect();
            let ruleset = game.ruleset();
            let placed = match mv {
                Move::Place(placements) => placements.len(),
                Move::Exchange(_) | Move::Pass | Move::Resign => 0,
            };
            let bonus = if placed == ruleset.rack_size() && ruleset.all_tiles_bonus() > 0 {
                format!(
                    ", with the all-tiles bonus of {}",
                    ruleset.all_tiles_bonus()
                )
            } else {
                String::new()
            };
            format!(
                "Player {name} played {}{bonus}, for {}.",
                words.join(", "),
                counted(usize::try_from(play.score).unwrap_or(usize::MAX), "point")
            )
        }
    }
}

fn counted(count: usize, noun: &str) -> String {
    if count == 1 {
        format!("1 {noun}")
    } else {
        format!("{count} {noun}s")
    }
}

/// A refusal of the rules crate in the words of the table.
fn reason(error: &MoveError) -> String {
    match error {
        MoveError::Placement(PlacementError::NotAWord { word }) => {
            format!("{word} is not in the word list")
        }
        MoveError::Placement(PlacementError::NoTiles) => {
            "that puts no new tile on the board".to_owned()
        }
        MoveError::NotInRack {
            tile: Tile::Letter(letter),
        } => format!("your rack does not hold {letter} that often"),
        MoveError::NotInRack { tile: Tile::Blank } => {
            "your rack does not hold a blank that often".to_owned()
        }
        other => other.to_string(),
    }
}
