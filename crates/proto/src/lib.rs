//! The Vyrds wire contract `vyrds.v1`: the generated messages; the bytes a
//! seat signs for a call and the signed payload built from them; the
//! conversions between wire messages and the values of the rules and
//! lexicon crates; the refusal of a move as the wire carries it; and a view
//! with and without its rack.
//!
//! The crate builds with no gRPC library. The generated client and server
//! are behind the feature `grpc`, which is off by default: a program that
//! judges or shows a game over its own channel leaves it off, and the
//! server and the client turn it on.
//!
//! [`Message`] is the trait every message is encoded and decoded with, so a
//! program that holds only bytes needs no other crate for them.
//!
//! The generated code is committed, so building needs no `protoc`. The test
//! `generated_code` fails when it differs from what `proto/vyrds/v1`
//! generates, and rewrites it when run with `VYRDS_UPDATE_GENERATED=1`.

pub mod convert;
pub mod refusal;
pub mod signing;
pub mod view;

pub use prost::Message;

/// The generated code of the package `vyrds.v1`. It is never edited by hand.
pub mod v1 {
    include!("generated/vyrds.v1.rs");
}
