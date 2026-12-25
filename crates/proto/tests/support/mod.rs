#![allow(
    dead_code,
    clippy::unwrap_used,
    clippy::expect_used,
    reason = "shared test helpers"
)]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use prost::Message;
use tempfile::TempDir;
use vyrds_rules::{Ruleset, RulesetSpec};

/// The folder of the wire contract, from the repository root.
pub const PROTO_ROOT: &str = "proto";

/// The folder of the package `vyrds.v1` inside it.
pub const PACKAGE_FOLDER: &str = "proto/vyrds/v1";

pub const BUF_SETTINGS: &str = "buf.yaml";

pub const CLASSIC: &str = "data/classic.json";

/// The manifest of the workspace, which names every member and version.
pub const WORKSPACE_MANIFEST: &str = "Cargo.toml";

/// The lock file Cargo reads beside the workspace manifest.
pub const WORKSPACE_LOCK: &str = "Cargo.lock";

/// The files and folders outside this crate that its tests read. A test
/// reaches them only through [`outside`], so this list cannot drift from
/// what is read. Of the package folder, only the `.proto` files are read,
/// through [`proto_files`]. The manifest and the lock file are read by
/// Cargo, through [`dependency_tree`], with the manifests they lead to.
const OUTSIDE_PATHS: [&str; 6] = [
    PROTO_ROOT,
    PACKAGE_FOLDER,
    BUF_SETTINGS,
    CLASSIC,
    WORKSPACE_MANIFEST,
    WORKSPACE_LOCK,
];

/// The name the generator gives the code of the package `vyrds.v1`.
pub const GENERATED_FILE: &str = "vyrds.v1.rs";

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
        "{path} is not a declared outside path of the vyrds-proto tests"
    );
    repo_root().join(path)
}

/// One file of the wire contract.
pub struct ProtoFile {
    pub path: PathBuf,
    pub name: String,
    pub text: String,
}

/// Every `.proto` file of the package folder, in name order.
pub fn proto_files() -> Vec<ProtoFile> {
    let folder = outside(PACKAGE_FOLDER);
    let mut files: Vec<ProtoFile> = fs::read_dir(&folder)
        .expect("the package folder is read")
        .map(|entry| entry.expect("a folder entry").path())
        .filter(|path| {
            path.extension()
                .is_some_and(|extension| extension == "proto")
        })
        .map(|path| ProtoFile {
            name: path
                .file_name()
                .and_then(|name| name.to_str())
                .expect("a proto file has a name in text")
                .to_owned(),
            text: fs::read_to_string(&path).expect("a proto file is read"),
            path,
        })
        .collect();
    files.sort_by(|a, b| a.name.cmp(&b.name));
    assert!(!files.is_empty(), "the package folder holds no proto file");
    files
}

/// The statements of a proto text: its lines, trimmed, without comments
/// and without empty lines.
pub fn without_comments(text: &str) -> String {
    text.lines()
        .map(|line| line.split("//").next().unwrap_or_default().trim())
        .filter(|line| !line.is_empty())
        .collect::<Vec<&str>>()
        .join("\n")
}

/// The committed generated code.
pub fn committed_file() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("src/generated")
        .join(GENERATED_FILE)
}

/// A fresh, empty folder for one test, under Cargo's folder for test files.
/// It is removed when the value is dropped.
pub fn work_folder() -> TempDir {
    tempfile::Builder::new()
        .prefix("vyrds-proto-")
        .tempdir_in(env!("CARGO_TARGET_TMPDIR"))
        .expect("the work folder is made")
}

/// The feature of this crate the generated client and server are behind.
pub const SERVICES_FEATURE: &str = "#[cfg(feature = \"grpc\")]";

/// The package whose generated client and server modules get the feature.
pub const PACKAGE: &str = "vyrds.v1";

/// Generates the Rust code of the wire contract into `folder`, client and
/// server, each behind the feature `grpc`, with the vendored `protoc`, and
/// returns the generated file.
pub fn generate_into(folder: &Path) -> PathBuf {
    let mut config = tonic_prost_build::Config::new();
    config.protoc_executable(protoc_bin_vendored::protoc_bin_path().expect("a vendored protoc"));
    let protos: Vec<PathBuf> = proto_files().into_iter().map(|file| file.path).collect();
    tonic_prost_build::configure()
        .build_client(true)
        .build_server(true)
        .build_transport(false)
        .client_mod_attribute(PACKAGE, SERVICES_FEATURE)
        .server_mod_attribute(PACKAGE, SERVICES_FEATURE)
        .emit_rerun_if_changed(false)
        .out_dir(folder)
        .compile_with_config(config, &protos, &[outside(PROTO_ROOT)])
        .expect("the wire contract compiles");
    folder.join(GENERATED_FILE)
}

/// The names of the crates in the dependency tree of a package of this
/// workspace, as `cargo tree` lists them for the given kinds of edges, from
/// the lock file and with nothing fetched.
pub fn dependency_tree(package: &str, edges: &str) -> Vec<String> {
    assert!(
        outside(WORKSPACE_LOCK).is_file(),
        "the workspace has no lock file"
    );
    let output = Command::new(env!("CARGO"))
        .args(["tree", "--locked", "--offline", "--prefix", "none"])
        .args(["-e", edges, "-p", package, "--manifest-path"])
        .arg(outside(WORKSPACE_MANIFEST))
        .output()
        .expect("cargo runs");
    assert!(
        output.status.success(),
        "cargo tree failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout)
        .expect("cargo tree prints text")
        .lines()
        .filter_map(|line| line.split_whitespace().next())
        .filter(|name| !name.starts_with('['))
        .map(str::to_owned)
        .collect()
}

/// True for a crate a program without gRPC, TLS, SQLite and an async
/// runtime must not build.
pub fn is_banned(name: &str) -> bool {
    const FAMILIES: [&str; 6] = ["tonic", "tokio", "rustls", "hyper", "openssl", "webpki"];
    const CRATES: [&str; 8] = [
        "rusqlite",
        "libsqlite3-sys",
        "rcgen",
        "ring",
        "aws-lc-rs",
        "aws-lc-sys",
        "native-tls",
        "h2",
    ];
    FAMILIES.iter().any(|family| name.starts_with(family)) || CRATES.contains(&name)
}

/// The classic ruleset as the plain values of its file.
pub fn classic_spec() -> RulesetSpec {
    let text = fs::read_to_string(outside(CLASSIC)).expect("the classic file is read");
    vyrds_ruleset_file::parse(&text).expect("the classic file parses")
}

/// The classic ruleset, validated.
pub fn classic() -> Ruleset {
    vyrds_ruleset_file::load(&outside(CLASSIC)).expect("the classic file loads")
}

/// A message as it arrives: encoded to bytes and read back.
pub fn over_the_wire<M: Message + Default>(message: &M) -> M {
    M::decode(message.encode_to_vec().as_slice()).expect("the message decodes")
}

/// A small generator of test bytes (splitmix64): the same number gives the
/// same bytes.
pub struct Dice(u64);

impl Dice {
    pub fn new(number: u64) -> Dice {
        Dice(number)
    }

    pub fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut mixed = self.0;
        mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        mixed ^ (mixed >> 31)
    }

    pub fn below(&mut self, bound: usize) -> usize {
        usize::try_from(self.next() % u64::try_from(bound).expect("a small bound"))
            .expect("a small number")
    }

    pub fn byte(&mut self) -> u8 {
        self.next().to_le_bytes()[0]
    }

    /// The bytes with one to three of these changes: a byte replaced, a
    /// byte inserted, or the end cut off.
    pub fn damaged(&mut self, whole: &[u8]) -> Vec<u8> {
        let mut bytes = whole.to_vec();
        for _ in 0..1 + self.below(3) {
            let at = self.below(bytes.len() + 1);
            match self.below(3) {
                0 if at < bytes.len() => bytes[at] = self.byte(),
                1 => bytes.truncate(at),
                _ => bytes.insert(at, self.byte()),
            }
        }
        bytes
    }
}
