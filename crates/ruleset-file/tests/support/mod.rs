#![allow(
    dead_code,
    clippy::unwrap_used,
    clippy::expect_used,
    reason = "shared test helpers"
)]

use std::path::{Path, PathBuf};

/// The files outside this crate that its tests read. A test reaches them
/// only through [`outside`], so this list cannot drift from what is read.
const OUTSIDE_PATHS: [&str; 1] = ["data/classic.json"];

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .expect("the crate sits two folders below the repository root")
        .to_owned()
}

/// The full path of a declared file outside this crate.
pub fn outside(path: &str) -> PathBuf {
    assert!(
        OUTSIDE_PATHS.contains(&path),
        "{path} is not a declared outside path of the vyrds-ruleset-file tests"
    );
    repo_root().join(path)
}

pub fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(name)
}

pub fn text(path: &Path) -> String {
    path.to_str().expect("the path is text").to_owned()
}
