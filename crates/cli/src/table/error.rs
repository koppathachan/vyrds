use std::io;

use thiserror::Error;
use vyrds_rules::StartError;

/// Why a game at the table stopped before its end.
#[derive(Debug, Error)]
pub enum TableError {
    #[error(transparent)]
    Start(#[from] StartError),
    #[error("the terminal cannot be read or written")]
    Io(#[from] io::Error),
}
