//! The text of a ruleset file, read into plain values. Nothing here
//! touches a file.

mod error;

use std::collections::BTreeMap;

use serde::Deserialize;
use vyrds_rules::{CellBonus, LetterSpec, RulesetSpec};

pub use error::RulesetProblem;

const SUPPORTED_FORMAT: u64 = 1;

#[derive(Deserialize)]
struct Header {
    format: u64,
}

#[derive(Deserialize)]
struct Body {
    rack_size: usize,
    all_tiles_bonus: u32,
    board: BoardSection,
    tiles: TileSection,
}

#[derive(Deserialize)]
struct BoardSection {
    legend: BTreeMap<String, Multipliers>,
    rows: Vec<String>,
}

#[derive(Deserialize)]
struct Multipliers {
    letter: u32,
    word: u32,
}

#[derive(Deserialize)]
struct TileSection {
    blanks: u32,
    letters: Vec<LetterEntry>,
}

#[derive(Deserialize)]
struct LetterEntry {
    letter: String,
    count: u32,
    points: u32,
}

/// Turns the text of a ruleset file into plain values. The values are not
/// yet checked for being playable; `Ruleset::new` does that.
pub fn parse(text: &str) -> Result<RulesetSpec, RulesetProblem> {
    let header: Header = serde_json::from_str(text).map_err(RulesetProblem::BadJson)?;
    if header.format != SUPPORTED_FORMAT {
        return Err(RulesetProblem::UnsupportedFormat {
            found: header.format,
        });
    }
    let body: Body = serde_json::from_str(text).map_err(RulesetProblem::BadJson)?;

    let mut legend = BTreeMap::new();
    for (symbol, multipliers) in body.board.legend {
        let Some(key) = single_char(&symbol) else {
            return Err(RulesetProblem::LegendSymbol { symbol });
        };
        legend.insert(
            key,
            CellBonus {
                letter: multipliers.letter,
                word: multipliers.word,
            },
        );
    }
    let mut board = Vec::with_capacity(body.board.rows.len());
    for (row, symbols) in body.board.rows.iter().enumerate() {
        let cells = symbols
            .chars()
            .map(|symbol| {
                legend
                    .get(&symbol)
                    .copied()
                    .ok_or(RulesetProblem::UnknownSymbol { symbol, row })
            })
            .collect::<Result<Vec<CellBonus>, RulesetProblem>>()?;
        board.push(cells);
    }
    let mut letters = Vec::with_capacity(body.tiles.letters.len());
    for entry in body.tiles.letters {
        let Some(letter) = single_char(&entry.letter) else {
            return Err(RulesetProblem::Letter {
                letter: entry.letter,
            });
        };
        letters.push(LetterSpec {
            letter,
            count: entry.count,
            points: entry.points,
        });
    }
    Ok(RulesetSpec {
        board,
        letters,
        blanks: body.tiles.blanks,
        rack_size: body.rack_size,
        all_tiles_bonus: body.all_tiles_bonus,
    })
}

fn single_char(text: &str) -> Option<char> {
    let mut chars = text.chars();
    match (chars.next(), chars.next()) {
        (Some(only), None) => Some(only),
        _ => None,
    }
}
