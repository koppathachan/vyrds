//! The settings of the server: a TOML file named on the command line, or
//! values built in code.
//!
//! | Key | Meaning |
//! |---|---|
//! | `listen` | The address and port to listen on |
//! | `data_dir` | The folder for the database |
//! | `ruleset` | The ruleset file for new games |
//! | `word_lists` | The compiled word list files; new games pin the newest |
//! | `max_games` | The cap on stored games (default 100,000) |
//! | `[tls] certificate`, `[tls] private_key` | PEM files |
//! | `[knock] address`, `[knock] ca_certificate` | The knock target and, optionally, the certificate to trust for it |
//!
//! A relative path is read from the folder of the settings file. An unknown
//! key is refused, so a typing mistake cannot silently disable a setting.

mod error;

use std::fs;
use std::net::SocketAddr;
use std::path::{Path, PathBuf};

use serde::Deserialize;

pub use error::ConfigError;

/// The cap on stored games when the settings name none.
pub const DEFAULT_MAX_GAMES: u64 = 100_000;

/// Everything the server is started with.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Settings {
    pub listen: SocketAddr,
    pub data_dir: PathBuf,
    pub ruleset: PathBuf,
    pub word_lists: Vec<PathBuf>,
    pub max_games: u64,
    pub tls: TlsSettings,
    pub knock: Option<KnockSettings>,
}

/// The certificate and the private key the server serves TLS with, as PEM
/// files.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TlsSettings {
    pub certificate: PathBuf,
    pub private_key: PathBuf,
}

/// Where turn knocks go: an `https://` address, or `http://` for a target
/// on the same machine, and the PEM certificate to trust for it when it is
/// not one a public authority signed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KnockSettings {
    pub address: String,
    pub ca_certificate: Option<PathBuf>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SettingsFile {
    listen: Option<String>,
    data_dir: Option<PathBuf>,
    ruleset: Option<PathBuf>,
    word_lists: Option<Vec<PathBuf>>,
    max_games: Option<u64>,
    tls: Option<TlsFile>,
    knock: Option<KnockFile>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct TlsFile {
    certificate: Option<PathBuf>,
    private_key: Option<PathBuf>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct KnockFile {
    address: Option<String>,
    ca_certificate: Option<PathBuf>,
}

const KEYS: [&str; 7] = [
    "listen",
    "data_dir",
    "ruleset",
    "word_lists",
    "max_games",
    "tls",
    "knock",
];
const TLS_KEYS: [&str; 2] = ["certificate", "private_key"];
const KNOCK_KEYS: [&str; 2] = ["address", "ca_certificate"];

impl Settings {
    /// Reads a settings file.
    pub fn load(path: &Path) -> Result<Settings, ConfigError> {
        let text = fs::read_to_string(path).map_err(|cause| ConfigError::Unreadable {
            path: path.to_owned(),
            cause,
        })?;
        Settings::parse(&text, path)
    }

    /// Reads the text of a settings file. `path` is where the text came
    /// from: it is named in every refusal, and relative paths in the text
    /// are read from its folder.
    pub fn parse(text: &str, path: &Path) -> Result<Settings, ConfigError> {
        let table: toml::Table = toml::from_str(text).map_err(|cause| ConfigError::NotToml {
            path: path.to_owned(),
            cause: Box::new(cause),
        })?;
        if let Some(key) = unknown_key(&table) {
            return Err(ConfigError::UnknownKey {
                path: path.to_owned(),
                key,
            });
        }
        let file: SettingsFile = toml::from_str(text).map_err(|cause| ConfigError::WrongKind {
            path: path.to_owned(),
            cause: Box::new(cause),
        })?;

        let missing = |key: &'static str| ConfigError::MissingKey {
            path: path.to_owned(),
            key,
        };
        let folder = path.parent().unwrap_or_else(|| Path::new(""));
        let from_folder = |named: PathBuf| folder.join(named);

        let listen = file.listen.ok_or_else(|| missing("listen"))?;
        let listen = listen
            .parse::<SocketAddr>()
            .map_err(|_| ConfigError::BadListen {
                path: path.to_owned(),
                value: listen,
            })?;
        let tls = file.tls.ok_or_else(|| missing("tls"))?;
        let knock = match file.knock {
            Some(knock) => Some(KnockSettings {
                address: knock.address.ok_or_else(|| missing("knock.address"))?,
                ca_certificate: knock.ca_certificate.map(from_folder),
            }),
            None => None,
        };
        Ok(Settings {
            listen,
            data_dir: from_folder(file.data_dir.ok_or_else(|| missing("data_dir"))?),
            ruleset: from_folder(file.ruleset.ok_or_else(|| missing("ruleset"))?),
            word_lists: file
                .word_lists
                .ok_or_else(|| missing("word_lists"))?
                .into_iter()
                .map(from_folder)
                .collect(),
            max_games: file.max_games.unwrap_or(DEFAULT_MAX_GAMES),
            tls: TlsSettings {
                certificate: from_folder(
                    tls.certificate.ok_or_else(|| missing("tls.certificate"))?,
                ),
                private_key: from_folder(
                    tls.private_key.ok_or_else(|| missing("tls.private_key"))?,
                ),
            },
            knock,
        })
    }
}

/// The first key of the file that is not a setting, with its section.
fn unknown_key(table: &toml::Table) -> Option<String> {
    if let Some(key) = table.keys().find(|key| !KEYS.contains(&key.as_str())) {
        return Some(key.clone());
    }
    [("tls", TLS_KEYS), ("knock", KNOCK_KEYS)]
        .into_iter()
        .find_map(|(section, known)| {
            let inner = table.get(section)?.as_table()?;
            let key = inner.keys().find(|key| !known.contains(&key.as_str()))?;
            Some(format!("{section}.{key}"))
        })
}
