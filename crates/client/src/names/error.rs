use thiserror::Error;

/// Why a name cannot be encrypted.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Error)]
pub enum NameError {
    #[error("a name is at most {limit} bytes of UTF-8, and this one has {bytes}")]
    TooLong { bytes: usize, limit: usize },
    /// The cipher refuses the padded name. Its size is fixed and small, so
    /// this is not expected; it is an error and not a panic.
    #[error("the name cannot be encrypted")]
    Cipher,
}
