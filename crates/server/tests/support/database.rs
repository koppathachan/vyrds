//! The database file read directly, as someone who took the file would
//! read it.

use std::collections::BTreeMap;

use rusqlite::Connection;
use rusqlite::types::Value;

/// Every table of a database with its columns: name and declared type.
pub fn schema(database: &Connection) -> BTreeMap<String, Vec<(String, String)>> {
    let tables: Vec<String> = database
        .prepare("SELECT name FROM sqlite_schema WHERE type = 'table'")
        .unwrap()
        .query_map([], |row| row.get(0))
        .unwrap()
        .map(|name| name.unwrap())
        .collect();
    tables
        .into_iter()
        .map(|table| {
            let columns = database
                .prepare("SELECT name, type FROM pragma_table_info(?1)")
                .unwrap()
                .query_map([&table], |row| Ok((row.get(0)?, row.get(1)?)))
                .unwrap()
                .map(|column| column.unwrap())
                .collect();
            (table, columns)
        })
        .collect()
}

/// Every value of the rows of a game, as column and value, from the three
/// tables that hold games.
pub fn rows_of(database: &Connection, game_id: &[u8]) -> Vec<(String, Value)> {
    let mut values = Vec::new();
    for (table, key) in [("games", "id"), ("seats", "game_id"), ("moves", "game_id")] {
        let mut statement = database
            .prepare(&format!("SELECT * FROM {table} WHERE {key} = ?1"))
            .unwrap();
        let names: Vec<String> = statement
            .column_names()
            .map(|name| format!("{table}.{name}"))
            .collect();
        let mut rows = statement.query([game_id]).unwrap();
        while let Some(row) = rows.next().unwrap() {
            for (at, name) in names.iter().enumerate() {
                values.push((name.clone(), row.get::<_, Value>(at).unwrap()));
            }
        }
    }
    values
}

/// Every value of every row of a database.
pub fn every_value(database: &Connection) -> Vec<Value> {
    let mut values = Vec::new();
    for table in ["meta", "rulesets", "games", "seats", "moves"] {
        let mut statement = database.prepare(&format!("SELECT * FROM {table}")).unwrap();
        let columns = statement.column_count();
        let mut rows = statement.query([]).unwrap();
        while let Some(row) = rows.next().unwrap() {
            for at in 0..columns {
                values.push(row.get::<_, Value>(at).unwrap());
            }
        }
    }
    values
}
