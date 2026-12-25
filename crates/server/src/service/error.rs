use std::io;
use std::net::SocketAddr;
use std::path::PathBuf;

use thiserror::Error;
use vyrds_lexicon::{FormatError, LibraryError};
use vyrds_ruleset_file::RulesetFileError;

use crate::knock::KnockError;
use crate::referee::RefereeError;
use crate::store::StoreError;

/// Why the service cannot be set up over a data folder.
#[derive(Debug, Error)]
pub enum ServiceError {
    #[error(transparent)]
    Store(#[from] StoreError),
    #[error(transparent)]
    Ruleset(#[from] RulesetFileError),
    #[error("the ruleset cannot be stored: {0}")]
    RulesetMessage(#[from] RefereeError),
    #[error("the word list {} cannot be read: {cause}", .path.display())]
    WordListUnreadable { path: PathBuf, cause: io::Error },
    #[error("{} is not a compiled word list: {cause}", .path.display())]
    WordListInvalid { path: PathBuf, cause: FormatError },
    #[error(transparent)]
    Library(#[from] LibraryError),
    #[error("the server needs at least one word list")]
    NoWordList,
}

/// Why the server did not start.
#[derive(Debug, Error)]
pub enum StartError {
    #[error("{} cannot be read: {cause}", .path.display())]
    Unreadable { path: PathBuf, cause: io::Error },
    #[error(
        "the certificate {} and the key {} cannot be used for TLS: {cause}",
        .certificate.display(),
        .private_key.display()
    )]
    Tls {
        certificate: PathBuf,
        private_key: PathBuf,
        cause: tonic::transport::Error,
    },
    #[error(transparent)]
    Knock(#[from] KnockError),
    #[error(transparent)]
    Service(#[from] ServiceError),
    #[error("the server cannot listen on {address}: {cause}")]
    Bind {
        address: SocketAddr,
        cause: io::Error,
    },
}

/// Why a running server ended badly.
#[derive(Debug, Error)]
pub enum ServeError {
    #[error("the server stopped serving: {0}")]
    Transport(#[from] tonic::transport::Error),
    #[error("the server task ended without an answer")]
    TaskEnded,
}
