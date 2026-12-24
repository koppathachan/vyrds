use std::fmt;

use thiserror::Error;
use tonic::Code;

/// Why a call did not get an answer of the referee: the link failed, or
/// the server did not serve the request. A move the referee refuses is not
/// one of these; it is an answer.
#[derive(Debug, Error)]
pub enum LinkError {
    #[error("the address {address:?} does not start with https://")]
    NotHttps { address: String },
    #[error("the address {address:?} cannot be read")]
    Address {
        address: String,
        #[source]
        cause: tonic::transport::Error,
    },
    #[error("the certificate cannot be used: it must be one PEM certificate")]
    Certificate {
        #[source]
        cause: tonic::transport::Error,
    },
    #[error("the server cannot be reached")]
    Connect {
        #[source]
        cause: tonic::transport::Error,
    },
    /// The server, or the link to it, answered with a status.
    #[error("the request was not served ({kind}): {message}")]
    Status { kind: StatusKind, message: String },
}

impl LinkError {
    /// The kind of the status, when the error is one.
    pub fn status(&self) -> Option<StatusKind> {
        match self {
            LinkError::Status { kind, .. } => Some(*kind),
            LinkError::NotHttps { .. }
            | LinkError::Address { .. }
            | LinkError::Certificate { .. }
            | LinkError::Connect { .. } => None,
        }
    }
}

impl From<tonic::Status> for LinkError {
    fn from(status: tonic::Status) -> LinkError {
        LinkError::Status {
            kind: StatusKind::from(status.code()),
            message: status.message().to_owned(),
        }
    }
}

/// What a status says, as the server uses them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum StatusKind {
    /// The request was malformed: a wrong length, a player count outside
    /// two to four, a name or a handle that is too long.
    InvalidArgument,
    /// No such game, no such seat, or no such word list.
    NotFound,
    /// The signature does not verify.
    Unauthenticated,
    /// The join secret is not the game's.
    PermissionDenied,
    /// Every seat is taken, or the server no longer holds the game's
    /// ruleset or word list.
    FailedPrecondition,
    /// The server opens no more games.
    ResourceExhausted,
    /// The server is not reachable now, or is stopping.
    Unavailable,
    /// No answer came in time.
    DeadlineExceeded,
    /// The server failed.
    Internal,
    /// Any other status.
    Other,
}

impl From<Code> for StatusKind {
    fn from(code: Code) -> StatusKind {
        match code {
            Code::InvalidArgument => StatusKind::InvalidArgument,
            Code::NotFound => StatusKind::NotFound,
            Code::Unauthenticated => StatusKind::Unauthenticated,
            Code::PermissionDenied => StatusKind::PermissionDenied,
            Code::FailedPrecondition => StatusKind::FailedPrecondition,
            Code::ResourceExhausted => StatusKind::ResourceExhausted,
            Code::Unavailable => StatusKind::Unavailable,
            Code::DeadlineExceeded => StatusKind::DeadlineExceeded,
            Code::Internal => StatusKind::Internal,
            _ => StatusKind::Other,
        }
    }
}

impl fmt::Display for StatusKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let words = match self {
            StatusKind::InvalidArgument => "invalid argument",
            StatusKind::NotFound => "not found",
            StatusKind::Unauthenticated => "unauthenticated",
            StatusKind::PermissionDenied => "permission denied",
            StatusKind::FailedPrecondition => "failed precondition",
            StatusKind::ResourceExhausted => "resource exhausted",
            StatusKind::Unavailable => "unavailable",
            StatusKind::DeadlineExceeded => "deadline exceeded",
            StatusKind::Internal => "internal",
            StatusKind::Other => "other",
        };
        f.write_str(words)
    }
}
