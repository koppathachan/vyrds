//! The Vyrds terminal game: two to four people play a whole game at one
//! terminal, taking turns at the keyboard.
//!
//! This crate reads the word list from a file, takes the ruleset from the
//! ruleset file crate, and hands both to the rules crate as plain values.
//! Everything a person sees goes to the output handle the caller supplies.

pub mod command;
pub mod launch;
pub mod table;
pub mod word_list;

pub use launch::{LaunchError, run};
