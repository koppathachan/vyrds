//! The Vyrds game server: the referee of a game between two to four seats.
//!
//! It holds each game's seed, checks every move with the rules crate, and
//! shows each seat its own rack and never another's. It has no accounts: a
//! seat is one public key, given when the seat is joined, and every request
//! for a seat is signed with it. It serves gRPC over TLS only.
//!
//! What a program or a client's tests use:
//!
//! - [`Settings`]: the settings, from a TOML file or built in code.
//! - [`start`] and [`Running`]: a listening server and the handle that
//!   stops it.
//! - [`Service`]: the `GameService` alone, with no listener.
//! - [`dev_cert`]: a self-signed certificate for local play.
//! - [`knock::KnockTarget`] and [`knock::GrpcKnock`]: where turn knocks go.
//!
//! Every decision is made by the crate `vyrds-referee`, which this crate
//! holds no copy of; [`referee`] is that crate under its old path.
//!
//! Internal API, public so that the tests in `tests/` can drive it; it is
//! not for other crates and may change:
//!
//! - [`store`]: the SQLite database.
//! - [`service::Hub`] and [`service::status_for`]: the hub that wakes
//!   watchers, and the status of a refused request.

pub mod config;
pub mod dev_cert;
pub mod knock;
pub mod service;
pub mod store;

pub use vyrds_referee as referee;

pub use config::{ConfigError, KnockSettings, Settings, TlsSettings};
pub use service::{Running, ServeError, Service, ServiceError, StartError, start};
