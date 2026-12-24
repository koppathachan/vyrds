use super::error::SessionError;
use crate::keys::RootSecret;

/// Fresh random bytes from the operating system.
pub(super) fn bytes<const N: usize>() -> Result<[u8; N], SessionError> {
    let mut drawn = [0u8; N];
    getrandom::fill(&mut drawn)?;
    Ok(drawn)
}

impl RootSecret {
    /// A new root secret from the operating system's random source. The
    /// app keeps it; nothing here stores it or sends it.
    pub fn generate() -> Result<RootSecret, SessionError> {
        Ok(RootSecret::from_bytes(bytes()?))
    }
}
