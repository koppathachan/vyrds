use thiserror::Error;

/// The bytes are not the encoding of a `GameView`.
#[derive(Clone, Debug, PartialEq, Eq, Error)]
#[error("the bytes are not a view of a game")]
pub struct UnreadableView {
    #[from]
    source: prost::DecodeError,
}
