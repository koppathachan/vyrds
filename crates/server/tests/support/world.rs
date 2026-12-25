//! The service with no listener: a data folder in a temporary place, the
//! `GameService` methods called as plain functions, and the recording
//! knock target.

use std::sync::Arc;

use tempfile::TempDir;
use tokio_stream::{Stream, StreamExt};
use tonic::{Request, Status};
use vyrds_lexicon::Library;
use vyrds_proto::v1;
use vyrds_proto::v1::game_service_server::GameService;
use vyrds_rules::{Game, Move, Ruleset};
use vyrds_server::Service;
use vyrds_server::knock::KnockTarget;
use vyrds_server::referee::{GameId, StoredGame};
use vyrds_server::store::Store;

use super::knocks::RecordingKnock;
use super::{PATIENCE, Player, classic, library, replay_outside, shipped_words, work_folder};

/// The cap on games of a world that does not test the cap.
pub const ROOMY: u64 = 1000;

/// The handle a test knocks itself to learn that every earlier knock has
/// been sent.
pub const MARKER: &[u8] = b"marker of the test";

/// The next view of a watch stream. It waits for it, and fails the test
/// when none comes.
pub async fn next_view<S>(stream: &mut S) -> v1::GameView
where
    S: Stream<Item = Result<v1::WatchGameResponse, Status>> + Unpin,
{
    tokio::time::timeout(PATIENCE, stream.next())
        .await
        .expect("a view arrives in time")
        .expect("the stream is open")
        .expect("the stream sends a view")
        .view
        .expect("an answer has a view")
}

pub struct World {
    pub folder: TempDir,
    pub service: Service,
    pub library: Library,
    pub knocks: Arc<RecordingKnock>,
}

/// A game of a world with every seat taken.
pub struct Seated {
    pub game_id: Vec<u8>,
    pub join_secret: Vec<u8>,
    pub players: Vec<Player>,
}

impl World {
    /// The classic ruleset and the shipped word list.
    pub fn classic() -> World {
        World::new(&classic(), library([shipped_words()]), ROOMY)
    }

    pub fn new(ruleset: &Ruleset, library: Library, max_games: u64) -> World {
        World::build(
            work_folder(),
            ruleset,
            library,
            max_games,
            RecordingKnock::new(),
        )
    }

    /// A world whose knock target fails every knock.
    pub fn with_failing_knocks(ruleset: &Ruleset, library: Library) -> World {
        World::build(
            work_folder(),
            ruleset,
            library,
            ROOMY,
            RecordingKnock::failing(),
        )
    }

    /// A world with no knock target at all, as settings with no knock
    /// section give it.
    pub fn without_a_knock_target(ruleset: &Ruleset, library: Library) -> World {
        let folder = work_folder();
        let service = Service::open(folder.path(), ruleset, library.clone(), ROOMY, None)
            .expect("the service opens");
        World {
            folder,
            service,
            library,
            knocks: Arc::new(RecordingKnock::new()),
        }
    }

    /// A second service over the data folder of this world, as a restart
    /// gives it, holding the lists of `library`.
    pub fn again(self, ruleset: &Ruleset, library: Library) -> World {
        let World {
            folder, service, ..
        } = self;
        drop(service);
        World::build(folder, ruleset, library, ROOMY, RecordingKnock::new())
    }

    fn build(
        folder: TempDir,
        ruleset: &Ruleset,
        library: Library,
        max_games: u64,
        knocks: RecordingKnock,
    ) -> World {
        let knocks = Arc::new(knocks);
        let target: Arc<dyn KnockTarget> = knocks.clone();
        let service = Service::open(
            folder.path(),
            ruleset,
            library.clone(),
            max_games,
            Some(target),
        )
        .expect("the service opens");
        World {
            folder,
            service,
            library,
            knocks,
        }
    }

    /// The store of the data folder, on a connection of the test's own.
    pub fn store(&self) -> Store {
        Store::open(self.folder.path()).expect("the store opens")
    }

    pub fn stored(&self, game_id: &[u8]) -> StoredGame {
        let id = GameId(game_id.try_into().expect("a game id of 16 bytes"));
        self.store()
            .game(&id)
            .expect("the store is read")
            .expect("the game is stored")
    }

    /// The game a stored record gives when replayed outside the server.
    pub fn game(&self, game_id: &[u8]) -> Game {
        replay_outside(&self.stored(game_id), &self.library)
    }

    pub async fn create(&self, players: u32) -> Result<v1::CreateGameResponse, Status> {
        self.service
            .create_game(Request::new(v1::CreateGameRequest { players }))
            .await
            .map(tonic::Response::into_inner)
    }

    pub async fn join(&self, signed: v1::SignedPayload) -> Result<v1::JoinGameResponse, Status> {
        self.service
            .join_game(Request::new(v1::JoinGameRequest {
                signed: Some(signed),
            }))
            .await
            .map(tonic::Response::into_inner)
    }

    pub async fn make_move(
        &self,
        signed: v1::SignedPayload,
    ) -> Result<v1::MakeMoveResponse, Status> {
        self.service
            .make_move(Request::new(v1::MakeMoveRequest {
                signed: Some(signed),
            }))
            .await
            .map(tonic::Response::into_inner)
    }

    pub async fn sync(&self, signed: v1::SignedPayload) -> Result<v1::SyncGameResponse, Status> {
        self.service
            .sync_game(Request::new(v1::SyncGameRequest {
                signed: Some(signed),
            }))
            .await
            .map(tonic::Response::into_inner)
    }

    pub async fn watch(
        &self,
        signed: v1::SignedPayload,
    ) -> Result<<Service as GameService>::WatchGameStream, Status> {
        self.service
            .watch_game(Request::new(v1::WatchGameRequest {
                signed: Some(signed),
            }))
            .await
            .map(tonic::Response::into_inner)
    }

    pub async fn set_knock_handle(
        &self,
        signed: v1::SignedPayload,
    ) -> Result<v1::SetKnockHandleResponse, Status> {
        self.service
            .set_knock_handle(Request::new(v1::SetKnockHandleRequest {
                signed: Some(signed),
            }))
            .await
            .map(tonic::Response::into_inner)
    }

    /// Opens a game and gives every seat but the last to a fresh player.
    pub async fn waiting_for_one(&self, players: u32) -> Seated {
        let opened = self.create(players).await.expect("the game opens");
        let mut seated = Seated {
            game_id: opened.game_id,
            join_secret: opened.join_secret,
            players: Vec::new(),
        };
        for _ in 1..players {
            self.take_seat(&mut seated).await;
        }
        seated
    }

    /// Opens a game and gives every seat to a fresh player.
    pub async fn seated(&self, players: u32) -> Seated {
        let mut seated = self.waiting_for_one(players).await;
        self.take_seat(&mut seated).await;
        seated
    }

    /// Gives the next free seat of a game to a fresh player.
    pub async fn take_seat(&self, seated: &mut Seated) -> v1::JoinGameResponse {
        let player = Player::fresh();
        let answer = self
            .join(player.join(&seated.game_id, &seated.join_secret))
            .await
            .expect("the seat is given");
        seated.players.push(player);
        answer
    }

    /// Sends a move of a seat with the game's present move number.
    pub async fn play(&self, seated: &Seated, seat: usize, mv: &Move) -> v1::MakeMoveResponse {
        let move_number = self.stored(&seated.game_id).record.moves.len();
        self.make_move(seated.players[seat].make_move(&seated.game_id, seat, move_number, mv))
            .await
            .expect("the move is judged")
    }

    pub async fn view(&self, seated: &Seated, seat: usize) -> v1::GameView {
        self.sync(seated.players[seat].sync(&seated.game_id, seat))
            .await
            .expect("the seat is served")
            .view
            .expect("an answer has a view")
    }

    pub async fn set_handle(&self, seated: &Seated, seat: usize, handle: &[u8]) {
        self.set_knock_handle(seated.players[seat].knock_handle(&seated.game_id, seat, handle))
            .await
            .expect("the handle is set");
    }

    /// Every knock sent so far. It starts a game of its own whose first
    /// turn knocks [`MARKER`], and gives the knocks that came before it.
    pub async fn knocks_so_far(&self) -> Vec<Vec<u8>> {
        let mut other = self.waiting_for_one(2).await;
        self.set_handle(&other, 0, MARKER).await;
        self.take_seat(&mut other).await;
        self.knocks.until(MARKER).await
    }
}
