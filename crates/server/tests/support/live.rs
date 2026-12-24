//! A real server in a temporary folder, and a client that reaches it over
//! TLS on loopback. Only the full-path tests use this.

use std::future::Future;
use std::net::SocketAddr;
use std::path::Path;

use tokio::net::TcpListener;
use tokio::sync::{mpsc, oneshot};
use tonic::transport::server::TcpIncoming;
use tonic::transport::{
    Certificate, Channel, ClientTlsConfig, Endpoint, Identity, Server, ServerTlsConfig,
};
use tonic::{Request, Response, Status};
use vyrds_proto::v1;
use vyrds_proto::v1::game_service_client::GameServiceClient;
use vyrds_proto::v1::knock_service_server::{KnockService, KnockServiceServer};
use vyrds_server::{Settings, TlsSettings, dev_cert};

use super::{CLASSIC, PATIENCE, Player, SHIPPED_WORDS, outside};

/// Settings for a server in `folder`: a certificate made for it there, any
/// free loopback port, the classic ruleset and the shipped word list.
pub fn settings_in(folder: &Path) -> Settings {
    let made = dev_cert::write(&folder.join("tls"), &[]).expect("the certificate is written");
    Settings {
        listen: "127.0.0.1:0".parse().expect("a loopback address"),
        data_dir: folder.join("data"),
        ruleset: outside(CLASSIC),
        word_lists: vec![outside(SHIPPED_WORDS)],
        max_games: 100,
        tls: TlsSettings {
            certificate: made.certificate,
            private_key: made.private_key,
        },
        knock: None,
    }
}

/// A client that trusts the server's certificate file and nothing else.
pub async fn client(address: SocketAddr, settings: &Settings) -> GameServiceClient<Channel> {
    let certificate = std::fs::read(&settings.tls.certificate).expect("the certificate is read");
    let tls = ClientTlsConfig::new().ca_certificate(Certificate::from_pem(certificate));
    let channel = Endpoint::from_shared(format!("https://{address}"))
        .expect("an address")
        .tls_config(tls)
        .expect("the certificate is trusted")
        .connect_timeout(PATIENCE)
        .timeout(PATIENCE)
        .connect()
        .await
        .expect("the client connects over TLS");
    GameServiceClient::new(channel)
}

/// A game opened over the wire with both seats taken by fresh players.
pub struct Table {
    pub game_id: Vec<u8>,
    pub players: [Player; 2],
    pub joined: [v1::JoinGameResponse; 2],
}

pub async fn in_time<T>(what: impl Future<Output = T>) -> T {
    tokio::time::timeout(PATIENCE, what)
        .await
        .expect("the server answers in time")
}

pub async fn seat_two(client: &mut GameServiceClient<Channel>) -> Table {
    let opened = in_time(client.create_game(v1::CreateGameRequest { players: 2 }))
        .await
        .expect("the game opens")
        .into_inner();
    let players = [Player::fresh(), Player::fresh()];
    let mut joined = Vec::new();
    for player in &players {
        let request = v1::JoinGameRequest {
            signed: Some(player.join(&opened.game_id, &opened.join_secret)),
        };
        joined.push(
            in_time(client.join_game(request))
                .await
                .expect("the seat is given")
                .into_inner(),
        );
    }
    Table {
        game_id: opened.game_id,
        players,
        joined: joined.try_into().expect("two seats"),
    }
}

pub async fn play(
    client: &mut GameServiceClient<Channel>,
    table: &Table,
    seat: usize,
    move_number: usize,
    message: v1::Move,
) -> v1::GameView {
    let request = v1::MakeMoveRequest {
        signed: Some(table.players[seat].move_message(
            &table.game_id,
            seat,
            move_number,
            Some(message),
        )),
    };
    let answer = in_time(client.make_move(request))
        .await
        .expect("the move is judged")
        .into_inner();
    assert_eq!(answer.refusal, None, "move {move_number} of seat {seat}");
    answer.view.expect("an answer has a view")
}

pub async fn sync(
    client: &mut GameServiceClient<Channel>,
    table: &Table,
    seat: usize,
) -> v1::SyncGameResponse {
    let request = v1::SyncGameRequest {
        signed: Some(table.players[seat].sync(&table.game_id, seat)),
    };
    in_time(client.sync_game(request))
        .await
        .expect("the seat is served")
        .into_inner()
}

/// An exchange of the first tiles of the rack a view shows.
pub fn exchange_of(view: &v1::GameView, count: usize) -> v1::Move {
    v1::Move {
        kind: Some(v1::r#move::Kind::Exchange(v1::ExchangeMove {
            tiles: view.rack[..count].to_vec(),
        })),
    }
}

/// A `KnockService` that passes on every request it receives.
pub struct Listening {
    heard: mpsc::UnboundedSender<v1::KnockRequest>,
}

#[tonic::async_trait]
impl KnockService for Listening {
    async fn knock(
        &self,
        request: Request<v1::KnockRequest>,
    ) -> Result<Response<v1::KnockResponse>, Status> {
        self.heard
            .send(request.into_inner())
            .map_err(|_| Status::internal("the test is over"))?;
        Ok(Response::new(v1::KnockResponse {}))
    }
}

/// Starts a `KnockService` on a free loopback port, over TLS when an
/// identity is given, and gives its port, what it hears and its stop.
pub async fn listen_for_knocks(
    identity: Option<Identity>,
) -> (
    u16,
    mpsc::UnboundedReceiver<v1::KnockRequest>,
    oneshot::Sender<()>,
) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    let (heard, hearing) = mpsc::unbounded_channel();
    let (stop, stopped) = oneshot::channel::<()>();
    let mut server = Server::builder();
    if let Some(identity) = identity {
        server = server
            .tls_config(ServerTlsConfig::new().identity(identity))
            .unwrap();
    }
    let router = server.add_service(KnockServiceServer::new(Listening { heard }));
    tokio::spawn(
        router.serve_with_incoming_shutdown(TcpIncoming::from(listener), async {
            let _ = stopped.await;
        }),
    );
    (port, hearing, stop)
}
