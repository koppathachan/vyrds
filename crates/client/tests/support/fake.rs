//! A stand-in for the server that answers from a script and keeps every
//! request, and a wrapper that keeps the requests of a real link.

use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

use prost::Message;
use vyrds_client::transport::{LinkError, StatusKind, Transport, ViewStream};
use vyrds_client::{Connection, Session};
use vyrds_proto::v1;

use super::{invite, root, small_ruleset_message};

/// One request as it went out: the name of the call and the bytes of its
/// message.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sent {
    pub call: &'static str,
    pub bytes: Vec<u8>,
}

/// Every request that went out through one or more transports, in order.
#[derive(Clone, Default)]
pub struct Requests {
    sent: Arc<Mutex<Vec<Sent>>>,
}

impl Requests {
    fn keep(&self, call: &'static str, request: &impl Message) {
        self.sent.lock().unwrap().push(Sent {
            call,
            bytes: request.encode_to_vec(),
        });
    }

    pub fn all(&self) -> Vec<Sent> {
        self.sent.lock().unwrap().clone()
    }

    pub fn of(&self, call: &str) -> Vec<Vec<u8>> {
        self.all()
            .into_iter()
            .filter(|sent| sent.call == call)
            .map(|sent| sent.bytes)
            .collect()
    }

    pub fn count(&self, call: &str) -> usize {
        self.of(call).len()
    }
}

/// The body of the last move request that went out.
pub fn last_move_body(requests: &Requests) -> v1::MakeMoveBody {
    let bytes = requests
        .of("MakeMove")
        .pop()
        .expect("a move request went out");
    let request = v1::MakeMoveRequest::decode(bytes.as_slice()).unwrap();
    v1::MakeMoveBody::decode(request.signed.unwrap().payload.as_slice()).unwrap()
}

fn not_scripted<T>(call: &str) -> Result<T, LinkError> {
    Err(LinkError::Status {
        kind: StatusKind::Unavailable,
        message: format!("the test scripted no answer to {call}"),
    })
}

/// What a watcher is sent, item by item.
pub type WatchItems = Vec<Result<v1::WatchGameResponse, LinkError>>;

/// A server that answers each call with the next answer scripted for it,
/// and with a status when none is left.
#[derive(Default)]
pub struct FakeServer {
    pub requests: Requests,
    opened: Mutex<VecDeque<v1::CreateGameResponse>>,
    joined: Mutex<VecDeque<v1::JoinGameResponse>>,
    moved: Mutex<VecDeque<v1::MakeMoveResponse>>,
    synced: Mutex<VecDeque<v1::SyncGameResponse>>,
    watched: Mutex<VecDeque<WatchItems>>,
    word_lists: Mutex<VecDeque<Vec<u8>>>,
}

impl FakeServer {
    pub fn new() -> Arc<FakeServer> {
        Arc::new(FakeServer::default())
    }

    /// A server that gives a joiner this view with the test ruleset.
    pub fn joining(view: v1::GameView) -> Arc<FakeServer> {
        let server = FakeServer::new();
        server.joins(view);
        server
    }

    pub fn opens(&self, answer: v1::CreateGameResponse) {
        self.opened.lock().unwrap().push_back(answer);
    }

    pub fn joins(&self, view: v1::GameView) {
        self.joined.lock().unwrap().push_back(v1::JoinGameResponse {
            view: Some(view),
            ruleset: Some(small_ruleset_message()),
        });
    }

    pub fn join_answers(&self, answer: v1::JoinGameResponse) {
        self.joined.lock().unwrap().push_back(answer);
    }

    pub fn accepts(&self, view: v1::GameView) {
        self.moved.lock().unwrap().push_back(v1::MakeMoveResponse {
            view: Some(view),
            refusal: None,
        });
    }

    pub fn refuses(&self, view: v1::GameView, refusal: v1::MoveRefusal) {
        self.moved.lock().unwrap().push_back(v1::MakeMoveResponse {
            view: Some(view),
            refusal: Some(refusal),
        });
    }

    pub fn syncs(&self, view: v1::GameView) {
        self.synced.lock().unwrap().push_back(v1::SyncGameResponse {
            view: Some(view),
            ruleset: Some(small_ruleset_message()),
        });
    }

    pub fn shows(&self, items: WatchItems) {
        self.watched.lock().unwrap().push_back(items);
    }

    pub fn holds_word_list(&self, file: Vec<u8>) {
        self.word_lists.lock().unwrap().push_back(file);
    }

    pub fn connection(self: &Arc<Self>) -> Connection {
        Connection::with_transport(Arc::clone(self) as Arc<dyn Transport>)
    }

    /// A session of the test root secret, joined as Asha with the test
    /// invite.
    pub async fn session(self: &Arc<Self>) -> Session {
        Session::join(&self.connection(), &root(7), &invite(), "Asha")
            .await
            .expect("the scripted join is accepted")
    }
}

/// A watcher's item that carries a view.
pub fn shown(view: v1::GameView) -> Result<v1::WatchGameResponse, LinkError> {
    Ok(v1::WatchGameResponse { view: Some(view) })
}

fn next<T>(answers: &Mutex<VecDeque<T>>, call: &str) -> Result<T, LinkError> {
    match answers.lock().unwrap().pop_front() {
        Some(answer) => Ok(answer),
        None => not_scripted(call),
    }
}

#[tonic::async_trait]
impl Transport for FakeServer {
    async fn create_game(
        &self,
        request: v1::CreateGameRequest,
    ) -> Result<v1::CreateGameResponse, LinkError> {
        self.requests.keep("CreateGame", &request);
        next(&self.opened, "CreateGame")
    }

    async fn join_game(
        &self,
        request: v1::JoinGameRequest,
    ) -> Result<v1::JoinGameResponse, LinkError> {
        self.requests.keep("JoinGame", &request);
        next(&self.joined, "JoinGame")
    }

    async fn make_move(
        &self,
        request: v1::MakeMoveRequest,
    ) -> Result<v1::MakeMoveResponse, LinkError> {
        self.requests.keep("MakeMove", &request);
        next(&self.moved, "MakeMove")
    }

    async fn sync_game(
        &self,
        request: v1::SyncGameRequest,
    ) -> Result<v1::SyncGameResponse, LinkError> {
        self.requests.keep("SyncGame", &request);
        next(&self.synced, "SyncGame")
    }

    async fn watch_game(&self, request: v1::WatchGameRequest) -> Result<ViewStream, LinkError> {
        self.requests.keep("WatchGame", &request);
        let items = next(&self.watched, "WatchGame")?;
        Ok(Box::pin(tokio_stream::iter(items)))
    }

    async fn set_knock_handle(
        &self,
        request: v1::SetKnockHandleRequest,
    ) -> Result<v1::SetKnockHandleResponse, LinkError> {
        self.requests.keep("SetKnockHandle", &request);
        Ok(v1::SetKnockHandleResponse {})
    }

    async fn get_word_list(
        &self,
        request: v1::GetWordListRequest,
    ) -> Result<v1::GetWordListResponse, LinkError> {
        self.requests.keep("GetWordList", &request);
        next(&self.word_lists, "GetWordList").map(|file| v1::GetWordListResponse { file })
    }
}

/// A transport that keeps the bytes of every request and passes it on.
pub struct Recording {
    inner: Arc<dyn Transport>,
    requests: Requests,
}

impl Recording {
    /// A connection that keeps in `requests` everything it sends through
    /// `connection`.
    pub fn around(connection: &Connection, requests: &Requests) -> Connection {
        Connection::with_transport(Arc::new(Recording {
            inner: connection.transport(),
            requests: requests.clone(),
        }))
    }
}

#[tonic::async_trait]
impl Transport for Recording {
    async fn create_game(
        &self,
        request: v1::CreateGameRequest,
    ) -> Result<v1::CreateGameResponse, LinkError> {
        self.requests.keep("CreateGame", &request);
        self.inner.create_game(request).await
    }

    async fn join_game(
        &self,
        request: v1::JoinGameRequest,
    ) -> Result<v1::JoinGameResponse, LinkError> {
        self.requests.keep("JoinGame", &request);
        self.inner.join_game(request).await
    }

    async fn make_move(
        &self,
        request: v1::MakeMoveRequest,
    ) -> Result<v1::MakeMoveResponse, LinkError> {
        self.requests.keep("MakeMove", &request);
        self.inner.make_move(request).await
    }

    async fn sync_game(
        &self,
        request: v1::SyncGameRequest,
    ) -> Result<v1::SyncGameResponse, LinkError> {
        self.requests.keep("SyncGame", &request);
        self.inner.sync_game(request).await
    }

    async fn watch_game(&self, request: v1::WatchGameRequest) -> Result<ViewStream, LinkError> {
        self.requests.keep("WatchGame", &request);
        self.inner.watch_game(request).await
    }

    async fn set_knock_handle(
        &self,
        request: v1::SetKnockHandleRequest,
    ) -> Result<v1::SetKnockHandleResponse, LinkError> {
        self.requests.keep("SetKnockHandle", &request);
        self.inner.set_knock_handle(request).await
    }

    async fn get_word_list(
        &self,
        request: v1::GetWordListRequest,
    ) -> Result<v1::GetWordListResponse, LinkError> {
        self.requests.keep("GetWordList", &request);
        self.inner.get_word_list(request).await
    }
}
