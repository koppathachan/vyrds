//! What a person types on their turn.

mod error;

use vyrds_rules::{Cell, Tile};

pub use error::CommandError;

/// The text `help` prints.
pub const HELP: &str = "\
Commands:
  place <cell> <across|down> <WORD>
      Put tiles on the board, as in: place F8 across HORN
      WORD is the whole word as it will read, with the letters already on
      the board. A letter typed in lower case is played from a blank.
  exchange <TILES>
      Swap tiles with the bag, as in: exchange AE?   (? is a blank)
  pass
      Give up the turn.
  resign
      Give up the game. It ends for everyone, and you cannot win it.
  help
      Show this text.
Short forms: p for place, x for exchange, a for across, d for down.
";

/// One typed line, understood.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Command {
    Place {
        /// The first cell of the word.
        start: Cell,
        /// True along the row, false down the column.
        across: bool,
        /// The whole word as typed: a lower-case letter is a blank.
        word: String,
    },
    Exchange(Vec<Tile>),
    Pass,
    Resign,
    Help,
}

/// Reads one typed line. Keywords are matched without regard to case.
pub fn parse(line: &str) -> Result<Command, CommandError> {
    let mut parts = line.split_whitespace();
    let Some(keyword) = parts.next() else {
        return Err(CommandError::Empty);
    };
    let rest: Vec<&str> = parts.collect();
    match keyword.to_lowercase().as_str() {
        "place" | "p" => place(&rest),
        "exchange" | "x" => exchange(&rest),
        "pass" => alone(keyword, &rest, Command::Pass),
        "resign" => alone(keyword, &rest, Command::Resign),
        "help" => alone(keyword, &rest, Command::Help),
        _ => Err(CommandError::Unknown {
            keyword: keyword.to_owned(),
        }),
    }
}

fn place(rest: &[&str]) -> Result<Command, CommandError> {
    let [cell, direction, word] = rest else {
        return Err(CommandError::PlaceUsage);
    };
    let start = Cell::from_name(cell).ok_or_else(|| CommandError::BadCell {
        name: (*cell).to_owned(),
    })?;
    let across = match direction.to_lowercase().as_str() {
        "across" | "a" => true,
        "down" | "d" => false,
        _ => {
            return Err(CommandError::BadDirection {
                direction: (*direction).to_owned(),
            });
        }
    };
    if let Some(symbol) = word.chars().find(|symbol| !symbol.is_alphabetic()) {
        return Err(CommandError::BadLetter { symbol });
    }
    Ok(Command::Place {
        start,
        across,
        word: (*word).to_owned(),
    })
}

fn exchange(rest: &[&str]) -> Result<Command, CommandError> {
    if rest.is_empty() {
        return Err(CommandError::ExchangeUsage);
    }
    let mut tiles = Vec::new();
    for symbol in rest.iter().flat_map(|part| part.chars()) {
        if symbol == '?' {
            tiles.push(Tile::Blank);
        } else if symbol.is_alphabetic() {
            tiles.extend(symbol.to_uppercase().map(Tile::Letter));
        } else {
            return Err(CommandError::BadTile { symbol });
        }
    }
    Ok(Command::Exchange(tiles))
}

fn alone(keyword: &str, rest: &[&str], command: Command) -> Result<Command, CommandError> {
    if rest.is_empty() {
        Ok(command)
    } else {
        Err(CommandError::Extra {
            keyword: keyword.to_lowercase(),
        })
    }
}
