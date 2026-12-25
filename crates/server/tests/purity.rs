use std::fs;
use std::path::{Path, PathBuf};

const FORBIDDEN: [&str; 14] = [
    "tokio",
    "rusqlite",
    "tonic",
    "std::net",
    "std::fs",
    "std::time",
    "std::env",
    "std::io",
    "SystemTime",
    "Instant",
    "getrandom",
    "tracing",
    "crate::store",
    "crate::service",
];

// spec: game-server/the-server-referees-every-move
#[test]
fn the_referee_names_no_store_no_network_no_clock_and_no_runtime() {
    let mut files: Vec<PathBuf> = Vec::new();
    let mut folders = vec![Path::new(env!("CARGO_MANIFEST_DIR")).join("src/referee")];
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
    assert!(files.len() > 5, "the referee's sources were not found");

    for path in files {
        let source = fs::read_to_string(&path).unwrap();
        for name in
            FORBIDDEN
                .into_iter()
                .chain(["crate::knock", "crate::config", "crate::dev_cert"])
        {
            assert!(!source.contains(name), "{} names {name}", path.display());
        }
    }
}
