use crate::table::{Refusal, Snapshot};

/// What became of a move. Either way it carries the game as the seat sees
/// it afterwards.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MoveOutcome {
    /// The server accepted the move.
    Accepted { snapshot: Snapshot },
    /// The move was refused, by the server or, for a placement, by the
    /// preview before anything was sent. The game is as it was, or, after
    /// a stale move, as the server has it now.
    Refused {
        refusal: Refusal,
        snapshot: Snapshot,
    },
}

impl MoveOutcome {
    pub fn is_accepted(&self) -> bool {
        matches!(self, MoveOutcome::Accepted { .. })
    }

    pub fn refusal(&self) -> Option<&Refusal> {
        match self {
            MoveOutcome::Accepted { .. } => None,
            MoveOutcome::Refused { refusal, .. } => Some(refusal),
        }
    }

    pub fn snapshot(&self) -> &Snapshot {
        match self {
            MoveOutcome::Accepted { snapshot } | MoveOutcome::Refused { snapshot, .. } => snapshot,
        }
    }
}
