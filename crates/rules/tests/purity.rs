use std::fs;
use std::path::{Path, PathBuf};

const FORBIDDEN: [&str; 7] = [
    "std::net",
    "std::fs",
    "std::time",
    "std::env",
    "std::thread",
    "std::process",
    "std::io",
];

// spec: game-replay/the-rules-crate-takes-nothing-from-outside
#[test]
fn the_sources_name_no_outside_module() {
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
    assert!(files.len() > 1, "the source files were not found");

    for path in files {
        let source = fs::read_to_string(&path).unwrap();
        for module in FORBIDDEN {
            assert!(
                !source.contains(module),
                "{} names {module}",
                path.display()
            );
        }
    }
}

// spec: game-replay/the-rules-crate-takes-nothing-from-outside
#[test]
fn the_manifest_lists_no_dependencies() {
    let manifest =
        fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml")).unwrap();

    for line in manifest.lines().map(str::trim) {
        assert!(
            !(line.starts_with('[') && line.contains("dependencies")),
            "the manifest has the table {line}"
        );
    }
    assert!(manifest.contains("name = \"vyrds-rules\""));
}
