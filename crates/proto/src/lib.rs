//! The Vyrds wire contract `vyrds.v1`: the generated messages, client and
//! server; the bytes a seat signs for a call; the conversions between wire
//! messages and the values of the rules and lexicon crates; and the refusal
//! of a move as the wire carries it.
//!
//! The generated code is committed, so building needs no `protoc`. The test
//! `generated_code` fails when it differs from what `proto/vyrds/v1`
//! generates, and rewrites it when run with `VYRDS_UPDATE_GENERATED=1`.

pub mod convert;
pub mod refusal;
pub mod signing;

/// The generated code of the package `vyrds.v1`. It is never edited by hand.
pub mod v1 {
    include!("generated/vyrds.v1.rs");
}
