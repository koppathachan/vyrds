//! Conversions between wire messages and the values of the rules and
//! lexicon crates, so that the server and the client read a message the
//! same way.
//!
//! They are `From` and `TryFrom` implementations. A wire message is
//! untrusted input: every conversion from one is checked and gives a
//! [`ConvertError`], and none panics.
//!
//! | Value | Message | To the wire | From the wire |
//! |---|---|---|---|
//! | `vyrds_rules::Tile` | `v1::Tile` | `From<Tile>` | `TryFrom<&v1::Tile>` |
//! | `vyrds_rules::Placement` | `v1::Placement` | `TryFrom<Placement>` | `TryFrom<&v1::Placement>` |
//! | `vyrds_rules::Move` | `v1::Move` | `TryFrom<&Move>` | `TryFrom<&v1::Move>` |
//! | `vyrds_rules::RulesetSpec` | `v1::Ruleset` | `TryFrom<&RulesetSpec>` | `TryFrom<&v1::Ruleset>` |
//! | `vyrds_rules::Ruleset` | `v1::Ruleset` | `TryFrom<&Ruleset>` | `TryFrom<&v1::Ruleset>`, validated |
//! | `vyrds_rules::ScoredWord` | `v1::ScoredWord` | `TryFrom<&ScoredWord>` | `TryFrom<&v1::ScoredWord>` |
//! | `vyrds_rules::GameResult` | `v1::GameResult` | `TryFrom<&GameResult>` | `TryFrom<&v1::GameResult>` |
//! | `vyrds_lexicon::ListId` | `v1::WordListId` | `From<ListId>` | `TryFrom<&v1::WordListId>` |

mod error;
mod moves;
mod outcome;
mod ruleset;
mod tiles;
mod word_list;

pub use error::ConvertError;

/// The one character of a letter field.
fn one_letter(text: &str) -> Result<char, ConvertError> {
    let mut chars = text.chars();
    match (chars.next(), chars.next()) {
        (Some(only), None) => Ok(only),
        (None, _) => Err(ConvertError::EmptyLetter),
        (Some(_), Some(_)) => Err(ConvertError::LongLetter {
            chars: text.chars().count(),
        }),
    }
}

/// A count or an index as the wire carries it.
fn to_wire(number: usize, field: &'static str) -> Result<u32, ConvertError> {
    u32::try_from(number).map_err(|_| ConvertError::NumberTooLarge { field })
}

/// A count or an index as the rules crate takes it.
fn from_wire(number: u32, field: &'static str) -> Result<usize, ConvertError> {
    usize::try_from(number).map_err(|_| ConvertError::NumberTooLarge { field })
}
