//! One seat in one game.

use flutter_rust_bridge::frb;
use tokio_stream::StreamExt;
use vyrds_client::Session;

use super::BridgeError;
use super::values::{MoveResult, Placement, Preview, RackTile, Snapshot};
use crate::frb_generated::StreamSink;
use crate::mapping;

/// One seat in one game. It is made by joining.
#[frb(opaque)]
pub struct Seat {
    session: Session,
}

impl Seat {
    pub(super) fn new(session: Session) -> Seat {
        Seat { session }
    }

    /// The game as the server last showed it to this seat. Nothing is
    /// asked of the server.
    #[frb(sync)]
    pub fn snapshot(&self) -> Snapshot {
        mapping::snapshot(&self.session.snapshot())
    }

    /// Asks the server for the game as it is now.
    pub async fn sync(&self) -> Result<Snapshot, BridgeError> {
        Ok(mapping::snapshot(&self.session.sync().await?))
    }

    /// Follows the game: the snapshot this seat holds first, then one each
    /// time the server shows a change. The stream ends after the snapshot
    /// of an ended game, and when the link fails; a new watch starts again
    /// from the present.
    pub async fn watch(&self, sink: StreamSink<Snapshot>) {
        if sink
            .add(mapping::snapshot(&self.session.snapshot()))
            .is_err()
        {
            return;
        }
        let mut watch = self.session.watch();
        while let Some(Ok(snapshot)) = watch.next().await {
            if sink.add(mapping::snapshot(&snapshot)).is_err() {
                return;
            }
        }
    }

    /// What a placement would give if it were played now, or the refusal
    /// it would get. Nothing is sent.
    #[frb(sync)]
    pub fn preview(&self, placements: Vec<Placement>) -> Result<Preview, BridgeError> {
        let placements = mapping::placements(&placements)?;
        Ok(mapping::preview(self.session.preview(&placements)))
    }

    pub async fn place(&self, placements: Vec<Placement>) -> Result<MoveResult, BridgeError> {
        let placements = mapping::placements(&placements)?;
        Ok(mapping::move_result(
            &self.session.place(&placements).await?,
        ))
    }

    /// Swaps tiles of the rack for tiles from the bag.
    pub async fn exchange(&self, tiles: Vec<RackTile>) -> Result<MoveResult, BridgeError> {
        let tiles = mapping::tiles(&tiles)?;
        Ok(mapping::move_result(&self.session.exchange(&tiles).await?))
    }

    pub async fn pass(&self) -> Result<MoveResult, BridgeError> {
        Ok(mapping::move_result(&self.session.pass().await?))
    }

    pub async fn resign(&self) -> Result<MoveResult, BridgeError> {
        Ok(mapping::move_result(&self.session.resign().await?))
    }
}
