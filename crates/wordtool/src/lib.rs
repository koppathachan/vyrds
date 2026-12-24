//! The Vyrds word list build tool: it turns the base list, the additions
//! and the removals into one compiled word list and its hash file.
//!
//! [`sources`] decides which words are in the list and touches no file.
//! [`build`] is the command around it: it reads the three files and writes
//! the two.

pub mod build;
pub mod sources;

pub use build::{BuildError, run};
