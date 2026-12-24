use thiserror::Error;

/// Why a seat key cannot be worked out.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Error)]
pub enum KeyError {
    /// The key derivation refuses the length asked of it. The length is
    /// fixed at 32 bytes, far inside its limit, so this is not expected; it
    /// is an error and not a panic.
    #[error("the key derivation gives no seed of {length} bytes")]
    SeedLength { length: usize },
}
