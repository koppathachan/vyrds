use std::fmt;

/// The 32 bytes a game's bag order comes from.
///
/// Whoever knows the seed knows every draw of the game, so its bytes are
/// left out of the debug output.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Seed(pub [u8; 32]);

impl fmt::Debug for Seed {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("Seed").finish_non_exhaustive()
    }
}
