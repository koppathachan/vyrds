use std::fs;
use std::future::Future;
use std::net::SocketAddr;
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use tokio::net::TcpListener;
use tokio::sync::oneshot;
use tokio::task::JoinHandle;
use tonic::transport::server::TcpIncoming;
use tonic::transport::{Identity, Server, ServerTlsConfig};
use tracing::{info, warn};

use super::Service;
use super::error::{ServeError, StartError};
use crate::config::Settings;
use crate::knock::{GrpcKnock, KnockTarget};

const STOP_GRACE: Duration = Duration::from_secs(5);

/// A server that is listening. Dropping it does not stop the server;
/// [`Running::stop`] does.
#[derive(Debug)]
pub struct Running {
    address: SocketAddr,
    service: Service,
    stop: oneshot::Sender<()>,
    task: JoinHandle<Result<(), tonic::transport::Error>>,
}

/// Starts the server: reads the TLS files, sets up the knock target and
/// the service, binds the listener and serves `GameService` over TLS. There
/// is no plaintext mode.
///
/// The port of `settings.listen` may be 0; [`Running::address`] gives the
/// port that was bound. A knock target given here is used instead of the
/// one the settings name; with neither, nothing is knocked.
pub async fn start(
    settings: Settings,
    knock: Option<Arc<dyn KnockTarget>>,
) -> Result<Running, StartError> {
    let certificate = read(&settings.tls.certificate)?;
    let private_key = read(&settings.tls.private_key)?;
    let tls = ServerTlsConfig::new().identity(Identity::from_pem(certificate, private_key));
    let mut server = Server::builder()
        .tls_config(tls)
        .map_err(|cause| StartError::Tls {
            certificate: settings.tls.certificate.clone(),
            private_key: settings.tls.private_key.clone(),
            cause,
        })?;

    let knock = match (knock, &settings.knock) {
        (Some(given), _) => Some(given),
        (None, Some(named)) => {
            let ca_certificate = named.ca_certificate.as_deref().map(read).transpose()?;
            let target = GrpcKnock::new(&named.address, ca_certificate.as_deref())?;
            Some(Arc::new(target) as Arc<dyn KnockTarget>)
        }
        (None, None) => None,
    };
    let service = Service::from_settings(&settings, knock)?;

    let listener = TcpListener::bind(settings.listen)
        .await
        .map_err(|cause| StartError::Bind {
            address: settings.listen,
            cause,
        })?;
    let address = listener.local_addr().map_err(|cause| StartError::Bind {
        address: settings.listen,
        cause,
    })?;
    let incoming = TcpIncoming::from(listener).with_nodelay(Some(true));

    let (stop, stopped) = oneshot::channel::<()>();
    let router = server.add_service(service.clone().into_server());
    let task = tokio::spawn(router.serve_with_incoming_shutdown(incoming, async {
        // Either a stop was asked for or the handle is gone; both end it.
        let _ = stopped.await;
    }));
    info!(port = address.port(), "the server is listening");
    Ok(Running {
        address,
        service,
        stop,
        task,
    })
}

impl Running {
    /// The address the server listens on, with the port that was bound.
    pub fn address(&self) -> SocketAddr {
        self.address
    }

    /// The service behind the listener.
    pub fn service(&self) -> &Service {
        &self.service
    }

    /// Stops the server cleanly: watchers are sent away, calls in flight
    /// are finished, and the listener is closed. Links that do not finish
    /// in a few seconds are cut.
    pub async fn stop(self) -> Result<(), ServeError> {
        let Running {
            service,
            stop,
            mut task,
            ..
        } = self;
        service.close_watchers();
        // The server task may have ended already; then no one listens.
        let _ = stop.send(());
        match tokio::time::timeout(STOP_GRACE, &mut task).await {
            Ok(ended) => ended
                .map_err(|_| ServeError::TaskEnded)?
                .map_err(Into::into),
            Err(_) => {
                warn!("the server did not stop in time and was cut off");
                task.abort();
                Ok(())
            }
        }
    }

    /// Serves until `signal` completes, then stops cleanly. It also ends
    /// when the server fails on its own.
    pub async fn run_until(mut self, signal: impl Future<Output = ()>) -> Result<(), ServeError> {
        tokio::select! {
            () = signal => self.stop().await,
            ended = &mut self.task => {
                ended.map_err(|_| ServeError::TaskEnded)?.map_err(Into::into)
            }
        }
    }
}

fn read(path: &Path) -> Result<Vec<u8>, StartError> {
    fs::read(path).map_err(|cause| StartError::Unreadable {
        path: path.to_owned(),
        cause,
    })
}
