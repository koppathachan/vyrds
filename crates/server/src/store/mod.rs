//! The store: one SQLite file, `vyrds.sqlite3`, in the data folder.
//!
//! It holds rulesets, games, seats and moves as bytes, and the schema
//! version. It holds no account, no name in clear and no time. It decides
//! nothing: a change is decided by the caller inside one transaction, so
//! that what was read is still true when the change is written.

mod error;
mod schema;

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};
use std::time::Duration;

use rusqlite::{Connection, OptionalExtension, Transaction, TransactionBehavior, params};
use sha2::{Digest, Sha256};
use vyrds_lexicon::ListId;
use vyrds_rules::Seed;

use crate::referee::{
    Change, GAME_ID_LEN, GameId, GameRecord, HASH_LEN, PUBLIC_KEY_LEN, SEED_LEN, SeatRecord,
    StoredGame, StoredMove,
};

pub use error::StoreError;
pub use schema::SCHEMA_VERSION;

/// The name of the database file in the data folder.
pub const FILE_NAME: &str = "vyrds.sqlite3";

const BUSY_TIMEOUT: Duration = Duration::from_secs(5);

/// The database, behind one connection. Every method blocks; async code
/// calls it from a blocking task.
#[derive(Debug)]
pub struct Store {
    path: PathBuf,
    connection: Mutex<Connection>,
}

impl Store {
    /// Opens the database of a data folder, and makes the folder and the
    /// database when they are not there. A database written by a newer
    /// server is refused.
    pub fn open(data_dir: &Path) -> Result<Store, StoreError> {
        fs::create_dir_all(data_dir).map_err(|cause| StoreError::Folder {
            path: data_dir.to_owned(),
            cause,
        })?;
        let path = data_dir.join(FILE_NAME);
        let mut connection = Connection::open(&path).map_err(|cause| StoreError::Open {
            path: path.clone(),
            cause,
        })?;
        connection.busy_timeout(BUSY_TIMEOUT)?;
        connection.pragma_update(None, "journal_mode", "WAL")?;
        connection.pragma_update(None, "foreign_keys", "ON")?;
        prepare_schema(&mut connection, &path)?;
        Ok(Store {
            path,
            connection: Mutex::new(connection),
        })
    }

    /// The database file.
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// The schema version the database holds.
    pub fn schema_version(&self) -> Result<i64, StoreError> {
        Ok(stored_version(&*self.lock()?)?)
    }

    /// How many games are stored.
    pub fn game_count(&self) -> Result<u64, StoreError> {
        count_games(&*self.lock()?)
    }

    /// Stores the bytes of a `Ruleset` message under their SHA-256, once,
    /// and returns that hash.
    pub fn put_ruleset(&self, message: &[u8]) -> Result<[u8; HASH_LEN], StoreError> {
        let hash: [u8; HASH_LEN] = Sha256::digest(message).into();
        self.lock()?.execute(
            "INSERT INTO rulesets (hash, message) VALUES (?1, ?2) ON CONFLICT (hash) DO NOTHING",
            params![hash, message],
        )?;
        Ok(hash)
    }

    /// The bytes of the `Ruleset` message stored under a hash.
    pub fn ruleset(&self, hash: &[u8; HASH_LEN]) -> Result<Option<Vec<u8>>, StoreError> {
        Ok(self
            .lock()?
            .query_row(
                "SELECT message FROM rulesets WHERE hash = ?1",
                params![hash],
                |row| row.get(0),
            )
            .optional()?)
    }

    /// A game as it is stored, with the bytes of its ruleset.
    pub fn game(&self, id: &GameId) -> Result<Option<StoredGame>, StoreError> {
        load_game(&*self.lock()?, id)
    }

    /// Opens a game in one transaction: `decide` is told how many games
    /// are stored and gives the game to store, or none, with the answer to
    /// pass on. So a cap on games holds however many requests race.
    pub fn open_game<T>(
        &self,
        decide: impl FnOnce(u64) -> (Option<GameRecord>, T),
    ) -> Result<T, StoreError> {
        let mut connection = self.lock()?;
        let transaction = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let (record, answer) = decide(count_games(&transaction)?);
        if let Some(record) = record {
            insert_game(&transaction, &record)?;
        }
        transaction.commit()?;
        Ok(answer)
    }

    /// Changes a game in one transaction: `decide` is given the game as it
    /// is stored, or nothing when there is no such game, and gives the
    /// change to store, or none, with the answer to pass on. So two
    /// requests cannot both append the same move number.
    pub fn change_game<T>(
        &self,
        id: &GameId,
        decide: impl FnOnce(Option<StoredGame>) -> (Option<Change>, T),
    ) -> Result<T, StoreError> {
        let mut connection = self.lock()?;
        let transaction = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let (change, answer) = decide(load_game(&transaction, id)?);
        if let Some(change) = change {
            write_change(&transaction, id, &change)?;
        }
        transaction.commit()?;
        Ok(answer)
    }

    fn lock(&self) -> Result<MutexGuard<'_, Connection>, StoreError> {
        self.connection.lock().map_err(|_| StoreError::Poisoned)
    }
}

fn prepare_schema(connection: &mut Connection, path: &Path) -> Result<(), StoreError> {
    let transaction = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let has_meta: bool = transaction.query_row(
        "SELECT EXISTS (SELECT 1 FROM sqlite_schema WHERE type = 'table' AND name = 'meta')",
        [],
        |row| row.get(0),
    )?;
    if has_meta {
        let found = stored_version(&transaction)?;
        let supported = SCHEMA_VERSION;
        if found > i64::from(supported) {
            return Err(StoreError::NewerSchema {
                path: path.to_owned(),
                found,
                supported,
            });
        }
        if found != i64::from(supported) {
            return Err(StoreError::UnknownSchema {
                path: path.to_owned(),
                found,
                supported,
            });
        }
    } else {
        transaction.execute_batch(schema::SCHEMA)?;
        transaction.execute(
            "INSERT INTO meta (key, value) VALUES (?1, ?2)",
            params![schema::VERSION_KEY, SCHEMA_VERSION],
        )?;
    }
    transaction.commit()?;
    Ok(())
}

fn stored_version(connection: &Connection) -> Result<i64, rusqlite::Error> {
    connection.query_row(
        "SELECT value FROM meta WHERE key = ?1",
        params![schema::VERSION_KEY],
        |row| row.get(0),
    )
}

fn count_games(connection: &Connection) -> Result<u64, StoreError> {
    let games: i64 = connection.query_row("SELECT count(*) FROM games", [], |row| row.get(0))?;
    u64::try_from(games).map_err(|_| StoreError::Corrupt {
        what: "count of games",
    })
}

/// A count or an index as the database holds it.
fn to_stored(number: usize, what: &'static str) -> Result<i64, StoreError> {
    i64::try_from(number).map_err(|_| StoreError::Corrupt { what })
}

/// A count or an index read from the database.
fn from_stored(number: i64, what: &'static str) -> Result<usize, StoreError> {
    usize::try_from(number).map_err(|_| StoreError::Corrupt { what })
}

fn load_game(connection: &Connection, id: &GameId) -> Result<Option<StoredGame>, StoreError> {
    type GameRow = (
        i64,
        [u8; SEED_LEN],
        [u8; HASH_LEN],
        [u8; HASH_LEN],
        String,
        Vec<u8>,
    );
    let row: Option<GameRow> = connection
        .query_row(
            "SELECT games.players, games.seed, games.join_secret_hash, games.ruleset_hash,
                    games.word_list, rulesets.message
             FROM games JOIN rulesets ON rulesets.hash = games.ruleset_hash
             WHERE games.id = ?1",
            params![id.0],
            |row| {
                Ok((
                    row.get(0)?,
                    row.get(1)?,
                    row.get(2)?,
                    row.get(3)?,
                    row.get(4)?,
                    row.get(5)?,
                ))
            },
        )
        .optional()?;
    let Some((players, seed, join_secret_hash, ruleset_hash, word_list, ruleset)) = row else {
        return Ok(None);
    };
    let players = from_stored(players, "player count")?;
    let word_list: ListId = word_list.parse().map_err(|_| StoreError::Corrupt {
        what: "word list identity",
    })?;

    let mut seats = Vec::new();
    let mut statement = connection.prepare(
        "SELECT seat, public_key, name, knock_handle FROM seats WHERE game_id = ?1 ORDER BY seat",
    )?;
    let rows = statement.query_map(params![id.0], |row| {
        let seat: i64 = row.get(0)?;
        let public_key: [u8; PUBLIC_KEY_LEN] = row.get(1)?;
        Ok((
            seat,
            SeatRecord {
                public_key,
                name: row.get(2)?,
                knock_handle: row.get(3)?,
            },
        ))
    })?;
    for row in rows {
        let (seat, record) = row?;
        if from_stored(seat, "seat number")? != seats.len() {
            return Err(StoreError::Corrupt {
                what: "order of seats",
            });
        }
        seats.push(record);
    }

    let mut moves = Vec::new();
    let mut statement = connection
        .prepare("SELECT number, seat, message FROM moves WHERE game_id = ?1 ORDER BY number")?;
    let rows = statement.query_map(params![id.0], |row| {
        let number: i64 = row.get(0)?;
        let seat: i64 = row.get(1)?;
        let message: Vec<u8> = row.get(2)?;
        Ok((number, seat, message))
    })?;
    for row in rows {
        let (number, seat, message) = row?;
        if from_stored(number, "move number")? != moves.len() {
            return Err(StoreError::Corrupt {
                what: "order of moves",
            });
        }
        moves.push(StoredMove {
            seat: from_stored(seat, "seat of a move")?,
            message,
        });
    }

    Ok(Some(StoredGame {
        record: GameRecord {
            id: *id,
            players,
            seed: Seed(seed),
            join_secret_hash,
            ruleset_hash,
            word_list,
            seats,
            moves,
        },
        ruleset,
    }))
}

fn insert_game(transaction: &Transaction<'_>, record: &GameRecord) -> Result<(), StoreError> {
    let id: [u8; GAME_ID_LEN] = record.id.0;
    transaction.execute(
        "INSERT INTO games (id, players, seed, join_secret_hash, ruleset_hash, word_list)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        params![
            id,
            to_stored(record.players, "player count")?,
            record.seed.0,
            record.join_secret_hash,
            record.ruleset_hash,
            record.word_list.to_string(),
        ],
    )?;
    for (seat, taken) in record.seats.iter().enumerate() {
        insert_seat(
            transaction,
            &record.id,
            seat,
            &taken.public_key,
            &taken.name,
        )?;
        set_knock_handle(transaction, &record.id, seat, &taken.knock_handle)?;
    }
    for (number, stored) in record.moves.iter().enumerate() {
        insert_move(
            transaction,
            &record.id,
            number,
            stored.seat,
            &stored.message,
        )?;
    }
    Ok(())
}

fn write_change(
    transaction: &Transaction<'_>,
    id: &GameId,
    change: &Change,
) -> Result<(), StoreError> {
    match change {
        Change::TakeSeat {
            seat,
            public_key,
            name,
        } => insert_seat(transaction, id, *seat, public_key, name),
        Change::AppendMove {
            number,
            seat,
            message,
        } => insert_move(transaction, id, *number, *seat, message),
        Change::SetKnockHandle { seat, handle } => set_knock_handle(transaction, id, *seat, handle),
    }
}

fn insert_seat(
    transaction: &Transaction<'_>,
    id: &GameId,
    seat: usize,
    public_key: &[u8; PUBLIC_KEY_LEN],
    name: &[u8],
) -> Result<(), StoreError> {
    transaction.execute(
        "INSERT INTO seats (game_id, seat, public_key, name, knock_handle)
         VALUES (?1, ?2, ?3, ?4, x'')",
        params![id.0, to_stored(seat, "seat number")?, public_key, name],
    )?;
    Ok(())
}

fn insert_move(
    transaction: &Transaction<'_>,
    id: &GameId,
    number: usize,
    seat: usize,
    message: &[u8],
) -> Result<(), StoreError> {
    transaction.execute(
        "INSERT INTO moves (game_id, number, seat, message) VALUES (?1, ?2, ?3, ?4)",
        params![
            id.0,
            to_stored(number, "move number")?,
            to_stored(seat, "seat of a move")?,
            message
        ],
    )?;
    Ok(())
}

fn set_knock_handle(
    transaction: &Transaction<'_>,
    id: &GameId,
    seat: usize,
    handle: &[u8],
) -> Result<(), StoreError> {
    let changed = transaction.execute(
        "UPDATE seats SET knock_handle = ?3 WHERE game_id = ?1 AND seat = ?2",
        params![id.0, to_stored(seat, "seat number")?, handle],
    )?;
    if changed == 1 {
        Ok(())
    } else {
        Err(StoreError::Corrupt {
            what: "seat of a knock handle",
        })
    }
}
