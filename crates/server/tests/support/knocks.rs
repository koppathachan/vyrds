//! The recording double of the knock target.

use std::sync::Mutex;

use tokio::sync::mpsc;
use vyrds_server::knock::{KnockError, KnockFuture, KnockTarget};

use super::PATIENCE;

/// A knock target that keeps every handle it is knocked with, in order,
/// and can be told to fail every knock after keeping it.
pub struct RecordingKnock {
    heard: mpsc::UnboundedSender<Vec<u8>>,
    waiting: Mutex<mpsc::UnboundedReceiver<Vec<u8>>>,
    fails: bool,
}

impl RecordingKnock {
    pub fn new() -> RecordingKnock {
        RecordingKnock::build(false)
    }

    pub fn failing() -> RecordingKnock {
        RecordingKnock::build(true)
    }

    fn build(fails: bool) -> RecordingKnock {
        let (heard, waiting) = mpsc::unbounded_channel();
        RecordingKnock {
            heard,
            waiting: Mutex::new(waiting),
            fails,
        }
    }

    /// The next knock. It waits for it, and fails the test when none
    /// comes.
    pub async fn next(&self) -> Vec<u8> {
        tokio::time::timeout(
            PATIENCE,
            std::future::poll_fn(|context| {
                self.waiting
                    .lock()
                    .expect("the knocks are readable")
                    .poll_recv(context)
            }),
        )
        .await
        .expect("a knock arrives in time")
        .expect("the recorder is open")
    }

    /// Every knock up to the one with the handle `marker`, which is left
    /// out. A test knocks the marker itself, after what it wants to
    /// observe; knocks are sent in the order they were decided, so what
    /// comes before the marker is all there was.
    pub async fn until(&self, marker: &[u8]) -> Vec<Vec<u8>> {
        let mut before = Vec::new();
        loop {
            let handle = self.next().await;
            if handle == marker {
                return before;
            }
            before.push(handle);
        }
    }
}

impl KnockTarget for RecordingKnock {
    fn knock<'a>(&'a self, handle: &'a [u8]) -> KnockFuture<'a> {
        Box::pin(async move {
            self.heard
                .send(handle.to_vec())
                .expect("the recorder is open");
            if self.fails {
                Err(KnockError::NotDelivered)
            } else {
                Ok(())
            }
        })
    }
}
