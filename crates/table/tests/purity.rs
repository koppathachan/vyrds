use std::fs;
use std::path::{Path, PathBuf};

const FORBIDDEN: [&str; 14] = [
    "tokio",
    "tonic",
    "rusqlite",
    "std::net",
    "std::fs",
    "std::time",
    "std::env",
    "std::io",
    "SystemTime",
    "Instant",
    "getrandom",
    "rand::",
    "tracing",
    "chacha20poly1305",
];

// spec: game-table/the-table-does-no-io
#[test]
fn the_table_names_no_network_no_file_no_clock_no_random_source_and_no_runtime() {
    let mut files: Vec<PathBuf> = Vec::new();
    let mut folders = vec![Path::new(env!("CARGO_MANIFEST_DIR")).join("src")];
    while let Some(folder) = folders.pop() {
        for entry in fs::read_dir(&folder).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                folders.push(path);
            } else if path.extension().is_some_and(|extension| extension == "rs") {
                files.push(path);
            }
        }
    }
    assert!(files.len() > 5, "the table's sources were not found");

    for path in files {
        let source = fs::read_to_string(&path).unwrap();
        for name in FORBIDDEN {
            assert!(!source.contains(name), "{} names {name}", path.display());
        }
    }
}
