use thiserror::Error;

/// Why a text is not an invite.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Error)]
pub enum InviteError {
    #[error("an invite starts with vyrds1. and this text does not")]
    Prefix,
    #[error("the invite holds a character that is not URL-safe base64 without padding")]
    NotBase64,
    #[error("an invite holds 80 bytes, and this one holds {bytes}")]
    Length { bytes: usize },
}
