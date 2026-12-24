#![allow(
    dead_code,
    clippy::unwrap_used,
    clippy::expect_used,
    reason = "shared test helpers"
)]

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use vyrds_rules as rules;

/// The workspace's manifest.
pub const WORKSPACE_MANIFEST: &str = "Cargo.toml";

/// The folder of the workspace's crates; the tests read each crate's
/// `Cargo.toml` and nothing else of it.
pub const CRATES: &str = "crates";

pub const EXAMPLE_PUBSPEC: &str = "flutter/vyrds_ui/example/pubspec.yaml";

/// The Dart side of the generated bindings.
pub const DART_BINDINGS: &str = "flutter/vyrds_ui/example/lib/src/rust/frb_generated.dart";

/// The paths outside this crate that its tests read. A test reaches them
/// only through [`outside`], so this list cannot drift from what is read.
const OUTSIDE_PATHS: [&str; 4] = [WORKSPACE_MANIFEST, CRATES, EXAMPLE_PUBSPEC, DART_BINDINGS];

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .expect("the crate sits two folders below the repository root")
        .to_owned()
}

/// The full path of a declared path outside this crate.
pub fn outside(path: &str) -> PathBuf {
    assert!(
        OUTSIDE_PATHS.contains(&path),
        "{path} is not a declared outside path of the vyrds-bridge tests"
    );
    repo_root().join(path)
}

pub fn manifest(path: &Path) -> toml::Table {
    let text = fs::read_to_string(path)
        .unwrap_or_else(|error| panic!("{} is not read: {error}", path.display()));
    toml::from_str(&text).unwrap_or_else(|error| panic!("{} is not TOML: {error}", path.display()))
}

/// The manifest of every crate of the workspace, by package name.
pub fn crate_manifests() -> Vec<(String, toml::Table)> {
    let mut found = Vec::new();
    for entry in fs::read_dir(outside(CRATES)).expect("the crates folder is read") {
        let path = entry
            .expect("a folder entry is read")
            .path()
            .join("Cargo.toml");
        if !path.is_file() {
            continue;
        }
        let manifest = manifest(&path);
        let name = manifest["package"]["name"]
            .as_str()
            .expect("a package has a name")
            .to_owned();
        found.push((name, manifest));
    }
    found.sort_by(|a, b| a.0.cmp(&b.0));
    found
}

/// Every hand-written source file of this crate: all of `src` but the
/// generated module.
pub fn hand_written_sources() -> Vec<(PathBuf, String)> {
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = Vec::new();
    let mut folders = vec![source.clone()];
    while let Some(folder) = folders.pop() {
        for entry in fs::read_dir(&folder).expect("a source folder is read") {
            let path = entry.expect("a folder entry is read").path();
            if path.is_dir() {
                folders.push(path);
            } else if path.extension().is_some_and(|extension| extension == "rs")
                && path
                    .file_name()
                    .is_some_and(|name| name != "frb_generated.rs")
            {
                let text = fs::read_to_string(&path).expect("a source file is read");
                let relative = path
                    .strip_prefix(&source)
                    .expect("a source file is under src")
                    .to_owned();
                files.push((relative, text));
            }
        }
    }
    files.sort();
    files
}

/// A board of three rows and five columns whose centre doubles a word and
/// whose last cell triples a letter.
pub fn small_ruleset() -> Arc<rules::Ruleset> {
    let mut board = vec![vec![rules::CellBonus { letter: 1, word: 1 }; 5]; 3];
    board[1][2] = rules::CellBonus { letter: 1, word: 2 };
    board[2][4] = rules::CellBonus { letter: 3, word: 1 };
    let spec = rules::RulesetSpec {
        board,
        letters: vec![
            rules::LetterSpec {
                letter: 'A',
                count: 9,
                points: 1,
            },
            rules::LetterSpec {
                letter: 'X',
                count: 1,
                points: 8,
            },
        ],
        blanks: 2,
        rack_size: 7,
        all_tiles_bonus: 50,
    };
    Arc::new(rules::Ruleset::new(spec).expect("the test ruleset is valid"))
}
