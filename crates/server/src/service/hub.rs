use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use tokio::sync::broadcast;
use tokio::sync::broadcast::error::{RecvError, TryRecvError};

use crate::referee::GameId;

const SIGNALS_KEPT: usize = 16;

type Channels = Arc<Mutex<HashMap<GameId, broadcast::Sender<()>>>>;

/// The hub that wakes watchers: one broadcast channel per game that has a
/// watcher. It holds no game state; a signal says only that the game
/// changed, and each watcher then reads the game again.
#[derive(Clone, Debug, Default)]
pub struct Hub {
    channels: Channels,
}

impl Hub {
    pub fn new() -> Hub {
        Hub::default()
    }

    /// Starts to follow a game. Every change signalled from now on is
    /// seen.
    pub fn subscribe(&self, game: GameId) -> Subscription {
        let receiver = lock(&self.channels)
            .entry(game)
            .or_insert_with(|| broadcast::channel(SIGNALS_KEPT).0)
            .subscribe();
        Subscription {
            channels: Arc::clone(&self.channels),
            game,
            receiver,
        }
    }

    /// Tells the watchers of a game that it changed. With no watcher,
    /// nothing happens.
    pub fn signal(&self, game: &GameId) {
        if let Some(sender) = lock(&self.channels).get(game) {
            // A send fails only when no watcher is left, and then no one
            // needs the signal.
            let _ = sender.send(());
        }
    }

    /// How many games have a watcher.
    pub fn watched_games(&self) -> usize {
        lock(&self.channels).len()
    }
}

/// One watcher's place in the hub. Dropping it leaves the game; the game's
/// channel goes with its last watcher.
#[derive(Debug)]
pub struct Subscription {
    channels: Channels,
    game: GameId,
    receiver: broadcast::Receiver<()>,
}

impl Subscription {
    /// Waits until the game has changed since the last call. Changes that
    /// piled up meanwhile count as one, so a watcher that fell behind
    /// skips to the newest state. It gives `false` when the hub is gone.
    pub async fn changed(&mut self) -> bool {
        if matches!(self.receiver.recv().await, Err(RecvError::Closed)) {
            return false;
        }
        while matches!(
            self.receiver.try_recv(),
            Ok(()) | Err(TryRecvError::Lagged(_))
        ) {}
        true
    }
}

impl Drop for Subscription {
    fn drop(&mut self) {
        let mut channels = lock(&self.channels);
        let last = channels
            .get(&self.game)
            .is_some_and(|sender| sender.receiver_count() <= 1);
        if last {
            channels.remove(&self.game);
        }
    }
}

/// The map holds only senders, so a panic elsewhere leaves it usable.
fn lock(channels: &Channels) -> MutexGuard<'_, HashMap<GameId, broadcast::Sender<()>>> {
    channels.lock().unwrap_or_else(PoisonError::into_inner)
}
