//! The link to a server, and what an app needs before it holds a seat.

use std::str::FromStr;

use flutter_rust_bridge::frb;
use vyrds_client::{Connection, Invite, RootSecret, Session};

use super::BridgeError;
use super::seat::Seat;
use crate::mapping;

/// The link to one server. It holds no seat and no secret.
#[frb(opaque)]
pub struct Link {
    connection: Connection,
}

/// Connects to the server at `address`, which is `https://host:port`, over
/// TLS that trusts exactly `certificate_pem`.
pub async fn connect(address: String, certificate_pem: String) -> Result<Link, BridgeError> {
    let connection = Connection::connect(&address, &certificate_pem).await?;
    Ok(Link { connection })
}

/// The 32 bytes of a new root secret. The app keeps them; nothing here
/// stores them or sends them.
#[frb(sync)]
pub fn new_root_secret() -> Result<Vec<u8>, BridgeError> {
    Ok(RootSecret::generate()?.to_bytes().to_vec())
}

/// Reads an invite text and gives it back as the client writes it, without
/// the spaces and line ends a pasted text often has. A text that is not an
/// invite is bad input.
#[frb(sync)]
pub fn read_invite(text: String) -> Result<String, BridgeError> {
    Ok(Invite::from_str(&text)?.to_string())
}

impl Link {
    /// Opens a game of `players` seats and gives the invite text to it. The
    /// opener takes no seat by this: they join with the invite like
    /// everyone else.
    pub async fn open_game(&self, players: u32) -> Result<String, BridgeError> {
        Ok(self.connection.open_game(players).await?.to_string())
    }

    /// Takes a seat in the invite's game for the holder of `root_secret`,
    /// under `name`. The same root secret gets the same seat again.
    ///
    /// The game's word list is asked for as well, so that previews check
    /// their words. When that fails the seat is still taken, and its
    /// previews say that the words were not checked.
    pub async fn join(
        &self,
        root_secret: Vec<u8>,
        invite: String,
        name: String,
    ) -> Result<Seat, BridgeError> {
        let root = mapping::root_secret(&root_secret)?;
        let invite = Invite::from_str(&invite)?;
        let session = Session::join(&self.connection, &root, &invite, &name).await?;
        session.fetch_word_list().await.ok();
        Ok(Seat::new(session))
    }
}
