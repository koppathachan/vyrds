/// The schema this server writes and reads.
pub const SCHEMA_VERSION: u32 = 1;

pub(super) const VERSION_KEY: &str = "schema_version";

/// Five tables and no more. No column holds a time, and no table keeps
/// the order its rows were written in: the tables of games, seats and
/// moves are ordered by their random game id.
pub(super) const SCHEMA: &str = "
CREATE TABLE meta (
    key TEXT PRIMARY KEY NOT NULL,
    value INTEGER NOT NULL
) STRICT, WITHOUT ROWID;

CREATE TABLE rulesets (
    hash BLOB PRIMARY KEY NOT NULL CHECK (length(hash) = 32),
    message BLOB NOT NULL
) STRICT, WITHOUT ROWID;

CREATE TABLE games (
    id BLOB PRIMARY KEY NOT NULL CHECK (length(id) = 16),
    players INTEGER NOT NULL CHECK (players BETWEEN 2 AND 4),
    seed BLOB NOT NULL CHECK (length(seed) = 32),
    join_secret_hash BLOB NOT NULL CHECK (length(join_secret_hash) = 32),
    ruleset_hash BLOB NOT NULL REFERENCES rulesets (hash),
    word_list TEXT NOT NULL
) STRICT, WITHOUT ROWID;

CREATE TABLE seats (
    game_id BLOB NOT NULL REFERENCES games (id),
    seat INTEGER NOT NULL CHECK (seat BETWEEN 0 AND 3),
    public_key BLOB NOT NULL CHECK (length(public_key) = 32),
    name BLOB NOT NULL CHECK (length(name) <= 256),
    knock_handle BLOB NOT NULL CHECK (length(knock_handle) <= 128),
    PRIMARY KEY (game_id, seat),
    UNIQUE (game_id, public_key)
) STRICT, WITHOUT ROWID;

CREATE TABLE moves (
    game_id BLOB NOT NULL,
    number INTEGER NOT NULL CHECK (number >= 0),
    seat INTEGER NOT NULL,
    message BLOB NOT NULL,
    PRIMARY KEY (game_id, number),
    FOREIGN KEY (game_id, seat) REFERENCES seats (game_id, seat)
) STRICT, WITHOUT ROWID;
";
