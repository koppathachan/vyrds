use vyrds_rules::{Cell, CellBonus, LetterSpec, Ruleset, RulesetSpec};

use super::{ConvertError, from_wire, one_letter, to_wire};
use crate::v1;

impl From<CellBonus> for v1::CellBonus {
    fn from(bonus: CellBonus) -> v1::CellBonus {
        v1::CellBonus {
            letter: bonus.letter,
            word: bonus.word,
        }
    }
}

impl From<v1::CellBonus> for CellBonus {
    fn from(message: v1::CellBonus) -> CellBonus {
        CellBonus {
            letter: message.letter,
            word: message.word,
        }
    }
}

impl From<LetterSpec> for v1::LetterSpec {
    fn from(spec: LetterSpec) -> v1::LetterSpec {
        v1::LetterSpec {
            letter: spec.letter.to_string(),
            count: spec.count,
            points: spec.points,
        }
    }
}

impl TryFrom<&v1::LetterSpec> for LetterSpec {
    type Error = ConvertError;

    fn try_from(message: &v1::LetterSpec) -> Result<LetterSpec, ConvertError> {
        Ok(LetterSpec {
            letter: one_letter(&message.letter)?,
            count: message.count,
            points: message.points,
        })
    }
}

impl TryFrom<&RulesetSpec> for v1::Ruleset {
    type Error = ConvertError;

    fn try_from(spec: &RulesetSpec) -> Result<v1::Ruleset, ConvertError> {
        Ok(v1::Ruleset {
            board: spec
                .board
                .iter()
                .map(|row| v1::BoardRow {
                    cells: row.iter().copied().map(v1::CellBonus::from).collect(),
                })
                .collect(),
            letters: spec
                .letters
                .iter()
                .copied()
                .map(v1::LetterSpec::from)
                .collect(),
            blanks: spec.blanks,
            rack_size: to_wire(spec.rack_size, "rack_size")?,
            all_tiles_bonus: spec.all_tiles_bonus,
        })
    }
}

impl TryFrom<&Ruleset> for v1::Ruleset {
    type Error = ConvertError;

    fn try_from(ruleset: &Ruleset) -> Result<v1::Ruleset, ConvertError> {
        let row_of = |row: usize| v1::BoardRow {
            cells: (0..ruleset.cols())
                .filter_map(|col| ruleset.bonus(Cell::new(row, col)))
                .map(v1::CellBonus::from)
                .collect(),
        };
        Ok(v1::Ruleset {
            board: (0..ruleset.rows()).map(row_of).collect(),
            letters: ruleset
                .letters()
                .iter()
                .copied()
                .map(v1::LetterSpec::from)
                .collect(),
            blanks: ruleset.blanks(),
            rack_size: to_wire(ruleset.rack_size(), "rack_size")?,
            all_tiles_bonus: ruleset.all_tiles_bonus(),
        })
    }
}

impl TryFrom<&v1::Ruleset> for RulesetSpec {
    type Error = ConvertError;

    /// The plain values of the message. They are not yet checked for being
    /// playable; converting to a [`Ruleset`] does that.
    fn try_from(message: &v1::Ruleset) -> Result<RulesetSpec, ConvertError> {
        Ok(RulesetSpec {
            board: message
                .board
                .iter()
                .map(|row| row.cells.iter().copied().map(CellBonus::from).collect())
                .collect(),
            letters: message
                .letters
                .iter()
                .map(LetterSpec::try_from)
                .collect::<Result<_, _>>()?,
            blanks: message.blanks,
            rack_size: from_wire(message.rack_size, "rack_size")?,
            all_tiles_bonus: message.all_tiles_bonus,
        })
    }
}

impl TryFrom<&v1::Ruleset> for Ruleset {
    type Error = ConvertError;

    /// The validated ruleset of the message.
    fn try_from(message: &v1::Ruleset) -> Result<Ruleset, ConvertError> {
        Ok(Ruleset::new(RulesetSpec::try_from(message)?)?)
    }
}
