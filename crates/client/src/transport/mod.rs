//! The link to the server: the calls of `GameService`, and the one real
//! way to make them.
//!
//! [`Transport`] is the calls as plain messages in and out. A session only
//! knows this trait, so a test can stand in for the server, or wrap the
//! real link and keep every request it sends.
//!
//! [`TlsTransport`] is the real link: gRPC over TLS to an `https://`
//! address, trusting exactly the one certificate the app gives it. The
//! system's and the web's authorities are not asked.
//!
//! A [`LinkError`] is a call that got no answer of the referee: no route,
//! a broken stream, or a status such as "no such game". A refused move is
//! not an error of the link; it is in the answer.
//!
//! This is the only module of the crate that does I/O.

mod error;
mod tls;

use std::pin::Pin;

use tokio_stream::Stream;
use vyrds_proto::v1;

pub use error::{LinkError, StatusKind};
pub use tls::TlsTransport;

/// The views a watcher is sent: the present one first, then one after
/// every change, until the game has ended or the link fails.
pub type ViewStream = Pin<Box<dyn Stream<Item = Result<v1::WatchGameResponse, LinkError>> + Send>>;

/// The calls of `GameService`. A request goes out as it is given and the
/// answer comes back as it was sent; nothing is signed or checked here.
#[tonic::async_trait]
pub trait Transport: Send + Sync {
    async fn create_game(
        &self,
        request: v1::CreateGameRequest,
    ) -> Result<v1::CreateGameResponse, LinkError>;

    async fn join_game(
        &self,
        request: v1::JoinGameRequest,
    ) -> Result<v1::JoinGameResponse, LinkError>;

    async fn make_move(
        &self,
        request: v1::MakeMoveRequest,
    ) -> Result<v1::MakeMoveResponse, LinkError>;

    async fn sync_game(
        &self,
        request: v1::SyncGameRequest,
    ) -> Result<v1::SyncGameResponse, LinkError>;

    async fn watch_game(&self, request: v1::WatchGameRequest) -> Result<ViewStream, LinkError>;

    async fn set_knock_handle(
        &self,
        request: v1::SetKnockHandleRequest,
    ) -> Result<v1::SetKnockHandleResponse, LinkError>;

    async fn get_word_list(
        &self,
        request: v1::GetWordListRequest,
    ) -> Result<v1::GetWordListResponse, LinkError>;
}
