use thiserror::Error;

/// Why a text is not the text form of a list identity.
#[derive(Clone, Debug, PartialEq, Eq, Error)]
pub enum ListIdError {
    #[error("a list identity is a version, a colon and a hash; this text has no colon")]
    NoColon,
    #[error("the list version {found:?} is not a number from 0 to 4294967295 in plain digits")]
    BadVersion { found: String },
    #[error("the list hash is not 64 lower-case hex digits; it has {length} characters")]
    BadHash { length: usize },
}
