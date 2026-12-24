//! Scoring: the words a placement forms and what they are worth.

use crate::board::{Board, Cell, FormedWord, PlacedTile, Placement, PlacementError, words_formed};
use crate::lexicon::Lexicon;
use crate::ruleset::Ruleset;

/// One word of a placement with its score, multipliers included.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScoredWord {
    pub word: String,
    /// The first cell of the word: its leftmost or its topmost.
    pub start: Cell,
    /// True when the word reads along a row, false when down a column.
    pub across: bool,
    pub score: u32,
}

/// What a placement is worth: its words and its score.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Play {
    /// The word along the placement's line first, then the crossing words.
    pub words: Vec<ScoredWord>,
    /// The sum of the word scores, plus the all-tiles bonus when earned.
    pub score: u32,
}

/// Scores a proposed placement against a board, or says why it is refused.
///
/// Nothing is changed, and no bag and no rack is needed, so a caller that
/// holds only the board can preview a move. A played move is scored by this
/// same function. The board must have been filled under the same ruleset.
pub fn evaluate(
    board: &Board,
    ruleset: &Ruleset,
    placements: &[Placement],
    lexicon: &dyn Lexicon,
) -> Result<Play, PlacementError> {
    let formed = words_formed(board, ruleset, placements, lexicon)?;
    let words: Vec<ScoredWord> = formed
        .iter()
        .map(|word| ScoredWord {
            word: word.text(),
            start: word.start,
            across: word.across,
            score: word_score(ruleset, word),
        })
        .collect();
    let mut score = words
        .iter()
        .fold(0u32, |sum, word| sum.saturating_add(word.score));
    if placements.len() == ruleset.rack_size() {
        score = score.saturating_add(ruleset.all_tiles_bonus());
    }
    Ok(Play { words, score })
}

fn word_score(ruleset: &Ruleset, word: &FormedWord) -> u32 {
    let mut sum = 0u32;
    let mut multiplier = 1u32;
    for tile in &word.tiles {
        let mut points = match tile.tile {
            PlacedTile::Letter(letter) => ruleset.points(letter).unwrap_or(0),
            PlacedTile::Blank(_) => 0,
        };
        if tile.new
            && let Some(bonus) = ruleset.bonus(tile.cell)
        {
            points = points.saturating_mul(bonus.letter);
            multiplier = multiplier.saturating_mul(bonus.word);
        }
        sum = sum.saturating_add(points);
    }
    sum.saturating_mul(multiplier)
}
