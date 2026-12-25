use thiserror::Error;
use vyrds_rules::RulesetError;

/// Why a value cannot cross the wire, or why a wire message is not a value.
#[derive(Clone, Debug, PartialEq, Eq, Error)]
pub enum ConvertError {
    #[error("a letter is missing where one character is needed")]
    EmptyLetter,
    #[error("a letter is one character, and this one has {chars}")]
    LongLetter { chars: usize },
    #[error("a blank in a rack carries no letter, and this one does")]
    BlankWithLetter,
    #[error("the move has no kind")]
    MoveWithoutKind,
    /// Bytes handed over as a `Move` message do not decode as one.
    #[error("the bytes are not a move")]
    UnreadableMove,
    /// A move that must put tiles on the board is of another kind.
    #[error("the move is not a placement")]
    NotAPlacement,
    #[error("a word list hash is 32 bytes, and this one has {length}")]
    HashLength { length: usize },
    /// A number is too large for the other side: the name is the field of
    /// the wire message.
    #[error("the number in the field {field} does not fit")]
    NumberTooLarge { field: &'static str },
    #[error(transparent)]
    Unplayable(#[from] RulesetError),
}
