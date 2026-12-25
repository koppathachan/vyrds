use thiserror::Error;

/// Why a value Dart gave cannot be turned into a value of the client.
///
/// No message shows a byte of a root secret.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Error)]
pub enum InputError {
    #[error("a letter is one character, and this text has {characters}")]
    Letter { characters: usize },
    #[error("a root secret is 32 bytes, and this one has {length}")]
    RootSecretLength { length: usize },
}
