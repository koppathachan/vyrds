mod support;

use std::fs;
use std::path::Path;

use support::{dependency_tree, is_banned};

const ALLOWED: [&str; 7] = [
    "ed25519-dalek",
    "prost",
    "sha2",
    "thiserror",
    "vyrds-lexicon",
    "vyrds-proto",
    "vyrds-rules",
];

// spec: game-referee/the-referee-is-a-library-with-no-transport-no-store-and-no-runtime
#[test]
fn the_tree_has_no_transport_no_store_and_no_runtime() {
    let names = dependency_tree("vyrds-referee");

    assert!(!names.is_empty(), "cargo tree listed nothing");
    for expected in ["vyrds-referee", "vyrds-rules", "vyrds-proto", "prost"] {
        assert!(
            names.iter().any(|name| name == expected),
            "the tree does not name {expected}: {names:?}"
        );
    }
    assert!(
        names.iter().any(|name| name == "vyrds-ruleset-file"),
        "the tree leaves the dev-dependencies out: {names:?}"
    );
    for name in &names {
        assert!(!is_banned(name), "the tree of vyrds-referee names {name}");
    }
}

// spec: game-referee/the-referee-is-a-library-with-no-transport-no-store-and-no-runtime
#[test]
fn the_ban_knows_the_libraries_it_is_for() {
    for name in [
        "tonic",
        "tonic-prost",
        "tokio",
        "tokio-stream",
        "rustls",
        "rustls-webpki",
        "webpki-roots",
        "hyper",
        "openssl-sys",
        "rusqlite",
        "libsqlite3-sys",
        "rcgen",
        "ring",
        "aws-lc-rs",
        "aws-lc-sys",
        "native-tls",
        "h2",
    ] {
        assert!(is_banned(name), "{name}");
    }
    for name in ALLOWED {
        assert!(!is_banned(name), "{name}");
    }
}

// spec: game-referee/the-referee-is-a-library-with-no-transport-no-store-and-no-runtime
#[test]
fn the_manifest_lists_the_allowed_crates_only() {
    let manifest =
        fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml")).unwrap();
    let (_, after) = manifest.split_once("\n[dependencies]\n").unwrap();
    let (table, _) = after.split_once("\n[").unwrap();

    let mut listed: Vec<&str> = Vec::new();
    for line in table.lines().filter(|line| !line.trim().is_empty()) {
        let (name, source) = line.split_once(" = ").unwrap();
        assert_eq!(source, "{ workspace = true }", "{name} turns something on");
        listed.push(name);
    }

    assert_eq!(listed, ALLOWED);
    assert!(!manifest.contains("[build-dependencies]"));
    assert!(!manifest.contains("[features]"));
    assert!(!manifest.contains("[target."));
}
