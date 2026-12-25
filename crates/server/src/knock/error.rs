use thiserror::Error;

/// Why a knock target cannot be set up, or why a knock did not arrive.
#[derive(Debug, Error)]
pub enum KnockError {
    #[error("the knock address {address} is not an http:// or https:// address")]
    Address { address: String },
    #[error("the knock target cannot be set up: {0}")]
    Transport(#[from] tonic::transport::Error),
    #[error("the knock target answered {code:?}")]
    Refused { code: tonic::Code },
    /// For targets that are not the gRPC one.
    #[error("the knock was not delivered")]
    NotDelivered,
}
