//! The ruleset data file: JSON in format 1, described in `data/README.md`,
//! turned into the plain values the rules crate takes.
//!
//! [`format`] reads the text and touches no file; [`file`] reads a file by
//! its path and names it in every refusal.

pub mod file;
pub mod format;

pub use file::{RulesetFileError, load};
pub use format::{RulesetProblem, parse};
