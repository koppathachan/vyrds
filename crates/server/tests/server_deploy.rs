#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    reason = "a test stops at its first surprise"
)]

use std::fs;
use std::net::{IpAddr, SocketAddr};
use std::path::{Path, PathBuf};

use vyrds_server::{ConfigError, Settings};

const UNIT: &str = "vyrds-server.service";
const USER: &str = "vyrds.sysusers.conf";
const TEMPLATE: &str = "vyrds-server.toml.template";
const NOTE: &str = "README.md";

/// The one link the deploy files may hold: the project's own repository.
const REPOSITORY: &str = "https://github.com/koppathachan/vyrds";

/// The endings of the file names the deploy files mention.
const FILE_KINDS: [&str; 10] = [
    "service", "conf", "template", "toml", "sqlite3", "target", "pem", "json", "vwl", "md",
];

fn deploy_folder() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .expect("the crate sits two folders below the repository root")
        .join("deploy")
}

fn deploy_file(name: &str) -> String {
    fs::read_to_string(deploy_folder().join(name)).unwrap()
}

fn deploy_files() -> Vec<(String, String)> {
    let mut files: Vec<(String, String)> = fs::read_dir(deploy_folder())
        .unwrap()
        .map(|entry| entry.unwrap())
        .map(|entry| {
            assert!(
                entry.file_type().unwrap().is_file(),
                "the deploy folder holds files only"
            );
            let name = entry.file_name().into_string().unwrap();
            let text = fs::read_to_string(entry.path()).unwrap();
            (name, text)
        })
        .collect();
    files.sort();
    files
}

/// The values of one key in a unit file, in order.
fn unit_values<'a>(unit: &'a str, key: &str) -> Vec<&'a str> {
    unit.lines()
        .filter_map(|line| line.split_once('='))
        .filter(|(name, _)| *name == key)
        .map(|(_, value)| value)
        .collect()
}

/// The placeholders of a text, each once, in the order they appear.
fn placeholders(text: &str) -> Vec<String> {
    let mut found = Vec::new();
    let mut rest = text;
    while let Some(start) = rest.find('@') {
        let after = &rest[start + 1..];
        let length = after
            .find(|letter: char| !(letter.is_ascii_uppercase() || letter == '_'))
            .unwrap_or(after.len());
        if length > 0 && after[length..].starts_with('@') {
            let placeholder = format!("@{}@", &after[..length]);
            if !found.contains(&placeholder) {
                found.push(placeholder);
            }
            rest = &after[length + 1..];
        } else {
            rest = after;
        }
    }
    found
}

fn filled(template: &str) -> String {
    template
        .replace("@LISTEN_ADDRESS@", "127.0.0.1")
        .replace("@LISTEN_PORT@", "0")
        .replace("@KNOCK_ADDRESS@", "https://knock.example.invalid")
}

/// The words of a text, apart from the marks around them.
fn words(text: &str) -> impl Iterator<Item = &str> {
    text.split(|letter: char| letter.is_whitespace() || "\"'`=,;()[]<>|*".contains(letter))
        .map(|word| word.trim_end_matches(['.', ':', '!', '?']))
        .filter(|word| !word.is_empty())
}

/// Why a word of a deploy file names a place on a network, if it does.
fn names_a_place(word: &str) -> Option<&'static str> {
    if word.starts_with(REPOSITORY) {
        return None;
    }
    if word.contains("://") {
        return Some("a link");
    }
    if word.parse::<IpAddr>().is_ok() || word.parse::<SocketAddr>().is_ok() {
        return Some("an address");
    }
    if let Some((_, port)) = word.rsplit_once(':')
        && !port.is_empty()
        && port.bytes().all(|digit| digit.is_ascii_digit())
    {
        return Some("a port");
    }
    if word.eq_ignore_ascii_case("localhost") {
        return Some("a host name");
    }
    let name = word.rsplit('/').next().unwrap_or(word);
    if let Some((before, ending)) = name.rsplit_once('.')
        && !before.is_empty()
        && !ending.is_empty()
        && ending.bytes().all(|letter| letter.is_ascii_alphabetic())
        && !FILE_KINDS.contains(&ending)
    {
        return Some("a host name");
    }
    None
}

// spec: server-deploy/the-server-runs-as-its-own-service
#[test]
fn the_unit_names_its_own_user_and_folder() {
    let unit = deploy_file(UNIT);

    assert_eq!(unit_values(&unit, "User"), ["vyrds"]);
    assert_eq!(unit_values(&unit, "Group"), ["vyrds"]);
    assert_eq!(unit_values(&unit, "StateDirectory"), ["vyrds"]);
    assert_eq!(unit_values(&unit, "StateDirectoryMode"), ["0700"]);
    assert_eq!(
        unit_values(&unit, "ExecStart"),
        ["/usr/local/bin/vyrds-server serve --config /etc/vyrds/vyrds-server.toml"]
    );
}

// spec: server-deploy/the-server-runs-as-its-own-service
#[test]
fn the_unit_is_locked_down() {
    let unit = deploy_file(UNIT);

    for (key, value) in [
        ("NoNewPrivileges", "true"),
        ("ProtectSystem", "strict"),
        ("ProtectHome", "true"),
        ("PrivateTmp", "true"),
        ("CapabilityBoundingSet", ""),
        ("AmbientCapabilities", ""),
        ("Restart", "on-failure"),
    ] {
        assert_eq!(unit_values(&unit, key), [value], "{key}");
    }
    assert!(
        !unit_values(&unit, "User").contains(&"root"),
        "the server does not run as root"
    );
}

// spec: server-deploy/the-server-runs-as-its-own-service
#[test]
fn the_user_is_declared_with_no_login_shell() {
    let declared: Vec<Vec<String>> = deploy_file(USER)
        .lines()
        .filter(|line| !line.starts_with('#') && !line.trim().is_empty())
        .map(|line| line.split_whitespace().map(str::to_owned).collect())
        .collect();

    assert_eq!(declared.len(), 1, "one user is declared");
    let line = &declared[0];
    assert_eq!(line[0], "u");
    assert_eq!(line[1], "vyrds");
    assert_eq!(line.last().unwrap(), "/usr/sbin/nologin");
    assert!(line.contains(&"/var/lib/vyrds".to_owned()));
}

// spec: server-deploy/the-settings-template-becomes-a-valid-settings-file
#[test]
fn a_filled_template_is_read() {
    let path = Path::new("/etc/vyrds/vyrds-server.toml");
    let text = filled(&deploy_file(TEMPLATE));
    assert_eq!(placeholders(&text), Vec::<String>::new());

    let settings = Settings::parse(&text, path).unwrap();

    assert!(settings.listen.ip().is_loopback());
    assert_eq!(settings.data_dir, Path::new("/var/lib/vyrds"));
    assert!(settings.tls.certificate.starts_with("/etc/vyrds/tls"));
    assert!(settings.tls.private_key.starts_with("/etc/vyrds/tls"));
    assert_eq!(
        settings.knock.unwrap().address,
        "https://knock.example.invalid"
    );
    assert!(settings.ruleset.is_absolute());
    assert_eq!(settings.word_lists.len(), 1);
    assert!(settings.word_lists[0].is_absolute());
}

// spec: server-deploy/the-settings-template-becomes-a-valid-settings-file
#[test]
fn the_template_sets_every_key_the_server_reads() {
    let table: toml::Table = toml::from_str(&filled(&deploy_file(TEMPLATE))).unwrap();

    for key in ["listen", "data_dir", "ruleset", "word_lists", "max_games"] {
        assert!(table.contains_key(key), "{key}");
    }
    let tls = table["tls"].as_table().unwrap();
    assert!(tls.contains_key("certificate"));
    assert!(tls.contains_key("private_key"));
    assert!(table["knock"].as_table().unwrap().contains_key("address"));
}

// spec: server-deploy/the-settings-template-becomes-a-valid-settings-file
#[test]
fn an_unfilled_template_is_refused() {
    let path = Path::new("/etc/vyrds/vyrds-server.toml");

    let refusal = Settings::parse(&deploy_file(TEMPLATE), path).unwrap_err();

    assert!(
        matches!(refusal, ConfigError::BadListen { .. }),
        "{refusal}"
    );
    assert!(refusal.to_string().contains("the key listen"), "{refusal}");
}

// spec: server-deploy/the-deploy-files-hold-placeholders-only
#[test]
fn no_deploy_file_names_a_place_on_a_network() {
    let files = deploy_files();
    assert_eq!(
        files
            .iter()
            .map(|(name, _)| name.as_str())
            .collect::<Vec<_>>(),
        [NOTE, UNIT, TEMPLATE, USER]
    );

    for (name, text) in &files {
        for word in words(text) {
            assert_eq!(names_a_place(word), None, "{word:?} in deploy/{name}");
        }
    }
}

// spec: server-deploy/the-deploy-files-hold-placeholders-only
#[test]
fn the_scan_knows_an_address_a_port_and_a_host_name() {
    for (word, what) in [
        ("192.0.2.7", "an address"),
        ("2001:db8::7", "an address"),
        ("[2001:db8::7]:443", "an address"),
        ("192.0.2.7:8443", "an address"),
        ("@LISTEN_ADDRESS@:8443", "a port"),
        ("games.example.invalid", "a host name"),
        ("localhost", "a host name"),
        ("https://games.example.invalid/knock", "a link"),
    ] {
        assert_eq!(names_a_place(word), Some(what), "{word}");
    }
    for word in [
        REPOSITORY,
        "/etc/vyrds/vyrds-server.toml",
        "multi-user.target",
        "@LISTEN_ADDRESS@:@LISTEN_PORT@",
        "root:vyrds",
        "0640",
    ] {
        assert_eq!(names_a_place(word), None, "{word}");
    }
}

// spec: server-deploy/the-deploy-files-hold-placeholders-only
#[test]
fn the_note_explains_every_placeholder_and_deploys_nothing() {
    let note = deploy_file(NOTE);
    let wanted = placeholders(&deploy_file(TEMPLATE));
    assert_eq!(
        wanted,
        ["@LISTEN_ADDRESS@", "@LISTEN_PORT@", "@KNOCK_ADDRESS@"]
    );

    for placeholder in &wanted {
        let row = note
            .lines()
            .find(|line| line.starts_with(&format!("| `{placeholder}` |")))
            .unwrap_or_else(|| panic!("the note has a row for {placeholder}"));
        let meaning = row.rsplit('|').nth(1).unwrap().trim();
        assert!(
            meaning.len() > 10,
            "{placeholder} has a meaning: {meaning:?}"
        );
    }
    assert!(note.contains("Nothing in this repository deploys the server"));
}
