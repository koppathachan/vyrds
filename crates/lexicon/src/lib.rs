//! The Vyrds word list: one compact file that is written and read here, the
//! identity a game pins, lookups through the rules crate's `Lexicon` trait,
//! and the record a "report this word" action writes.
//!
//! This crate does no I/O. It takes bytes and gives bytes; reading and
//! writing files belongs to the programs around it.

pub mod identity;
pub mod library;
pub mod report;
pub mod word_list;

pub use identity::{ListId, ListIdError};
pub use library::{Library, LibraryError};
pub use report::{ReportError, ReportRequest, WordReport};
pub use word_list::{FormatError, PinError, WordError, WordList};
