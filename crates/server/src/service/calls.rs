use tokio::sync::{mpsc, watch};
use tokio_stream::wrappers::ReceiverStream;
use tonic::{Request, Response, Status};
use tracing::error;
use vyrds_lexicon::ListId;
use vyrds_proto::v1;
use vyrds_proto::v1::game_service_server::GameService;

use super::hub::Subscription;
use super::status::status_for;
use super::{Service, store_failed};
use crate::referee::{self, GameId, OpeningBytes};

const VIEWS_WAITING: usize = 4;

type WatchItem = Result<v1::WatchGameResponse, Status>;

#[tonic::async_trait]
impl GameService for Service {
    async fn create_game(
        &self,
        request: Request<v1::CreateGameRequest>,
    ) -> Result<Response<v1::CreateGameResponse>, Status> {
        let players = request.get_ref().players;
        let drawn = draw()?;
        let answer = self
            .blocking(move |inner| {
                inner
                    .store
                    .open_game(|stored_games| {
                        match referee::open(
                            players,
                            stored_games,
                            inner.max_games,
                            &drawn,
                            inner.ruleset_hash,
                            inner.newest_list,
                        ) {
                            Ok(opened) => (Some(opened.record), Ok(opened.answer)),
                            Err(error) => (None, Err(error)),
                        }
                    })
                    .map_err(store_failed)?
                    .map_err(|error| status_for(&error))
            })
            .await?;
        Ok(Response::new(answer))
    }

    async fn join_game(
        &self,
        request: Request<v1::JoinGameRequest>,
    ) -> Result<Response<v1::JoinGameResponse>, Status> {
        let request = referee::read_join(request.get_ref().signed.as_ref())
            .map_err(|error| status_for(&error))?;
        let answer = self
            .change(request.game, move |stored, library| {
                referee::join(stored, library, &request)
            })
            .await?;
        Ok(Response::new(answer))
    }

    async fn make_move(
        &self,
        request: Request<v1::MakeMoveRequest>,
    ) -> Result<Response<v1::MakeMoveResponse>, Status> {
        let request =
            referee::read_seat_request::<v1::MakeMoveBody>(request.get_ref().signed.as_ref())
                .map_err(|error| status_for(&error))?;
        let answer = self
            .change(request.game, move |stored, library| {
                referee::make_move(stored, library, &request)
            })
            .await?;
        Ok(Response::new(answer))
    }

    async fn sync_game(
        &self,
        request: Request<v1::SyncGameRequest>,
    ) -> Result<Response<v1::SyncGameResponse>, Status> {
        let request =
            referee::read_seat_request::<v1::SyncGameBody>(request.get_ref().signed.as_ref())
                .map_err(|error| status_for(&error))?;
        let answer = self
            .read(request.game, move |stored, library| {
                referee::sync(stored, library, &request)
            })
            .await?;
        Ok(Response::new(answer))
    }

    type WatchGameStream = ReceiverStream<WatchItem>;

    async fn watch_game(
        &self,
        request: Request<v1::WatchGameRequest>,
    ) -> Result<Response<Self::WatchGameStream>, Status> {
        let request =
            referee::read_seat_request::<v1::WatchGameBody>(request.get_ref().signed.as_ref())
                .map_err(|error| status_for(&error))?;
        let game = request.game;
        // Subscribed before the first read, so no change falls between the
        // first view and the first signal.
        let subscription = self.inner.hub.subscribe(game);
        let watched = self
            .read(game, move |stored, library| {
                referee::watch(stored, library, &request)
            })
            .await?;
        let (views, stream) = mpsc::channel(VIEWS_WAITING);
        tokio::spawn(follow(
            self.clone(),
            game,
            watched.seat,
            watched.view,
            subscription,
            views,
        ));
        Ok(Response::new(ReceiverStream::new(stream)))
    }

    async fn set_knock_handle(
        &self,
        request: Request<v1::SetKnockHandleRequest>,
    ) -> Result<Response<v1::SetKnockHandleResponse>, Status> {
        let request =
            referee::read_seat_request::<v1::SetKnockHandleBody>(request.get_ref().signed.as_ref())
                .map_err(|error| status_for(&error))?;
        let answer = self
            .change(request.game, move |stored, _| {
                referee::set_knock_handle(stored, &request)
            })
            .await?;
        Ok(Response::new(answer))
    }

    async fn get_word_list(
        &self,
        request: Request<v1::GetWordListRequest>,
    ) -> Result<Response<v1::GetWordListResponse>, Status> {
        let Some(id) = request.get_ref().id.as_ref() else {
            return Err(Status::invalid_argument(
                "the request names no word list identity",
            ));
        };
        let id =
            ListId::try_from(id).map_err(|error| Status::invalid_argument(error.to_string()))?;
        let list = self.inner.library.get(&id).ok_or_else(|| {
            Status::not_found(format!("the server does not hold the word list {id}"))
        })?;
        Ok(Response::new(v1::GetWordListResponse {
            file: list.as_bytes().to_vec(),
        }))
    }
}

/// Sends a watcher its views: the present one at once, then one after
/// every change, until the view of an ended game has gone out, the watcher
/// has left, or the server stops.
async fn follow(
    service: Service,
    game: GameId,
    seat: usize,
    first: v1::GameView,
    mut subscription: Subscription,
    views: mpsc::Sender<WatchItem>,
) {
    let mut closing = service.inner.closing.subscribe();
    let mut shown = first;
    loop {
        let ended = shown.state == i32::from(v1::GameState::Ended);
        let sent = views
            .send(Ok(v1::WatchGameResponse {
                view: Some(shown.clone()),
            }))
            .await;
        if sent.is_err() || ended {
            return;
        }
        shown = loop {
            let wake = tokio::select! {
                () = views.closed() => Wake::WatcherLeft,
                () = stopping(&mut closing) => Wake::Stopping,
                changed = subscription.changed() => {
                    if changed { Wake::Changed } else { Wake::WatcherLeft }
                }
            };
            match wake {
                Wake::Changed => {}
                Wake::WatcherLeft => return,
                Wake::Stopping => {
                    let _ = views
                        .send(Err(Status::unavailable("the server is stopping")))
                        .await;
                    return;
                }
            }
            let read = service
                .read(game, move |stored, library| {
                    referee::view(stored, library, seat)
                })
                .await;
            match read {
                Ok(view) if view == shown => {}
                Ok(view) => break view,
                Err(status) => {
                    let _ = views.send(Err(status)).await;
                    return;
                }
            }
        };
    }
}

/// What ended a watcher's wait.
enum Wake {
    Changed,
    WatcherLeft,
    Stopping,
}

/// Completes once the server has begun to stop.
async fn stopping(closing: &mut watch::Receiver<bool>) {
    // An error means the service is gone, which stops its watchers too.
    let _ = closing.wait_for(|closing| *closing).await;
}

/// The random bytes of a new game, from the operating system.
fn draw() -> Result<OpeningBytes, Status> {
    let mut drawn = OpeningBytes {
        game_id: [0; referee::GAME_ID_LEN],
        join_secret: [0; referee::JOIN_SECRET_LEN],
        seed: [0; referee::SEED_LEN],
    };
    let filled = getrandom::fill(&mut drawn.game_id)
        .and_then(|()| getrandom::fill(&mut drawn.join_secret))
        .and_then(|()| getrandom::fill(&mut drawn.seed));
    match filled {
        Ok(()) => Ok(drawn),
        Err(_) => {
            error!("the operating system gave no random bytes");
            Err(Status::internal("the game could not be opened"))
        }
    }
}
