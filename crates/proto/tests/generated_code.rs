mod support;

use std::collections::{BTreeMap, BTreeSet};
use std::fs;

use support::{
    BUF_SETTINGS, GENERATED_FILE, PROTO_ROOT, SERVICES_FEATURE, committed_file, generate_into,
    outside, proto_files, without_comments, work_folder,
};

/// Set to `1`, this makes the test below write the committed file afresh.
const UPDATE: &str = "VYRDS_UPDATE_GENERATED";

/// The names after `keyword` in proto statements, up to the first of `ends`.
fn declared(statements: &str, keyword: &str, ends: &[char]) -> BTreeSet<String> {
    statements
        .lines()
        .filter_map(|line| line.strip_prefix(keyword))
        .filter_map(|rest| rest.split(ends).next())
        .map(|name| name.trim().to_owned())
        .collect()
}

fn names(list: &[&str]) -> BTreeSet<String> {
    list.iter().map(|name| (*name).to_owned()).collect()
}

// spec: wire-contract/the-generated-code-is-committed-and-current
#[test]
fn the_committed_code_matches_the_proto_files() {
    let work = work_folder();
    let fresh = fs::read(generate_into(work.path())).unwrap();
    let committed = committed_file();

    if std::env::var_os(UPDATE).is_some_and(|value| value == "1") {
        fs::write(&committed, &fresh).unwrap();
        return;
    }

    let on_disk = fs::read(&committed).unwrap();
    assert!(
        on_disk == fresh,
        "{} is not what the proto files generate; run \
         `{UPDATE}=1 cargo test -p vyrds-proto --test generated_code` and commit the file",
        committed.display()
    );
}

// spec: wire-contract/the-message-types-build-without-grpc
#[test]
fn every_generated_client_and_server_is_behind_the_feature() {
    let generated = fs::read_to_string(committed_file()).unwrap();
    let lines: Vec<&str> = generated.lines().collect();
    let mut behind_the_feature = BTreeSet::new();

    for (at, line) in lines.iter().enumerate() {
        let Some(module) = line
            .strip_prefix("pub mod ")
            .and_then(|rest| rest.strip_suffix(" {"))
        else {
            continue;
        };
        if module.ends_with("_client") || module.ends_with("_server") {
            assert_eq!(
                lines[at - 1],
                SERVICES_FEATURE,
                "{module} is not behind the feature"
            );
            behind_the_feature.insert(module.to_owned());
        }
    }

    assert_eq!(
        behind_the_feature,
        names(&[
            "game_service_client",
            "game_service_server",
            "knock_service_client",
            "knock_service_server",
        ])
    );
    assert_eq!(
        generated.matches(SERVICES_FEATURE).count(),
        4,
        "only the clients and the servers are behind the feature"
    );
    for line in lines.iter().filter(|line| line.contains("tonic")) {
        assert!(line.starts_with("    "), "outside a service module: {line}");
    }
}

// spec: wire-contract/the-message-types-build-without-grpc
#[test]
fn the_feature_is_off_by_default_and_brings_the_grpc_libraries() {
    let manifest_folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let manifest = fs::read_to_string(manifest_folder.join("Cargo.toml")).unwrap();
    let (_, features) = manifest.split_once("[features]\n").unwrap();
    let (features, rest) = features.split_once("\n[dependencies]\n").unwrap();
    let (dependencies, _) = rest.split_once("\n[").unwrap();

    assert_eq!(
        features.trim(),
        "default = []\ngrpc = [\"dep:tonic\", \"dep:tonic-prost\"]"
    );
    for line in dependencies
        .lines()
        .filter(|line| line.starts_with("tonic"))
    {
        assert!(line.contains("optional = true"), "{line}");
    }
    assert_eq!(dependencies.matches("optional = true").count(), 2);
}

// spec: wire-contract/the-generated-code-is-committed-and-current
#[test]
fn the_generator_writes_one_file_named_after_the_package() {
    let work = work_folder();

    generate_into(work.path());

    let written: Vec<String> = fs::read_dir(work.path())
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_str().unwrap().to_owned())
        .collect();
    assert_eq!(written, [GENERATED_FILE]);
}

// spec: wire-contract/the-generated-code-is-committed-and-current
#[test]
fn the_crate_has_no_build_script() {
    let manifest_folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let manifest = fs::read_to_string(manifest_folder.join("Cargo.toml")).unwrap();
    let (before_dev, dev) = manifest.split_once("[dev-dependencies]").unwrap();

    assert!(!manifest_folder.join("build.rs").exists());
    assert!(!manifest.contains("[build-dependencies]"));
    assert!(
        !manifest
            .lines()
            .any(|line| line.trim_start().starts_with("build"))
    );
    for generator in ["tonic-prost-build", "protoc-bin-vendored"] {
        assert!(!before_dev.contains(generator), "{generator}");
        assert!(dev.contains(generator), "{generator}");
    }
}

// spec: wire-contract/the-wire-contract-is-the-package-vyrds-v1
#[test]
fn the_contract_stands_alone() {
    let mut imports = 0;

    for file in proto_files() {
        let text = without_comments(&file.text);
        let statements: Vec<&str> = text.lines().collect();
        assert!(
            statements.contains(&"syntax = \"proto3\";"),
            "{} is not proto3",
            file.name
        );
        let packages: Vec<&&str> = statements
            .iter()
            .filter(|line| line.starts_with("package"))
            .collect();
        assert_eq!(packages, [&"package vyrds.v1;"], "{}", file.name);
        for import in statements.iter().filter(|line| line.starts_with("import")) {
            let (_, quoted) = import.split_once('"').unwrap();
            let (path, rest) = quoted.split_once('"').unwrap();
            assert_eq!(rest, ";", "{}: {import}", file.name);
            let name = path.strip_prefix("vyrds/v1/");
            assert!(
                name.is_some_and(|name| !name.contains('/') && name.ends_with(".proto")),
                "{} imports {path}",
                file.name
            );
            assert!(
                outside(PROTO_ROOT).join(path).is_file(),
                "{} imports {path}, which is not a file of the contract",
                file.name
            );
            imports += 1;
        }
    }

    assert!(imports > 0, "no import was scanned");
}

// spec: wire-contract/the-wire-contract-is-the-package-vyrds-v1
#[test]
fn the_contract_defines_the_two_services_and_their_calls() {
    let mut calls_of = BTreeMap::new();

    for file in proto_files() {
        let statements = without_comments(&file.text);
        for service in declared(&statements, "service ", &[' ', '{']) {
            calls_of.insert(service, declared(&statements, "rpc ", &['(']));
        }
    }

    assert_eq!(
        calls_of,
        BTreeMap::from([
            (
                "GameService".to_owned(),
                names(&[
                    "CreateGame",
                    "JoinGame",
                    "MakeMove",
                    "SyncGame",
                    "WatchGame",
                    "SetKnockHandle",
                    "GetWordList",
                ])
            ),
            ("KnockService".to_owned(), names(&["Knock"])),
        ])
    );
}

// spec: wire-contract/the-wire-contract-is-the-package-vyrds-v1
#[test]
fn the_lint_uses_the_standard_rules_on_the_proto_folder() {
    let settings = fs::read_to_string(outside(BUF_SETTINGS)).unwrap();
    let (_, lint) = settings.split_once("\nlint:\n").unwrap();
    let lint_rules = lint
        .split_once("\nbreaking:")
        .map_or(lint, |(rules, _)| rules);

    assert!(settings.contains("  - path: proto\n"), "{settings}");
    assert_eq!(lint_rules.trim(), "use:\n    - STANDARD", "{settings}");
    assert!(!settings.contains("except"), "{settings}");
    assert!(!settings.contains("ignore"), "{settings}");
}
