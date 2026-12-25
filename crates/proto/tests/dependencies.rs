mod support;

use support::{dependency_tree, is_banned};

// spec: wire-contract/the-message-types-build-without-grpc
#[test]
fn the_default_tree_has_no_grpc_no_tls_and_no_runtime() {
    let names = dependency_tree("vyrds-proto", "normal,build");

    assert!(!names.is_empty(), "cargo tree listed nothing");
    for expected in ["vyrds-proto", "prost", "vyrds-rules"] {
        assert!(
            names.iter().any(|name| name == expected),
            "the tree does not name {expected}: {names:?}"
        );
    }
    for name in &names {
        assert!(!is_banned(name), "the tree of vyrds-proto names {name}");
    }
}

// spec: wire-contract/the-message-types-build-without-grpc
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
        "hyper-util",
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
    for name in ["prost", "thiserror", "vyrds-rules", "sha2", "bytes", "h2o"] {
        assert!(!is_banned(name), "{name}");
    }
}
