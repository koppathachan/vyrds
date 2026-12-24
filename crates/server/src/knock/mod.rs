//! The knock: how the server tells the outside that a seat's turn has
//! begun. A knock carries the handle the seat registered and nothing else:
//! no game, no seat, no count.

mod error;

use std::future::Future;
use std::pin::Pin;
use std::time::Duration;

use tonic::transport::{Certificate, Channel, ClientTlsConfig, Endpoint};
use vyrds_proto::v1::KnockRequest;
use vyrds_proto::v1::knock_service_client::KnockServiceClient;

pub use error::KnockError;

/// A knock on its way.
pub type KnockFuture<'a> = Pin<Box<dyn Future<Output = Result<(), KnockError>> + Send + 'a>>;

/// Whoever wakes a player. The server calls it once when a turn begins for
/// a seat with a handle, and does not call it again when it fails.
pub trait KnockTarget: Send + Sync {
    fn knock<'a>(&'a self, handle: &'a [u8]) -> KnockFuture<'a>;
}

const CONNECT_TIMEOUT: Duration = Duration::from_secs(5);
const KNOCK_TIMEOUT: Duration = Duration::from_secs(10);

/// The real target: `vyrds.v1.KnockService/Knock` at a configured address.
#[derive(Clone, Debug)]
pub struct GrpcKnock {
    client: KnockServiceClient<Channel>,
}

impl GrpcKnock {
    /// Sets up the target. Nothing is sent yet: the link is made with the
    /// first knock. It must be called inside a Tokio runtime.
    ///
    /// An `https://` address is reached over TLS, trusting `ca_certificate`
    /// (PEM) alone when one is given and the public web authorities
    /// otherwise. An `http://` address is reached in plaintext; that is
    /// for a target on the same machine.
    pub fn new(address: &str, ca_certificate: Option<&[u8]>) -> Result<GrpcKnock, KnockError> {
        let bad_address = || KnockError::Address {
            address: address.to_owned(),
        };
        let endpoint = Endpoint::from_shared(address.to_owned()).map_err(|_| bad_address())?;
        let endpoint = match endpoint.uri().scheme_str() {
            Some("http") => endpoint,
            Some("https") => {
                let tls = match ca_certificate {
                    Some(pem) => ClientTlsConfig::new().ca_certificate(Certificate::from_pem(pem)),
                    None => ClientTlsConfig::new().with_webpki_roots(),
                };
                endpoint.tls_config(tls)?
            }
            _ => return Err(bad_address()),
        };
        let channel = endpoint
            .connect_timeout(CONNECT_TIMEOUT)
            .timeout(KNOCK_TIMEOUT)
            .connect_lazy();
        Ok(GrpcKnock {
            client: KnockServiceClient::new(channel),
        })
    }
}

impl KnockTarget for GrpcKnock {
    fn knock<'a>(&'a self, handle: &'a [u8]) -> KnockFuture<'a> {
        let mut client = self.client.clone();
        Box::pin(async move {
            let request = KnockRequest {
                handle: handle.to_vec(),
            };
            match client.knock(request).await {
                Ok(_) => Ok(()),
                Err(status) => Err(KnockError::Refused {
                    code: status.code(),
                }),
            }
        })
    }
}
