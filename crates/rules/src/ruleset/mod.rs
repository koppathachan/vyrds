//! The ruleset: board layout, tile set, rack size and all-tiles bonus,
//! given by the caller as plain values and validated once.

mod error;
mod spec;
mod validated;

pub use error::RulesetError;
pub use spec::{CellBonus, LetterSpec, RulesetSpec};
pub use validated::Ruleset;
