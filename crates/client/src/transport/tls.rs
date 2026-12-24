use std::fmt;
use std::time::Duration;

use tokio_stream::StreamExt;
use tonic::Request;
use tonic::transport::{Certificate, Channel, ClientTlsConfig, Endpoint};
use vyrds_proto::v1;
use vyrds_proto::v1::game_service_client::GameServiceClient;

use super::error::LinkError;
use super::{Transport, ViewStream};

const HTTPS: &str = "https://";

/// How long a connection may take to come up.
const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);

/// How long a call that is not a stream may take.
const CALL_TIMEOUT: Duration = Duration::from_secs(20);

/// How often an open link is probed, so that a watcher learns of a dead
/// one, and how long a probe may stay unanswered.
const KEEP_ALIVE_INTERVAL: Duration = Duration::from_secs(30);
const KEEP_ALIVE_TIMEOUT: Duration = Duration::from_secs(10);

/// The link to a server: gRPC over TLS that trusts exactly the certificate
/// it was given, and no authority of the system or the web.
///
/// It is a handle: cloning it is cheap and every clone uses the same link.
#[derive(Clone)]
pub struct TlsTransport {
    client: GameServiceClient<Channel>,
}

impl fmt::Debug for TlsTransport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("TlsTransport").finish_non_exhaustive()
    }
}

impl TlsTransport {
    /// Connects to `address`, which is `https://host:port`, trusting only
    /// `certificate_pem`. There is no plaintext mode: any other scheme is
    /// refused before anything is sent.
    pub async fn connect(address: &str, certificate_pem: &str) -> Result<TlsTransport, LinkError> {
        if !address.starts_with(HTTPS) {
            return Err(LinkError::NotHttps {
                address: address.to_owned(),
            });
        }
        let tls = ClientTlsConfig::new().ca_certificate(Certificate::from_pem(certificate_pem));
        let channel = Endpoint::from_shared(address.to_owned())
            .map_err(|cause| LinkError::Address {
                address: address.to_owned(),
                cause,
            })?
            .tls_config(tls)
            .map_err(|cause| LinkError::Certificate { cause })?
            .connect_timeout(CONNECT_TIMEOUT)
            .http2_keep_alive_interval(KEEP_ALIVE_INTERVAL)
            .keep_alive_timeout(KEEP_ALIVE_TIMEOUT)
            .connect()
            .await
            .map_err(|cause| LinkError::Connect { cause })?;
        Ok(TlsTransport {
            client: GameServiceClient::new(channel),
        })
    }

    fn client(&self) -> GameServiceClient<Channel> {
        self.client.clone()
    }
}

fn timed<T>(message: T) -> Request<T> {
    let mut request = Request::new(message);
    request.set_timeout(CALL_TIMEOUT);
    request
}

#[tonic::async_trait]
impl Transport for TlsTransport {
    async fn create_game(
        &self,
        request: v1::CreateGameRequest,
    ) -> Result<v1::CreateGameResponse, LinkError> {
        let answer = self.client().create_game(timed(request)).await?;
        Ok(answer.into_inner())
    }

    async fn join_game(
        &self,
        request: v1::JoinGameRequest,
    ) -> Result<v1::JoinGameResponse, LinkError> {
        let answer = self.client().join_game(timed(request)).await?;
        Ok(answer.into_inner())
    }

    async fn make_move(
        &self,
        request: v1::MakeMoveRequest,
    ) -> Result<v1::MakeMoveResponse, LinkError> {
        let answer = self.client().make_move(timed(request)).await?;
        Ok(answer.into_inner())
    }

    async fn sync_game(
        &self,
        request: v1::SyncGameRequest,
    ) -> Result<v1::SyncGameResponse, LinkError> {
        let answer = self.client().sync_game(timed(request)).await?;
        Ok(answer.into_inner())
    }

    async fn watch_game(&self, request: v1::WatchGameRequest) -> Result<ViewStream, LinkError> {
        let answer = self.client().watch_game(Request::new(request)).await?;
        let views = answer
            .into_inner()
            .map(|sent| sent.map_err(LinkError::from));
        Ok(Box::pin(views))
    }

    async fn set_knock_handle(
        &self,
        request: v1::SetKnockHandleRequest,
    ) -> Result<v1::SetKnockHandleResponse, LinkError> {
        let answer = self.client().set_knock_handle(timed(request)).await?;
        Ok(answer.into_inner())
    }

    async fn get_word_list(
        &self,
        request: v1::GetWordListRequest,
    ) -> Result<v1::GetWordListResponse, LinkError> {
        let answer = self.client().get_word_list(timed(request)).await?;
        Ok(answer.into_inner())
    }
}
