use thiserror::Error;

use crate::identity::ListId;

/// Why a library does not take a word list.
#[derive(Clone, Debug, PartialEq, Eq, Error)]
pub enum LibraryError {
    #[error("the library holds {held} and cannot also hold {offered}: one version, two hashes")]
    VersionTaken { held: ListId, offered: ListId },
}
