use std::fs;
use std::path::{Path, PathBuf};

const PURE_MODULES: [&str; 5] = ["keys", "invite", "names", "table", "requests"];

const FORBIDDEN: [&str; 11] = [
    "tokio",
    "tonic",
    "std::net",
    "std::fs",
    "std::time",
    "std::env",
    "SystemTime",
    "Instant",
    "getrandom",
    "crate::transport",
    "crate::session",
];

// spec: game-client/the-clients-core-does-no-io
#[test]
fn the_core_names_no_network_no_file_no_clock_and_no_runtime() {
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");

    for module in PURE_MODULES {
        let mut files: Vec<PathBuf> = Vec::new();
        let mut folders = vec![source.join(module)];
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
        assert!(files.len() >= 2, "the sources of {module} were not found");

        for path in files {
            let text = fs::read_to_string(&path).unwrap();
            for name in FORBIDDEN {
                assert!(!text.contains(name), "{} names {name}", path.display());
            }
        }
    }
}

// spec: game-client/the-clients-core-does-no-io
#[test]
fn only_the_session_asks_the_system_for_random_bytes() {
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut askers = Vec::new();
    let mut folders = vec![source.clone()];
    while let Some(folder) = folders.pop() {
        for entry in fs::read_dir(&folder).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                folders.push(path);
            } else if fs::read_to_string(&path).unwrap().contains("getrandom::") {
                askers.push(path.strip_prefix(&source).unwrap().to_owned());
            }
        }
    }
    askers.sort();

    assert_eq!(
        askers,
        [
            Path::new("session/error.rs"),
            Path::new("session/random.rs")
        ]
    );
}
