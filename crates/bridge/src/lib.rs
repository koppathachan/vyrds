//! The glue between the Vyrds game client and the example app.
//!
//! - [`api`] is what `flutter_rust_bridge` shows to Dart: a link to a
//!   server, one handle per seat, and the game as plain values. Each of its
//!   functions passes values to `vyrds-client` and back.
//! - [`mapping`] turns the client's values into the values of [`api`], and
//!   the values Dart sends into the client's. It does no I/O.
//!
//! No rule of the game lives here: the client crate previews and the server
//! judges. This is the one crate of the workspace that may hold unsafe
//! code, and only in the generated module.
//!
//! The generated module is committed and never edited by hand, and rustfmt
//! is kept off it: the generator formats it its own way. After a change
//! under `src/api`, rewrite it and its Dart side with
//! `flutter_rust_bridge_codegen generate` in `flutter/vyrds_ui/example`.

pub mod api;
#[expect(
    unsafe_code,
    clippy::unwrap_used,
    reason = "the generated glue of flutter_rust_bridge crosses the C boundary, and unwraps where it writes to memory"
)]
#[rustfmt::skip]
mod frb_generated;
pub mod mapping;
