//! A view with and without its rack.
//!
//! A `GameView` is made for one seat and holds that seat's rack. A host
//! that shows a game to someone who holds no seat removes the rack first,
//! and can ask of encoded bytes whether they still hold one before it
//! passes them on.
//!
//! The view does not say who watches: [`without_rack`] keeps the `seat` of
//! the view it was given.

mod error;

use prost::Message;

use crate::v1;

pub use error::UnreadableView;

/// The same view with no rack. Every other field is untouched, the seat
/// the view was made for included.
pub fn without_rack(view: v1::GameView) -> v1::GameView {
    v1::GameView {
        rack: Vec::new(),
        ..view
    }
}

/// True when the encoded bytes of a view carry at least one rack tile.
///
/// Bytes that are no `GameView` are an error and never "no rack", so a
/// caller that holds back a view with a rack holds back those bytes too.
pub fn holds_rack(view: &[u8]) -> Result<bool, UnreadableView> {
    let view = v1::GameView::decode(view)?;
    Ok(!view.rack.is_empty())
}
