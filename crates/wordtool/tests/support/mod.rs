#![allow(
    dead_code,
    clippy::unwrap_used,
    clippy::expect_used,
    reason = "shared test helpers"
)]

pub mod classic;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use sha2::{Digest, Sha256};
use vyrds_wordtool::build::{self, Built};
use vyrds_wordtool::sources::{self, Source, SourceError, Words};

pub const WORDS_FOLDER: &str = "data/words";
pub const BASE: &str = "data/words/wordnik-wordlist-20210729.txt";
pub const ADDITIONS: &str = "data/words/additions.txt";
pub const REMOVALS: &str = "data/words/removals.txt";

/// The files and the one folder outside this crate that its tests read. A
/// test reaches them only through [`outside`], so this list cannot drift
/// from what is read. Of the folder, only the compiled lists and their hash
/// files are read, through [`shipped_lists`].
const OUTSIDE_PATHS: [&str; 4] = [WORDS_FOLDER, BASE, ADDITIONS, REMOVALS];

const LIST_PREFIX: &str = "vyrds-words-";
const LIST_SUFFIX: &str = ".vwl";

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
        "{path} is not a declared outside path of the vyrds-wordtool tests"
    );
    repo_root().join(path)
}

pub fn outside_text(path: &str) -> String {
    fs::read_to_string(outside(path)).unwrap_or_else(|error| panic!("{path}: {error}"))
}

/// A compiled list in the shipped words folder, with its hash file.
pub struct Shipped {
    pub version: u32,
    pub file_name: String,
    pub bytes: Vec<u8>,
    /// The text of the hash file beside the list.
    pub hash_file: String,
}

/// Every `vyrds-words-<version>.vwl` in the shipped words folder, the
/// newest last.
pub fn shipped_lists() -> Vec<Shipped> {
    let folder = outside(WORDS_FOLDER);
    let mut lists: Vec<Shipped> = fs::read_dir(&folder)
        .expect("the words folder is read")
        .filter_map(|entry| {
            let file_name = entry.expect("a folder entry").file_name();
            let file_name = file_name.to_str()?.to_owned();
            let version = file_name
                .strip_prefix(LIST_PREFIX)?
                .strip_suffix(LIST_SUFFIX)?
                .parse()
                .ok()?;
            let path = folder.join(&file_name);
            let hash_path = build::hash_file_path(&path);
            Some(Shipped {
                version,
                bytes: fs::read(&path).expect("the shipped list is read"),
                hash_file: fs::read_to_string(&hash_path)
                    .unwrap_or_else(|error| panic!("{}: {error}", hash_path.display())),
                file_name,
            })
        })
        .collect();
    lists.sort_by_key(|list| list.version);
    assert!(!lists.is_empty(), "no compiled list is shipped");
    lists
}

pub fn newest_shipped() -> Shipped {
    shipped_lists().pop().expect("a shipped list")
}

/// The shipped sources, built as the given version.
pub fn build_shipped(version: u32) -> Built {
    let (base, additions, removals) = (
        outside_text(BASE),
        outside_text(ADDITIONS),
        outside_text(REMOVALS),
    );
    build::compile(
        version,
        source(BASE, &base),
        source(ADDITIONS, &additions),
        source(REMOVALS, &removals),
    )
    .expect("the shipped sources build")
}

pub fn source<'a>(label: &'a str, text: &'a str) -> Source<'a> {
    Source { label, text }
}

/// Reads three small source texts under the labels `base.txt`,
/// `additions.txt` and `removals.txt`.
pub fn read(base: &str, additions: &str, removals: &str) -> Result<Words, SourceError> {
    sources::read(
        source("base.txt", base),
        source("additions.txt", additions),
        source("removals.txt", removals),
    )
}

/// Why three small source texts are refused.
pub fn refusal(base: &str, additions: &str, removals: &str) -> SourceError {
    read(base, additions, removals).expect_err("the sources are refused")
}

pub fn words(base: &str, additions: &str, removals: &str) -> Vec<String> {
    read(base, additions, removals)
        .expect("the sources make a list")
        .words
}

pub fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

/// A fresh, empty folder for one test, under Cargo's folder for test files.
pub fn work_folder(test: &str) -> PathBuf {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("vyrds-wordtool")
        .join(test);
    if folder.exists() {
        fs::remove_dir_all(&folder).expect("the old work folder is removed");
    }
    fs::create_dir_all(&folder).expect("the work folder is made");
    folder
}

pub fn text(path: &Path) -> String {
    path.to_str().expect("the path is text").to_owned()
}

/// The arguments of a build that reads `base.txt`, `additions.txt` and
/// `removals.txt` in a folder and writes `out.vwl` there.
pub fn build_args(folder: &Path, version: &str) -> Vec<String> {
    vec![
        "build".to_owned(),
        "--base".to_owned(),
        text(&folder.join("base.txt")),
        "--additions".to_owned(),
        text(&folder.join("additions.txt")),
        "--removals".to_owned(),
        text(&folder.join("removals.txt")),
        "--version".to_owned(),
        version.to_owned(),
        "--out".to_owned(),
        text(&folder.join("out.vwl")),
    ]
}

pub fn write_sources(folder: &Path, base: &str, additions: &str, removals: &str) {
    for (name, content) in [
        ("base.txt", base),
        ("additions.txt", additions),
        ("removals.txt", removals),
    ] {
        fs::write(folder.join(name), content).expect("a source file is written");
    }
}

/// Runs the tool inside the test and gives its outcome and what it printed.
pub fn run(args: &[String]) -> (Result<(), vyrds_wordtool::BuildError>, String) {
    let mut output = Vec::new();
    let outcome = vyrds_wordtool::run(args, &mut output);
    (
        outcome,
        String::from_utf8(output).expect("the output is text"),
    )
}

/// Runs the built `vyrds-wordtool` program.
pub fn program(args: &[String]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_vyrds-wordtool"))
        .args(args)
        .output()
        .expect("the program runs")
}
