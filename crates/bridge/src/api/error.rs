use thiserror::Error;
use vyrds_client::{InviteError, LinkError, SessionError};

use crate::mapping::InputError;

/// What kind of failure a [`BridgeError`] is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BridgeErrorKind {
    /// The server was not reached, did not serve the request, or gave an
    /// answer that cannot be used.
    LinkFailed,
    /// What Dart gave cannot be used: an invite, a name, a root secret, a
    /// letter or a move.
    BadInput,
    /// The device could not do its part, such as giving random bytes.
    Internal,
}

/// Why a call of the bridge failed. A refused move is not one of these: it
/// is the answer to the move.
#[derive(Clone, Debug, PartialEq, Eq, Error)]
#[error("{message}")]
pub struct BridgeError {
    pub kind: BridgeErrorKind,
    /// The reason in English, with every cause.
    pub message: String,
}

impl BridgeError {
    fn new(kind: BridgeErrorKind, error: &dyn std::error::Error) -> BridgeError {
        let mut message = error.to_string();
        let mut cause = error.source();
        while let Some(inner) = cause {
            let text = inner.to_string();
            if !message.contains(&text) {
                message.push_str(": ");
                message.push_str(&text);
            }
            cause = inner.source();
        }
        BridgeError { kind, message }
    }
}

impl From<LinkError> for BridgeError {
    fn from(error: LinkError) -> BridgeError {
        let kind = match &error {
            LinkError::NotHttps { .. }
            | LinkError::Address { .. }
            | LinkError::Certificate { .. } => BridgeErrorKind::BadInput,
            LinkError::Connect { .. } | LinkError::Status { .. } => BridgeErrorKind::LinkFailed,
        };
        BridgeError::new(kind, &error)
    }
}

impl From<SessionError> for BridgeError {
    fn from(error: SessionError) -> BridgeError {
        let kind = match &error {
            SessionError::Link(_)
            | SessionError::View(_)
            | SessionError::WordList(_)
            | SessionError::OpenedGameId { .. }
            | SessionError::OpenedJoinSecret { .. } => BridgeErrorKind::LinkFailed,
            SessionError::Name(_) | SessionError::Request(_) => BridgeErrorKind::BadInput,
            SessionError::Key(_) | SessionError::Random(_) => BridgeErrorKind::Internal,
        };
        BridgeError::new(kind, &error)
    }
}

impl From<InviteError> for BridgeError {
    fn from(error: InviteError) -> BridgeError {
        BridgeError::new(BridgeErrorKind::BadInput, &error)
    }
}

impl From<InputError> for BridgeError {
    fn from(error: InputError) -> BridgeError {
        BridgeError::new(BridgeErrorKind::BadInput, &error)
    }
}
