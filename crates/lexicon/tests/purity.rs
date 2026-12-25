use std::fs;
use std::path::{Path, PathBuf};

const FORBIDDEN: [&str; 6] = [
    "std::fs",
    "std::net",
    "std::time",
    "tokio",
    "std::env",
    "std::process",
];

// spec: word-list/a-compiled-word-list-answers-lookups
#[test]
fn the_sources_name_no_file_system_no_network_and_no_clock() {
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
    assert!(files.len() > 4, "the source files were not found");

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
