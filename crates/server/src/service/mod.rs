//! The service: the tonic `GameService` over the referee and the store,
//! the hub that wakes watchers, and the listener that serves it over TLS.
//!
//! A request is read and checked by the referee, decided inside one store
//! transaction on a blocking thread, and answered. After a stored change
//! the hub is signalled and, when the referee says so, the knock is sent
//! as its own task.

mod calls;
mod error;
mod hub;
mod running;
mod status;

use std::fmt;
use std::fs;
use std::path::Path;
use std::sync::Arc;

use tokio::sync::watch;
use tonic::Status;
use tracing::{error, warn};
use vyrds_lexicon::{Library, ListId, WordList};
use vyrds_proto::v1::game_service_server::GameServiceServer;
use vyrds_rules::Ruleset;

use crate::config::Settings;
use crate::knock::KnockTarget;
use crate::referee::{self, Decision, GameId, HASH_LEN, Knock, RefereeError, StoredGame};
use crate::store::{Store, StoreError};

pub use error::{ServeError, ServiceError, StartError};
pub use hub::{Hub, Subscription};
pub use running::{Running, start};
pub use status::status_for;

/// The `GameService` of one data folder. Clones share everything.
#[derive(Clone)]
pub struct Service {
    inner: Arc<Inner>,
}

struct Inner {
    store: Store,
    library: Library,
    newest_list: ListId,
    ruleset_hash: [u8; HASH_LEN],
    max_games: u64,
    hub: Hub,
    knock: Option<Arc<dyn KnockTarget>>,
    closing: watch::Sender<bool>,
}

impl fmt::Debug for Service {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Service")
            .field("word_lists", &self.inner.library.len())
            .field("max_games", &self.inner.max_games)
            .finish_non_exhaustive()
    }
}

impl Service {
    /// Sets the service up over the database of `data_dir`, with no
    /// listener: its `GameService` methods can be called as they are.
    ///
    /// New games are pinned to `ruleset` and to the newest list of
    /// `library`; stored games are judged by the lists of `library` they
    /// were pinned to. With no knock target, nothing is ever knocked.
    pub fn open(
        data_dir: &Path,
        ruleset: &Ruleset,
        library: Library,
        max_games: u64,
        knock: Option<Arc<dyn KnockTarget>>,
    ) -> Result<Service, ServiceError> {
        let newest_list = library.newest().ok_or(ServiceError::NoWordList)?.id();
        let store = Store::open(data_dir)?;
        let ruleset_hash = store.put_ruleset(&referee::ruleset_message(ruleset)?)?;
        Ok(Service {
            inner: Arc::new(Inner {
                store,
                library,
                newest_list,
                ruleset_hash,
                max_games,
                hub: Hub::new(),
                knock,
                closing: watch::Sender::new(false),
            }),
        })
    }

    /// Sets the service up from settings: reads the ruleset file and the
    /// word list files, then opens the data folder.
    pub fn from_settings(
        settings: &Settings,
        knock: Option<Arc<dyn KnockTarget>>,
    ) -> Result<Service, ServiceError> {
        let ruleset = vyrds_ruleset_file::load(&settings.ruleset)?;
        let mut library = Library::new();
        for path in &settings.word_lists {
            let bytes = fs::read(path).map_err(|cause| ServiceError::WordListUnreadable {
                path: path.clone(),
                cause,
            })?;
            let list =
                WordList::from_bytes(&bytes).map_err(|cause| ServiceError::WordListInvalid {
                    path: path.clone(),
                    cause,
                })?;
            library.add(list)?;
        }
        Service::open(
            &settings.data_dir,
            &ruleset,
            library,
            settings.max_games,
            knock,
        )
    }

    /// The service as tonic serves it.
    pub fn into_server(self) -> GameServiceServer<Service> {
        GameServiceServer::new(self)
    }

    /// The identity of the word list new games are pinned to.
    pub fn newest_list(&self) -> ListId {
        self.inner.newest_list
    }

    /// The SHA-256 of the `Ruleset` message new games are pinned to.
    pub fn ruleset_hash(&self) -> [u8; HASH_LEN] {
        self.inner.ruleset_hash
    }

    /// Ends every `WatchGame` stream with `UNAVAILABLE`, now and from now
    /// on, so that a stopping server is not kept open by its watchers.
    pub fn close_watchers(&self) {
        self.inner.closing.send_replace(true);
    }

    /// Runs store work off the async threads.
    async fn blocking<T, W>(&self, work: W) -> Result<T, Status>
    where
        T: Send + 'static,
        W: FnOnce(&Inner) -> Result<T, Status> + Send + 'static,
    {
        let inner = Arc::clone(&self.inner);
        tokio::task::spawn_blocking(move || work(&inner))
            .await
            .unwrap_or_else(|_| {
                error!("a request ended without an answer");
                Err(Status::internal("the request could not be finished"))
            })
    }

    /// Reads a game and answers from it, changing nothing.
    async fn read<A, D>(&self, game: GameId, decide: D) -> Result<A, Status>
    where
        A: Send + 'static,
        D: FnOnce(Option<StoredGame>, &Library) -> Result<A, RefereeError> + Send + 'static,
    {
        self.blocking(move |inner| {
            let stored = inner.store.game(&game).map_err(store_failed)?;
            decide(stored, &inner.library).map_err(|error| status_for(&error))
        })
        .await
    }

    /// Lets the referee decide on a game inside one transaction, stores
    /// what it decided, and only then wakes the watchers and sends the
    /// knock.
    async fn change<A, D>(&self, game: GameId, decide: D) -> Result<A, Status>
    where
        A: Send + 'static,
        D: FnOnce(Option<StoredGame>, &Library) -> Result<Decision<A>, RefereeError>
            + Send
            + 'static,
    {
        let (answer, shows, knock) = self
            .blocking(move |inner| {
                inner
                    .store
                    .change_game(&game, |stored| match decide(stored, &inner.library) {
                        Ok(decision) => {
                            let shows = decision
                                .change
                                .as_ref()
                                .is_some_and(|change| change.shows_in_views());
                            (
                                decision.change,
                                Ok((decision.answer, shows, decision.knock)),
                            )
                        }
                        Err(error) => (None, Err(error)),
                    })
                    .map_err(store_failed)?
                    .map_err(|error| status_for(&error))
            })
            .await?;
        if shows {
            self.inner.hub.signal(&game);
        }
        if let Some(knock) = knock {
            self.send_knock(knock);
        }
        Ok(answer)
    }

    /// Knocks as a task of its own. A knock that fails is logged with the
    /// game's move number and nothing else, and is not tried again.
    fn send_knock(&self, knock: Knock) {
        let Some(target) = self.inner.knock.clone() else {
            return;
        };
        tokio::spawn(async move {
            if target.knock(&knock.handle).await.is_err() {
                warn!(move_number = knock.move_number, "a knock failed");
            }
        });
    }
}

/// The status of a request the store failed. The log names the failure;
/// the answer does not.
fn store_failed(error: StoreError) -> Status {
    error!(%error, "the store failed");
    Status::internal("the server could not read or write its store")
}
