use tonic::{Code, Status};

use crate::referee::RefereeError;

const STORED_GAME_UNREADABLE: &str = "the stored game cannot be read";

/// The gRPC status of a request the referee does not serve.
///
/// | Status | When |
/// |---|---|
/// | `INVALID_ARGUMENT` | A body that cannot be read, an id, key, secret or signature of the wrong length, a player count outside two to four, a name or a handle that is too long |
/// | `NOT_FOUND` | No such game, no such seat |
/// | `UNAUTHENTICATED` | A signature that does not verify |
/// | `PERMISSION_DENIED` | A wrong join secret |
/// | `FAILED_PRECONDITION` | Joining a full game; a game whose ruleset or word list is gone |
/// | `RESOURCE_EXHAUSTED` | The game cap is reached |
/// | `INTERNAL` | A stored game that does not replay |
///
/// The message of an `INTERNAL` status says nothing of the game: what
/// stopped a replay may name a tile of a rack.
pub fn status_for(error: &RefereeError) -> Status {
    let code = match error {
        RefereeError::PlayerCount { .. }
        | RefereeError::NoPayload
        | RefereeError::SignatureLength { .. }
        | RefereeError::KeyLength { .. }
        | RefereeError::GameIdLength { .. }
        | RefereeError::JoinSecretLength { .. }
        | RefereeError::NameTooLong { .. }
        | RefereeError::HandleTooLong { .. }
        | RefereeError::UnreadableBody { .. } => Code::InvalidArgument,
        RefereeError::NoSuchGame | RefereeError::NoSuchSeat { .. } => Code::NotFound,
        RefereeError::BadSignature => Code::Unauthenticated,
        RefereeError::WrongJoinSecret => Code::PermissionDenied,
        RefereeError::GameFull | RefereeError::RulesetGone | RefereeError::WordListGone { .. } => {
            Code::FailedPrecondition
        }
        RefereeError::GameCapReached { .. } => Code::ResourceExhausted,
        RefereeError::StoredMove { .. }
        | RefereeError::Unplayable(_)
        | RefereeError::Convert(_) => return Status::internal(STORED_GAME_UNREADABLE),
    };
    Status::new(code, error.to_string())
}
