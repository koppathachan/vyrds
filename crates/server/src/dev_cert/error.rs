use std::io;
use std::path::PathBuf;

use thiserror::Error;

/// Why a certificate for local play cannot be made or written.
#[derive(Debug, Error)]
pub enum DevCertError {
    #[error("the certificate cannot be made: {0}")]
    Generate(#[from] rcgen::Error),
    #[error("{} cannot be written: {cause}", .path.display())]
    Write { path: PathBuf, cause: io::Error },
}
