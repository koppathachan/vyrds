use std::io;
use std::path::PathBuf;

use thiserror::Error;

/// Why a settings file cannot be used. Every message names the file, and
/// the key where one is at fault.
#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("the settings file {} cannot be read: {cause}", .path.display())]
    Unreadable { path: PathBuf, cause: io::Error },
    #[error("the settings file {} is not TOML: {cause}", .path.display())]
    NotToml {
        path: PathBuf,
        cause: Box<toml::de::Error>,
    },
    #[error("the settings file {} holds the unknown key {key}", .path.display())]
    UnknownKey { path: PathBuf, key: String },
    #[error("the settings file {} lacks the key {key}", .path.display())]
    MissingKey { path: PathBuf, key: &'static str },
    #[error("the settings file {} has a value of the wrong kind: {cause}", .path.display())]
    WrongKind {
        path: PathBuf,
        cause: Box<toml::de::Error>,
    },
    #[error(
        "the settings file {} has the key listen with {value:?}, which is not an address and a port",
        .path.display()
    )]
    BadListen { path: PathBuf, value: String },
}
