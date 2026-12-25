use vyrds_proto::v1;
use vyrds_rules::Cell;

/// The reasons a move is refused for: the wire contract's own list, so a
/// refusal found here and one from the server name the same thing.
pub use vyrds_proto::v1::MoveRefusalReason as RefusalReason;

/// Why a move was refused, or would be: the shape of the server's refusal,
/// whether the server gave it or the preview did.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refusal {
    pub reason: RefusalReason,
    /// The word at fault, when the reason names one.
    pub word: Option<String>,
    /// The cell at fault, when the reason names one.
    pub cell: Option<Cell>,
    /// The reason as the rules crate's English sentence.
    pub detail: String,
}

impl From<&v1::MoveRefusal> for Refusal {
    /// A reason this client does not know is given as unspecified; the
    /// sentence still says what the server meant.
    fn from(message: &v1::MoveRefusal) -> Refusal {
        let cell = match (message.row, message.col) {
            (Some(row), Some(col)) => usize::try_from(row)
                .ok()
                .zip(usize::try_from(col).ok())
                .map(|(row, col)| Cell::new(row, col)),
            _ => None,
        };
        Refusal {
            reason: RefusalReason::try_from(message.reason).unwrap_or(RefusalReason::Unspecified),
            word: (!message.word.is_empty()).then(|| message.word.clone()),
            cell,
            detail: message.detail.clone(),
        }
    }
}
