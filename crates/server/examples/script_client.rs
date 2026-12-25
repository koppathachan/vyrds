//! Plays a short game against a running Vyrds server, as a script would:
//! opens a game of two seats, takes both seats with two fresh keys, lets
//! seat 0 exchange two tiles, and then passes for both seats until the game
//! ends. Each view is printed in one line.
//!
//! ```sh
//! cargo run -p vyrds-server --example script_client -- \
//!     --address https://127.0.0.1:<port> --certificate <folder>/cert.pem
//! ```

use std::ffi::OsString;
use std::path::PathBuf;

use anyhow::{Context, anyhow, bail};
use ed25519_dalek::{Signer, SigningKey};
use prost::Message;
use tonic::transport::{Certificate, ClientTlsConfig, Endpoint};
use vyrds_proto::signing::{Call, signed_bytes};
use vyrds_proto::v1;
use vyrds_proto::v1::game_service_client::GameServiceClient;

const USAGE: &str = "\
script_client: plays a short game of two seats against a Vyrds server

  --address <https://host:port>   where the server listens
  --certificate <path>            the server's certificate (PEM), the only one trusted
";

const SEATS: u32 = 2;

/// The moves the script may send before it gives up on the game ending.
const MOST_MOVES: usize = 12;

struct Options {
    address: String,
    certificate: PathBuf,
}

/// One seat of the script: the key made for this game.
struct Seat {
    number: u32,
    key: SigningKey,
}

impl Seat {
    fn fresh(number: u32) -> anyhow::Result<Seat> {
        let mut secret = [0u8; 32];
        getrandom::fill(&mut secret)
            .map_err(|error| anyhow!("the system gave no random bytes: {error}"))?;
        Ok(Seat {
            number,
            key: SigningKey::from_bytes(&secret),
        })
    }

    fn signed(&self, call: Call, body: &impl Message) -> Option<v1::SignedPayload> {
        let payload = body.encode_to_vec();
        let signature = self.key.sign(&signed_bytes(call, &payload));
        Some(v1::SignedPayload {
            signature: signature.to_bytes().to_vec(),
            payload,
        })
    }
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let Some(options) = parse(std::env::args_os().skip(1))? else {
        print!("{USAGE}");
        return Ok(());
    };
    let certificate = std::fs::read(&options.certificate)
        .with_context(|| format!("cannot read {}", options.certificate.display()))?;
    let tls = ClientTlsConfig::new().ca_certificate(Certificate::from_pem(certificate));
    let channel = Endpoint::from_shared(options.address.clone())
        .with_context(|| format!("{} is not an address", options.address))?
        .tls_config(tls)?
        .connect()
        .await
        .with_context(|| format!("cannot reach {}", options.address))?;
    let mut client = GameServiceClient::new(channel);

    let opened = client
        .create_game(v1::CreateGameRequest { players: SEATS })
        .await?
        .into_inner();
    println!("game {} is open", hex(&opened.game_id));

    let mut seats = Vec::new();
    for number in 0..SEATS {
        let seat = Seat::fresh(number)?;
        let body = v1::JoinGameBody {
            game_id: opened.game_id.clone(),
            join_secret: opened.join_secret.clone(),
            public_key: seat.key.verifying_key().to_bytes().to_vec(),
            name: format!("script seat {number}").into_bytes(),
        };
        let joined = client
            .join_game(v1::JoinGameRequest {
                signed: seat.signed(Call::JoinGame, &body),
            })
            .await?
            .into_inner();
        show(&format!("seat {number} joined"), joined.view.as_ref());
        seats.push(seat);
    }

    let first = seats.first().context("the script has a first seat")?;
    let synced = client
        .sync_game(v1::SyncGameRequest {
            signed: first.signed(
                Call::SyncGame,
                &v1::SyncGameBody {
                    game_id: opened.game_id.clone(),
                    seat: first.number,
                },
            ),
        })
        .await?
        .into_inner();
    let mut view = synced.view.context("the answer has no view")?;
    show("seat 0 synced", Some(&view));

    for turn in 0..MOST_MOVES {
        if view.state == i32::from(v1::GameState::Ended) {
            break;
        }
        let to_move = usize::try_from(view.to_move)?;
        let seat = seats.get(to_move).context("the seat to move is ours")?;
        let (what, kind) = if turn == 0 {
            let tiles: Vec<v1::Tile> = view.rack.iter().take(2).cloned().collect();
            (
                "exchanged two tiles",
                v1::r#move::Kind::Exchange(v1::ExchangeMove { tiles }),
            )
        } else {
            ("passed", v1::r#move::Kind::Pass(v1::PassMove {}))
        };
        let body = v1::MakeMoveBody {
            game_id: opened.game_id.clone(),
            seat: seat.number,
            move_number: view.move_number,
            r#move: Some(v1::Move { kind: Some(kind) }),
        };
        let answer = client
            .make_move(v1::MakeMoveRequest {
                signed: seat.signed(Call::MakeMove, &body),
            })
            .await?
            .into_inner();
        if let Some(refusal) = answer.refusal {
            bail!("the move of seat {to_move} was refused: {}", refusal.detail);
        }
        view = answer.view.context("the answer has no view")?;
        show(&format!("seat {to_move} {what}"), Some(&view));
    }

    let result = view.result.context("the game did not end")?;
    println!(
        "the game is over: final scores {:?}, winners {:?}",
        result.final_scores, result.winners
    );
    Ok(())
}

/// One line for a view: what led to it, then the table as the seat sees it.
fn show(event: &str, view: Option<&v1::GameView>) {
    let Some(view) = view else {
        println!("{event}: no view");
        return;
    };
    let state = match v1::GameState::try_from(view.state) {
        Ok(v1::GameState::Waiting) => "waiting",
        Ok(v1::GameState::Active) => "active",
        Ok(v1::GameState::Ended) => "ended",
        Ok(v1::GameState::Unspecified) | Err(_) => "unknown",
    };
    let scores: Vec<i32> = view.seats.iter().map(|seat| seat.score).collect();
    let rack: String = view
        .rack
        .iter()
        .map(|tile| {
            if tile.blank {
                "?"
            } else {
                tile.letter.as_str()
            }
        })
        .collect();
    println!(
        "{event}: {state}, move {}, seat {} to move, scores {scores:?}, bag {}, rack of seat {} [{rack}]",
        view.move_number, view.to_move, view.bag_count, view.seat
    );
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

/// Reads the arguments after the program name; `None` asks for the usage
/// text.
fn parse(args: impl IntoIterator<Item = OsString>) -> anyhow::Result<Option<Options>> {
    let mut address = None;
    let mut certificate = None;
    let mut args = args.into_iter();
    while let Some(arg) = args.next() {
        match arg.to_str() {
            Some("--help") => return Ok(None),
            Some("--address") => {
                let value = args.next().context("--address needs a value after it")?;
                let value = value
                    .into_string()
                    .map_err(|_| anyhow!("--address needs an address in plain text"))?;
                address = Some(value);
            }
            Some("--certificate") => {
                let value = args
                    .next()
                    .context("--certificate needs a value after it")?;
                certificate = Some(PathBuf::from(value));
            }
            _ => bail!("{} is not an option; try --help", arg.to_string_lossy()),
        }
    }
    Ok(Some(Options {
        address: address.context("--address <https://host:port> is needed")?,
        certificate: certificate.context("--certificate <path> is needed")?,
    }))
}
