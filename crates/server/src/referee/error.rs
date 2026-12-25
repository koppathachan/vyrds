use thiserror::Error;
use vyrds_lexicon::ListId;
use vyrds_proto::convert::ConvertError;
use vyrds_rules::ReplayError;

/// Why the referee does not serve a request. A move the rules refuse is not
/// one of these: it is answered with a refusal and the unchanged view.
#[derive(Clone, Debug, PartialEq, Eq, Error)]
pub enum RefereeError {
    #[error("a game has two to four seats, not {players}")]
    PlayerCount { players: u32 },
    #[error("the server holds its limit of {limit} games and opens no more")]
    GameCapReached { limit: u64 },
    #[error("the request carries no signed payload")]
    NoPayload,
    #[error("a signature is 64 bytes, and this one has {length}")]
    SignatureLength { length: usize },
    #[error("a public key is 32 bytes, and this one has {length}")]
    KeyLength { length: usize },
    #[error("a game id is 16 bytes, and this one has {length}")]
    GameIdLength { length: usize },
    #[error("a join secret is 32 bytes, and this one has {length}")]
    JoinSecretLength { length: usize },
    #[error("a name is at most {limit} bytes, and this one has {length}")]
    NameTooLong { length: usize, limit: usize },
    #[error("a knock handle is at most {limit} bytes, and this one has {length}")]
    HandleTooLong { length: usize, limit: usize },
    #[error("the signed payload is not the body of {call}")]
    UnreadableBody { call: &'static str },
    #[error("the signature does not verify")]
    BadSignature,
    #[error("the join secret is not the game's")]
    WrongJoinSecret,
    #[error("the server holds no such game")]
    NoSuchGame,
    #[error("the game has no seat {seat} that is taken")]
    NoSuchSeat { seat: u32 },
    #[error("every seat of the game is taken")]
    GameFull,
    #[error("the ruleset the game is pinned to cannot be read")]
    RulesetGone,
    #[error("the server does not hold the word list {id} the game is pinned to")]
    WordListGone { id: ListId },
    /// The stored move at this zero-based position is not a move message.
    #[error("stored move {} cannot be read", .number.saturating_add(1))]
    StoredMove { number: usize },
    #[error("the stored game does not replay: {0}")]
    Unplayable(#[from] ReplayError),
    #[error(transparent)]
    Convert(#[from] ConvertError),
}
