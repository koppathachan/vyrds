use vyrds_rules::{Cell, GameResult, ScoredWord};

use super::{ConvertError, from_wire, to_wire};
use crate::v1;

impl TryFrom<&ScoredWord> for v1::ScoredWord {
    type Error = ConvertError;

    fn try_from(word: &ScoredWord) -> Result<v1::ScoredWord, ConvertError> {
        Ok(v1::ScoredWord {
            word: word.word.clone(),
            row: to_wire(word.start.row, "row")?,
            col: to_wire(word.start.col, "col")?,
            across: word.across,
            score: word.score,
        })
    }
}

impl TryFrom<&v1::ScoredWord> for ScoredWord {
    type Error = ConvertError;

    fn try_from(message: &v1::ScoredWord) -> Result<ScoredWord, ConvertError> {
        Ok(ScoredWord {
            word: message.word.clone(),
            start: Cell::new(
                from_wire(message.row, "row")?,
                from_wire(message.col, "col")?,
            ),
            across: message.across,
            score: message.score,
        })
    }
}

impl TryFrom<&GameResult> for v1::GameResult {
    type Error = ConvertError;

    fn try_from(result: &GameResult) -> Result<v1::GameResult, ConvertError> {
        Ok(v1::GameResult {
            final_scores: result.final_scores.clone(),
            winners: result
                .winners
                .iter()
                .map(|player| to_wire(*player, "winners"))
                .collect::<Result<_, _>>()?,
            went_out: result
                .went_out
                .map(|player| to_wire(player, "went_out"))
                .transpose()?,
            resigned: result
                .resigned
                .map(|player| to_wire(player, "resigned"))
                .transpose()?,
        })
    }
}

impl TryFrom<&v1::GameResult> for GameResult {
    type Error = ConvertError;

    /// The values of the message as they are. Whether they fit a game, such
    /// as a winner the game has no seat for, is for the reader to check.
    fn try_from(message: &v1::GameResult) -> Result<GameResult, ConvertError> {
        Ok(GameResult {
            final_scores: message.final_scores.clone(),
            winners: message
                .winners
                .iter()
                .map(|player| from_wire(*player, "winners"))
                .collect::<Result<_, _>>()?,
            went_out: message
                .went_out
                .map(|player| from_wire(player, "went_out"))
                .transpose()?,
            resigned: message
                .resigned
                .map(|player| from_wire(player, "resigned"))
                .transpose()?,
        })
    }
}
