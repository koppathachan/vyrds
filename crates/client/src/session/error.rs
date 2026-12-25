use thiserror::Error;
use vyrds_lexicon::PinError;

use crate::keys::KeyError;
use crate::names::NameError;
use crate::requests::RequestError;
use crate::table::ViewError;
use crate::transport::LinkError;

/// Why a session could not do what it was asked. A refused move is not one
/// of these: it is the outcome of the move.
#[derive(Debug, Error)]
pub enum SessionError {
    /// The link failed, or the server did not serve the request.
    #[error(transparent)]
    Link(#[from] LinkError),
    /// The server's answer is not a game this seat can show.
    #[error("the server's answer cannot be used: {0}")]
    View(#[from] ViewError),
    #[error(transparent)]
    Key(#[from] KeyError),
    #[error(transparent)]
    Name(#[from] NameError),
    #[error(transparent)]
    Request(#[from] RequestError),
    /// The bytes are not the word list the game is pinned to. The session
    /// goes on without a list.
    #[error("the word list was not loaded: {0}")]
    WordList(#[from] PinError),
    #[error("the operating system gave no random bytes")]
    Random(#[from] getrandom::Error),
    #[error("a game id is 16 bytes, and the server opened a game with {length}")]
    OpenedGameId { length: usize },
    #[error("a join secret is 32 bytes, and the server gave one of {length}")]
    OpenedJoinSecret { length: usize },
}
