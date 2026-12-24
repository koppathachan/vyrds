//! The Vyrds rulebook: board, tiles, a bag drawn from a seed, placement,
//! scoring, turns and game end.
//!
//! This crate is pure. It has no dependencies and does no I/O: no network,
//! no clock, no storage, and no randomness other than the seed it is given.

pub mod bag;
pub mod board;
pub mod game;
pub mod lexicon;
pub mod ruleset;
pub mod scoring;

pub use bag::{Bag, Generator, Seed};
pub use board::{Board, Cell, PlacedTile, Placement, PlacementError, Tile};
pub use game::{Game, GameResult, Move, MoveError, Outcome, ReplayError, StartError};
pub use lexicon::Lexicon;
pub use ruleset::{CellBonus, LetterSpec, Ruleset, RulesetError, RulesetSpec};
pub use scoring::{Play, ScoredWord, evaluate};
