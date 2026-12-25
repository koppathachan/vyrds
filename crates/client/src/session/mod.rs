//! One seat in one game, and the connection it is reached over.
//!
//! A [`Connection`] opens games. A [`Session`] is joined from an invite
//! with the player's root secret: it works out the seat's key, encrypts
//! the name, takes the seat, and from then on signs every request, keeps
//! the game as the server last showed it, and previews a placement before
//! it is sent. Joining again with the same root secret gives the same seat
//! back, which is how an app reopens a game.
//!
//! Both are handles made for a thin bridge: cheap to clone, `Send` and
//! `Sync`, with owned values in and out.
//!
//! This is the only module that draws random bytes from the operating
//! system: the name key of a new game, the nonce of a name, and a new root
//! secret.

mod error;
mod outcome;
mod random;
mod watch;

use std::fmt;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use ed25519_dalek::SigningKey;
use vyrds_lexicon::WordList;
use vyrds_proto::v1;
use vyrds_rules::{Move, Placement, Ruleset, Tile};

use crate::invite::Invite;
use crate::keys::{GameId, RootSecret, seat_key};
use crate::names::{self, NameKey};
use crate::requests;
use crate::table::{Preview, Refusal, Snapshot, Table, ViewError, read_ruleset};
use crate::transport::{LinkError, TlsTransport, Transport};

pub use error::SessionError;
pub use outcome::MoveOutcome;
pub use watch::Watch;

/// The link to one server. It holds no seat and no secret.
#[derive(Clone)]
pub struct Connection {
    transport: Arc<dyn Transport>,
}

impl fmt::Debug for Connection {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Connection").finish_non_exhaustive()
    }
}

impl Connection {
    /// Connects to the server at `address`, which is `https://host:port`,
    /// over TLS that trusts exactly `certificate_pem`.
    pub async fn connect(address: &str, certificate_pem: &str) -> Result<Connection, LinkError> {
        let transport = TlsTransport::connect(address, certificate_pem).await?;
        Ok(Connection::with_transport(Arc::new(transport)))
    }

    /// A connection over any transport: a stand-in for the server, or a
    /// wrapper that keeps what is sent.
    pub fn with_transport(transport: Arc<dyn Transport>) -> Connection {
        Connection { transport }
    }

    /// The transport every call of this connection goes through.
    pub fn transport(&self) -> Arc<dyn Transport> {
        Arc::clone(&self.transport)
    }

    /// Opens a game of two to four seats and gives the invite to it. The
    /// server draws the game id and the join secret; the name key is made
    /// here and the server never sees it. The opener takes no seat by
    /// this: they join with the invite like everyone else.
    pub async fn open_game(&self, players: u32) -> Result<Invite, SessionError> {
        let opened = self
            .transport
            .create_game(v1::CreateGameRequest { players })
            .await?;
        let game_id = GameId::try_from(opened.game_id.as_slice()).map_err(|_| {
            SessionError::OpenedGameId {
                length: opened.game_id.len(),
            }
        })?;
        let join_secret = opened.join_secret.as_slice().try_into().map_err(|_| {
            SessionError::OpenedJoinSecret {
                length: opened.join_secret.len(),
            }
        })?;
        Ok(Invite {
            game_id,
            join_secret,
            name_key: random::bytes()?,
        })
    }
}

/// One seat in one game.
///
/// The debug output shows the seat number and nothing else.
#[derive(Clone)]
pub struct Session {
    inner: Arc<Inner>,
}

struct Inner {
    transport: Arc<dyn Transport>,
    key: SigningKey,
    game_id: GameId,
    name_key: NameKey,
    ruleset: Arc<Ruleset>,
    seat: usize,
    wire_seat: u32,
    state: Mutex<State>,
}

struct State {
    table: Table,
    words: Option<Arc<WordList>>,
}

impl fmt::Debug for Session {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Session")
            .field("seat", &self.inner.seat)
            .finish_non_exhaustive()
    }
}

impl Session {
    /// Takes a seat in the invite's game for the holder of `root`, under
    /// `name`, which the other players read and the server cannot.
    ///
    /// A root secret that already holds a seat in the game gets that seat
    /// again, with the name it first joined under.
    pub async fn join(
        connection: &Connection,
        root: &RootSecret,
        invite: &Invite,
        name: &str,
    ) -> Result<Session, SessionError> {
        let key = seat_key(root, &invite.game_id)?;
        let sealed = names::seal(name, &invite.name_key, &invite.game_id, random::bytes()?)?;
        let request = v1::JoinGameRequest {
            signed: Some(requests::join(
                &key,
                &invite.game_id,
                &invite.join_secret,
                &sealed,
            )),
        };
        let answer = connection.transport.join_game(request).await?;
        let ruleset = read_ruleset(answer.ruleset.as_ref())?;
        let view = answer.view.as_ref().ok_or(ViewError::NoView)?;
        let table = Table::read(view, &invite.game_id, &ruleset, &|sealed| {
            names::open(sealed, &invite.name_key, &invite.game_id)
        })?;
        let seat = table.snapshot().seat;
        Ok(Session {
            inner: Arc::new(Inner {
                transport: Arc::clone(&connection.transport),
                key,
                game_id: invite.game_id,
                name_key: invite.name_key,
                ruleset,
                seat,
                wire_seat: view.seat,
                state: Mutex::new(State { table, words: None }),
            }),
        })
    }

    pub fn game_id(&self) -> GameId {
        self.inner.game_id
    }

    /// The number of this seat. Seat 0 moves first.
    pub fn seat(&self) -> usize {
        self.inner.seat
    }

    /// The game as the server last showed it to this seat. Nothing is
    /// asked of the server.
    pub fn snapshot(&self) -> Snapshot {
        self.state().table.snapshot().clone()
    }

    /// Asks the server for the game as it is now.
    pub async fn sync(&self) -> Result<Snapshot, SessionError> {
        let inner = &self.inner;
        let request = v1::SyncGameRequest {
            signed: Some(requests::sync(&inner.key, &inner.game_id, inner.wire_seat)),
        };
        let answer = inner.transport.sync_game(request).await?;
        self.adopt(answer.view.as_ref())
    }

    /// Follows the game: a stream of snapshots, the present one first and
    /// a new one after every change, which ends after the snapshot of an
    /// ended game or after an error item.
    pub fn watch(&self) -> Watch {
        let inner = &self.inner;
        let request = v1::WatchGameRequest {
            signed: Some(requests::watch(&inner.key, &inner.game_id, inner.wire_seat)),
        };
        let transport = Arc::clone(&inner.transport);
        let opening = async move { transport.watch_game(request).await };
        Watch::new(self.clone(), Box::pin(opening))
    }

    /// What a placement would give if it were played now, or the refusal
    /// it would get. Nothing is sent. Without the game's word list every
    /// word is taken as allowed, and the preview says so.
    pub fn preview(&self, placements: &[Placement]) -> Result<Preview, Refusal> {
        let state = self.state();
        state.table.preview(placements, state.words.as_deref())
    }

    /// Puts tiles on the board. The placement is previewed first: one the
    /// preview refuses is not sent, and the refusal is the outcome. The
    /// server judges everything that is sent.
    pub async fn place(&self, placements: &[Placement]) -> Result<MoveOutcome, SessionError> {
        if let Err(refusal) = self.preview(placements) {
            return Ok(MoveOutcome::Refused {
                refusal,
                snapshot: self.snapshot(),
            });
        }
        self.send(&Move::Place(placements.to_vec())).await
    }

    /// Swaps tiles of the rack for tiles from the bag.
    pub async fn exchange(&self, tiles: &[Tile]) -> Result<MoveOutcome, SessionError> {
        self.send(&Move::Exchange(tiles.to_vec())).await
    }

    pub async fn pass(&self) -> Result<MoveOutcome, SessionError> {
        self.send(&Move::Pass).await
    }

    /// Gives up the game. It needs no turn, and it ends the game for every
    /// seat.
    pub async fn resign(&self) -> Result<MoveOutcome, SessionError> {
        self.send(&Move::Resign).await
    }

    /// Registers, replaces or, with no bytes, clears the handle the server
    /// knocks on when this seat's turn begins.
    pub async fn set_knock_handle(&self, handle: &[u8]) -> Result<(), SessionError> {
        let inner = &self.inner;
        let request = v1::SetKnockHandleRequest {
            signed: Some(requests::set_knock_handle(
                &inner.key,
                &inner.game_id,
                inner.wire_seat,
                handle,
            )),
        };
        inner.transport.set_knock_handle(request).await?;
        Ok(())
    }

    /// Asks the server for the word list the game is pinned to and loads
    /// it, so that previews check their words. Bytes with any other
    /// identity are refused, and the session goes on as it was.
    pub async fn fetch_word_list(&self) -> Result<(), SessionError> {
        let pin = self.state().table.snapshot().word_list;
        let request = v1::GetWordListRequest {
            id: Some(v1::WordListId::from(pin)),
        };
        let answer = self.inner.transport.get_word_list(request).await?;
        self.load_word_list(&answer.file)
    }

    /// Loads a compiled word list the app already holds, under the same
    /// check as a fetched one: it must be exactly the list the game is
    /// pinned to.
    pub fn load_word_list(&self, file: &[u8]) -> Result<(), SessionError> {
        let pin = self.state().table.snapshot().word_list;
        let list = WordList::from_bytes_pinned(file, &pin)?;
        self.state().words = Some(Arc::new(list));
        Ok(())
    }

    /// True when the session holds the game's word list, so that previews
    /// check their words.
    pub fn has_word_list(&self) -> bool {
        self.state().words.is_some()
    }

    /// Sends a move that follows the moves this seat has seen. The answer
    /// carries the game as it is now, which is taken in either way: after
    /// a stale move the next one follows the right number.
    async fn send(&self, mv: &Move) -> Result<MoveOutcome, SessionError> {
        let inner = &self.inner;
        let move_number = self.state().table.snapshot().move_number;
        let request = v1::MakeMoveRequest {
            signed: Some(requests::make_move(
                &inner.key,
                &inner.game_id,
                inner.wire_seat,
                move_number,
                mv,
            )?),
        };
        let answer = inner.transport.make_move(request).await?;
        let snapshot = self.adopt(answer.view.as_ref())?;
        Ok(match &answer.refusal {
            Some(refusal) => MoveOutcome::Refused {
                refusal: Refusal::from(refusal),
                snapshot,
            },
            None => MoveOutcome::Accepted { snapshot },
        })
    }

    /// Reads a view the server sent and keeps it, unless the session
    /// already holds a later one, and gives the snapshot now held.
    fn adopt(&self, view: Option<&v1::GameView>) -> Result<Snapshot, SessionError> {
        let inner = &self.inner;
        let view = view.ok_or(ViewError::NoView)?;
        let table = Table::read(view, &inner.game_id, &inner.ruleset, &|sealed| {
            names::open(sealed, &inner.name_key, &inner.game_id)
        })?;
        let found = table.snapshot().seat;
        if found != inner.seat {
            return Err(ViewError::AnotherSeat {
                expected: inner.seat,
                found,
            }
            .into());
        }
        let mut state = self.state();
        if table.is_current_after(&state.table) {
            state.table = table;
        }
        Ok(state.table.snapshot().clone())
    }

    /// The lock is never held across an await, and nothing done under it
    /// can leave the state half written, so a poisoned lock is still good.
    fn state(&self) -> MutexGuard<'_, State> {
        self.inner
            .state
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }
}
