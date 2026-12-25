use thiserror::Error;
use vyrds_proto::convert::ConvertError;

/// Why a request cannot be built.
#[derive(Clone, Debug, PartialEq, Eq, Error)]
pub enum RequestError {
    /// The move does not fit the wire: a cell or a count is too large.
    #[error("the move cannot be sent: {0}")]
    Move(#[from] ConvertError),
}
