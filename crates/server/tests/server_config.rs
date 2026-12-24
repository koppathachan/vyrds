mod support;

use std::fs;
use std::net::{IpAddr, SocketAddr};
use std::path::Path;
use std::process::Command;

use rusqlite::Connection;
use support::{
    CLASSIC, SHIPPED_WORDS, all_a_words, classic, example_settings, holds, outside, pem_bytes,
    shipped_words, straightened, work_folder,
};
use vyrds_server::config::DEFAULT_MAX_GAMES;
use vyrds_server::dev_cert::{self, CERTIFICATE_FILE, LOCAL_NAMES, PRIVATE_KEY_FILE};
use vyrds_server::store::{FILE_NAME, SCHEMA_VERSION, Store, StoreError};
use vyrds_server::{
    ConfigError, KnockSettings, Service, ServiceError, Settings, StartError, TlsSettings,
};

/// A whole settings file with nothing wrong in it.
const WHOLE: &str = "\
listen = \"127.0.0.1:0\"
data_dir = \"data\"
ruleset = \"rules/ruleset.json\"
word_lists = [\"words/list.vwl\", \"words/older.vwl\"]
max_games = 12

[tls]
certificate = \"tls/cert.pem\"
private_key = \"tls/key.pem\"

[knock]
address = \"https://knock.example.invalid\"
ca_certificate = \"tls/knock-ca.pem\"
";

fn without_line(text: &str, start: &str) -> String {
    let kept: Vec<&str> = text
        .lines()
        .filter(|line| !line.starts_with(start))
        .collect();
    assert_eq!(kept.len() + 1, text.lines().count(), "{start} is one line");
    kept.join("\n")
}

// spec: server-config/the-server-reads-its-settings-from-a-file
#[test]
fn the_example_file_is_read() {
    let settings = Settings::load(&example_settings()).unwrap();

    assert!(settings.listen.ip().is_loopback());
    assert_eq!(settings.listen.port(), 0);
    assert_eq!(
        straightened(&settings.ruleset),
        straightened(&outside(CLASSIC))
    );
    assert_eq!(
        vyrds_ruleset_file::load(&settings.ruleset).unwrap(),
        classic()
    );
    assert_eq!(settings.word_lists.len(), 1);
    assert_eq!(
        straightened(&settings.word_lists[0]),
        straightened(&outside(SHIPPED_WORDS))
    );
    assert_eq!(settings.knock, None);
    assert_eq!(settings.max_games, 100_000);
    assert_eq!(settings.max_games, DEFAULT_MAX_GAMES);
    let folder = example_settings().parent().unwrap().to_owned();
    assert!(settings.data_dir.starts_with(&folder));
    assert!(settings.tls.certificate.starts_with(&folder));
    assert!(settings.tls.private_key.starts_with(&folder));

    let data = work_folder();
    let service = Service::from_settings(
        &Settings {
            data_dir: data.path().to_owned(),
            ..settings
        },
        None,
    )
    .unwrap();
    assert_eq!(service.newest_list(), shipped_words().id());
}

// spec: server-config/the-server-reads-its-settings-from-a-file
#[test]
fn the_example_names_no_real_place() {
    let text = fs::read_to_string(example_settings()).unwrap();
    let is_part_of_a_name =
        |symbol: char| symbol.is_ascii_alphanumeric() || ".-:[]".contains(symbol);
    let file_endings = ["json", "vwl", "pem", "toml", "sqlite3"];
    let mut addresses = Vec::new();
    let mut hosts = Vec::new();

    for word in text
        .split(|symbol: char| !is_part_of_a_name(symbol))
        .map(|word| word.trim_matches(|symbol| ".:".contains(symbol)))
        .filter(|word| !word.is_empty())
    {
        let bare = word.trim_matches(|symbol| "[]".contains(symbol));
        if let Ok(address) = word.parse::<SocketAddr>() {
            assert!(address.ip().is_loopback(), "{word} is not loopback");
            assert_eq!(address.port(), 0, "{word} names a port");
            addresses.push(word);
        } else if let Ok(address) = bare.parse::<IpAddr>() {
            assert!(address.is_loopback(), "{word} is not loopback");
        } else if let Some((_, ending)) = word.rsplit_once('.') {
            assert!(!word.contains(':'), "{word} names a port");
            if ending == "invalid" {
                hosts.push(word);
            } else {
                assert!(
                    file_endings.contains(&ending),
                    "{word} is neither a file nor a host under .invalid"
                );
            }
        }
    }
    for (at, _) in text.match_indices("://") {
        let host: String = text[at + 3..]
            .chars()
            .take_while(|symbol| is_part_of_a_name(*symbol))
            .collect();
        assert!(
            host.is_empty() || host.ends_with(".invalid"),
            "{host} is not a host under .invalid"
        );
    }

    assert_eq!(addresses, ["127.0.0.1:0"]);
    assert_eq!(hosts, ["knock.example.invalid"]);
}

// spec: server-config/the-server-reads-its-settings-from-a-file
#[test]
fn a_relative_path_follows_the_file() {
    let folder = work_folder();
    let file = folder.path().join("deep/settings.toml");
    let here = folder.path().join("deep");

    let settings = Settings::parse(WHOLE, &file).unwrap();

    assert_eq!(
        settings,
        Settings {
            listen: "127.0.0.1:0".parse().unwrap(),
            data_dir: here.join("data"),
            ruleset: here.join("rules/ruleset.json"),
            word_lists: vec![here.join("words/list.vwl"), here.join("words/older.vwl")],
            max_games: 12,
            tls: TlsSettings {
                certificate: here.join("tls/cert.pem"),
                private_key: here.join("tls/key.pem"),
            },
            knock: Some(KnockSettings {
                address: "https://knock.example.invalid".to_owned(),
                ca_certificate: Some(here.join("tls/knock-ca.pem")),
            }),
        }
    );

    fs::create_dir_all(here.join("words")).unwrap();
    fs::create_dir_all(here.join("rules")).unwrap();
    fs::write(
        &file,
        without_line(WHOLE, "word_lists")
            .replace("max_games = 12", "word_lists = [\"words/list.vwl\"]"),
    )
    .unwrap();
    fs::write(here.join("words/list.vwl"), all_a_words().as_bytes()).unwrap();
    fs::copy(outside(CLASSIC), here.join("rules/ruleset.json")).unwrap();
    let loaded = Settings::load(&file).unwrap();
    assert_eq!(loaded.max_games, DEFAULT_MAX_GAMES);
    let service = Service::from_settings(&loaded, None).unwrap();
    assert_eq!(service.newest_list(), all_a_words().id());
    assert!(here.join("data").join(FILE_NAME).is_file());

    let absolute = folder.path().join("elsewhere/data");
    let text = WHOLE.replace("\"data\"", &format!("{:?}", absolute.to_str().unwrap()));
    assert_eq!(Settings::parse(&text, &file).unwrap().data_dir, absolute);
}

// spec: server-config/the-server-reads-its-settings-from-a-file
#[test]
fn an_unknown_key_is_refused() {
    let file = Path::new("/somewhere/settings.toml");
    let cases = [
        (WHOLE.replace("listen =", "lisen ="), "lisen"),
        (
            WHOLE.replace("certificate = \"tls/cert", "certficate = \"tls/cert"),
            "tls.certficate",
        ),
        (WHOLE.replace("address =", "adress ="), "knock.adress"),
        (format!("{WHOLE}\n[tsl]\ncertificate = \"x\"\n"), "tsl"),
    ];

    for (text, unknown) in cases {
        let error = Settings::parse(&text, file).unwrap_err();
        assert!(
            matches!(&error, ConfigError::UnknownKey { path, key } if path == file && key == unknown),
            "{error}"
        );
        let message = error.to_string();
        assert!(message.contains("/somewhere/settings.toml"), "{message}");
        assert!(message.contains(unknown), "{message}");
    }
}

// spec: server-config/the-server-reads-its-settings-from-a-file
#[test]
fn a_missing_key_is_refused() {
    let file = Path::new("/somewhere/settings.toml");
    let cases = [
        (without_line(WHOLE, "listen"), "listen"),
        (without_line(WHOLE, "data_dir"), "data_dir"),
        (without_line(WHOLE, "ruleset"), "ruleset"),
        (without_line(WHOLE, "word_lists"), "word_lists"),
        (without_line(WHOLE, "certificate"), "tls.certificate"),
        (without_line(WHOLE, "private_key"), "tls.private_key"),
        (without_line(WHOLE, "address"), "knock.address"),
        (WHOLE.split("[tls]").next().unwrap().to_owned(), "tls"),
    ];

    for (text, missing) in cases {
        let error = Settings::parse(&text, file).unwrap_err();
        assert!(
            matches!(&error, ConfigError::MissingKey { path, key } if path == file && *key == missing),
            "{error}"
        );
        let message = error.to_string();
        assert!(message.contains("/somewhere/settings.toml"), "{message}");
        assert!(message.contains(missing), "{message}");
    }

    let optional = without_line(&without_line(WHOLE, "max_games"), "ca_certificate");
    let settings = Settings::parse(&optional, file).unwrap();
    assert_eq!(settings.max_games, 100_000);
    assert_eq!(settings.knock.unwrap().ca_certificate, None);
}

// spec: server-config/the-server-reads-its-settings-from-a-file
#[test]
fn a_missing_file_and_a_value_of_the_wrong_kind_are_refused() {
    let folder = work_folder();
    let missing = folder.path().join("no-such-settings.toml");
    let error = Settings::load(&missing).unwrap_err();
    assert!(matches!(&error, ConfigError::Unreadable { path, .. } if *path == missing));
    assert!(error.to_string().contains("no-such-settings.toml"));

    let file = Path::new("/somewhere/settings.toml");
    let cases = [
        (
            WHOLE.replace("max_games = 12", "max_games = \"many\""),
            "max_games",
        ),
        (
            WHOLE.replace("max_games = 12", "max_games = -1"),
            "max_games",
        ),
        (WHOLE.replace("\"data\"", "7"), "data_dir"),
        (
            WHOLE.replace(
                "[\"words/list.vwl\", \"words/older.vwl\"]",
                "\"words/list.vwl\"",
            ),
            "word_lists",
        ),
        (WHOLE.replace("\"tls/key.pem\"", "true"), "private_key"),
    ];
    for (text, key) in cases {
        let error = Settings::parse(&text, file).unwrap_err();
        assert!(matches!(error, ConfigError::WrongKind { .. }), "{error}");
        let message = error.to_string();
        assert!(message.contains("/somewhere/settings.toml"), "{message}");
        assert!(message.contains(key), "{message}");
    }

    for listen in ["localhost", "127.0.0.1", "nowhere:0", ""] {
        let text = WHOLE.replace("127.0.0.1:0", listen);
        let error = Settings::parse(&text, file).unwrap_err();
        assert!(
            matches!(&error, ConfigError::BadListen { value, .. } if value == listen),
            "{error}"
        );
        assert!(error.to_string().contains("listen"));
    }

    let error = Settings::parse("listen = ", file).unwrap_err();
    assert!(matches!(error, ConfigError::NotToml { .. }), "{error}");
    assert!(error.to_string().contains("/somewhere/settings.toml"));
}

// spec: server-config/the-server-reads-its-settings-from-a-file
#[test]
fn a_word_list_file_that_is_no_word_list_stops_the_service() {
    let folder = work_folder();
    let settings = Settings {
        listen: "127.0.0.1:0".parse().unwrap(),
        data_dir: folder.path().join("data"),
        ruleset: outside(CLASSIC),
        word_lists: vec![folder.path().join("words.vwl")],
        max_games: 5,
        tls: TlsSettings {
            certificate: folder.path().join("cert.pem"),
            private_key: folder.path().join("key.pem"),
        },
        knock: None,
    };

    let missing = Service::from_settings(&settings, None).unwrap_err();
    assert!(
        matches!(&missing, ServiceError::WordListUnreadable { path, .. } if *path == settings.word_lists[0]),
        "{missing}"
    );
    fs::write(&settings.word_lists[0], b"not a word list").unwrap();
    let invalid = Service::from_settings(&settings, None).unwrap_err();
    assert!(
        matches!(invalid, ServiceError::WordListInvalid { .. }),
        "{invalid}"
    );
    assert!(invalid.to_string().contains("words.vwl"));
    let none = Service::from_settings(
        &Settings {
            word_lists: Vec::new(),
            ..settings.clone()
        },
        None,
    )
    .unwrap_err();
    assert!(matches!(none, ServiceError::NoWordList), "{none}");
    let no_ruleset = Service::from_settings(
        &Settings {
            ruleset: folder.path().join("no-ruleset.json"),
            ..settings
        },
        None,
    )
    .unwrap_err();
    assert!(no_ruleset.to_string().contains("no-ruleset.json"));
}

// spec: server-config/the-server-speaks-only-tls
#[test]
fn a_certificate_for_local_play_names_the_local_names_and_the_names_given() {
    let made = dev_cert::generate(&["game.test".to_owned(), "192.0.2.7".to_owned()]).unwrap();

    assert!(
        made.certificate_pem
            .starts_with("-----BEGIN CERTIFICATE-----")
    );
    assert!(made.private_key_pem.contains("PRIVATE KEY-----"));
    assert_eq!(LOCAL_NAMES, ["localhost", "127.0.0.1", "::1", "10.0.2.2"]);
    let certificate = pem_bytes(&made.certificate_pem);
    let mut ipv6_loopback = [0u8; 16];
    ipv6_loopback[15] = 1;
    for (what, name) in [
        ("localhost", b"localhost".as_slice()),
        ("the name given", b"game.test"),
        ("127.0.0.1", &[0x87, 4, 127, 0, 0, 1]),
        ("10.0.2.2", &[0x87, 4, 10, 0, 2, 2]),
        ("the address given", &[0x87, 4, 192, 0, 2, 7]),
        ("::1", &[[0x87, 16].as_slice(), &ipv6_loopback].concat()),
    ] {
        assert!(holds(&certificate, name), "the certificate lacks {what}");
    }
    let other = dev_cert::generate(&[]).unwrap();
    assert_ne!(other.private_key_pem, made.private_key_pem);
    assert!(!holds(&pem_bytes(&other.certificate_pem), b"game.test"));
}

// spec: server-config/the-server-speaks-only-tls
#[test]
fn the_dev_cert_command_writes_a_certificate_and_a_key() {
    let folder = work_folder();
    let out = folder.path().join("tls");

    let output = Command::new(env!("CARGO_BIN_EXE_vyrds-server"))
        .args(["dev-cert", "--out"])
        .arg(&out)
        .args(["--name", "game.test", "--name", "other.test"])
        .output()
        .unwrap();

    assert!(output.status.success(), "{output:?}");
    let certificate = fs::read_to_string(out.join(CERTIFICATE_FILE)).unwrap();
    let key = fs::read_to_string(out.join(PRIVATE_KEY_FILE)).unwrap();
    assert_eq!(CERTIFICATE_FILE, "cert.pem");
    assert_eq!(PRIVATE_KEY_FILE, "key.pem");
    assert!(key.contains("PRIVATE KEY-----"));
    let der = pem_bytes(&certificate);
    assert!(holds(&der, b"localhost"));
    assert!(holds(&der, b"game.test"));
    assert!(holds(&der, b"other.test"));
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = fs::metadata(out.join(PRIVATE_KEY_FILE))
            .unwrap()
            .permissions()
            .mode();
        assert_eq!(mode & 0o077, 0, "the key file is readable by others");
    }

    let again = dev_cert::write(&out, &[]).unwrap();
    assert_eq!(again.certificate, out.join(CERTIFICATE_FILE));
    assert_eq!(again.private_key, out.join(PRIVATE_KEY_FILE));
    assert_ne!(fs::read_to_string(&again.private_key).unwrap(), key);

    for arguments in [
        vec!["dev-cert"],
        vec!["dev-cert", "--out"],
        vec!["dev-cert", "--folder", "x"],
        vec!["serve"],
        vec!["serve", "--confg", "x"],
        vec!["play"],
        vec![],
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_vyrds-server"))
            .args(&arguments)
            .output()
            .unwrap();
        assert!(!output.status.success(), "{arguments:?}");
        assert!(!output.stderr.is_empty(), "{arguments:?}");
    }
    let help = Command::new(env!("CARGO_BIN_EXE_vyrds-server"))
        .arg("--help")
        .output()
        .unwrap();
    assert!(help.status.success());
    let usage = String::from_utf8(help.stdout).unwrap();
    assert!(usage.contains("serve --config <path>"));
    assert!(usage.contains("dev-cert --out <folder>"));
}

// spec: server-config/the-server-speaks-only-tls
#[tokio::test]
async fn no_certificate_no_server() {
    let folder = work_folder();
    let made = dev_cert::write(&folder.path().join("tls"), &[]).unwrap();
    let settings = Settings {
        listen: "127.0.0.1:0".parse().unwrap(),
        data_dir: folder.path().join("data"),
        ruleset: outside(CLASSIC),
        word_lists: vec![outside(SHIPPED_WORDS)],
        max_games: 5,
        tls: TlsSettings {
            certificate: folder.path().join("tls/no-such-cert.pem"),
            private_key: made.private_key.clone(),
        },
        knock: None,
    };

    let error = vyrds_server::start(settings.clone(), None)
        .await
        .unwrap_err();

    assert!(
        matches!(&error, StartError::Unreadable { path, .. } if *path == settings.tls.certificate),
        "{error}"
    );
    assert!(error.to_string().contains("no-such-cert.pem"));

    let no_key = Settings {
        tls: TlsSettings {
            certificate: made.certificate.clone(),
            private_key: folder.path().join("tls/no-such-key.pem"),
        },
        ..settings.clone()
    };
    let error = vyrds_server::start(no_key, None).await.unwrap_err();
    assert!(error.to_string().contains("no-such-key.pem"), "{error}");

    fs::write(
        folder.path().join("tls/not-a-cert.pem"),
        "not a certificate",
    )
    .unwrap();
    let not_a_certificate = Settings {
        tls: TlsSettings {
            certificate: folder.path().join("tls/not-a-cert.pem"),
            private_key: made.private_key,
        },
        ..settings.clone()
    };
    let error = vyrds_server::start(not_a_certificate, None)
        .await
        .unwrap_err();
    assert!(matches!(error, StartError::Tls { .. }), "{error}");
    assert!(error.to_string().contains("not-a-cert.pem"));

    assert!(
        !settings.data_dir.exists(),
        "a server that did not start made a data folder"
    );
}

// spec: server-config/the-server-speaks-only-tls
#[test]
fn the_serve_command_ends_with_a_message_that_names_the_missing_file() {
    let folder = work_folder();
    let missing = folder.path().join("no-such-settings.toml");
    let output = Command::new(env!("CARGO_BIN_EXE_vyrds-server"))
        .args(["serve", "--config"])
        .arg(&missing)
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("no-such-settings.toml"));

    let made = dev_cert::write(&folder.path().join("tls"), &[]).unwrap();
    let settings = folder.path().join("settings.toml");
    let text = format!(
        "listen = \"127.0.0.1:0\"\ndata_dir = \"data\"\nruleset = {:?}\nword_lists = [{:?}]\n\
         [tls]\ncertificate = \"tls/no-such-cert.pem\"\nprivate_key = {:?}\n",
        outside(CLASSIC).to_str().unwrap(),
        outside(SHIPPED_WORDS).to_str().unwrap(),
        made.private_key.to_str().unwrap(),
    );
    fs::write(&settings, text).unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_vyrds-server"))
        .args(["serve", "--config"])
        .arg(&settings)
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(
        String::from_utf8_lossy(&output.stderr).contains("no-such-cert.pem"),
        "{output:?}"
    );
}

// spec: server-config/the-server-keeps-its-data-in-its-own-folder
#[test]
fn a_first_start_makes_the_database() {
    let folder = work_folder();
    let data = folder.path().join("not/yet/there");
    assert!(!data.exists());

    let store = Store::open(&data).unwrap();

    assert_eq!(FILE_NAME, "vyrds.sqlite3");
    assert_eq!(store.path(), data.join("vyrds.sqlite3"));
    assert!(data.join("vyrds.sqlite3").is_file());
    assert_eq!(store.schema_version().unwrap(), i64::from(SCHEMA_VERSION));
    assert_eq!(store.game_count().unwrap(), 0);
    drop(store);

    let database = Connection::open(data.join(FILE_NAME)).unwrap();
    let version: i64 = database
        .query_row(
            "SELECT value FROM meta WHERE key = 'schema_version'",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(version, i64::from(SCHEMA_VERSION));
    let mode: String = database
        .query_row("PRAGMA journal_mode", [], |row| row.get(0))
        .unwrap();
    assert_eq!(mode, "wal");
    drop(database);

    let again = Store::open(&data).unwrap();
    assert_eq!(again.schema_version().unwrap(), i64::from(SCHEMA_VERSION));
    let others: Vec<_> = fs::read_dir(&data)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .filter(|name| !name.starts_with(FILE_NAME))
        .collect();
    assert_eq!(others, Vec::<String>::new());
}

// spec: server-config/the-server-keeps-its-data-in-its-own-folder
#[test]
fn a_newer_database_is_refused() {
    let folder = work_folder();
    drop(Store::open(folder.path()).unwrap());
    let set_version = |version: i64| {
        Connection::open(folder.path().join(FILE_NAME))
            .unwrap()
            .execute("UPDATE meta SET value = ?1", [version])
            .unwrap();
    };
    let newer = i64::from(SCHEMA_VERSION) + 1;

    set_version(newer);
    let error = Store::open(folder.path()).unwrap_err();

    assert!(
        matches!(
            &error,
            StoreError::NewerSchema { found, supported, .. }
                if *found == newer && *supported == SCHEMA_VERSION
        ),
        "{error}"
    );
    let message = error.to_string();
    assert!(message.contains(&format!("version {newer}")), "{message}");
    assert!(
        message.contains(&format!("version {SCHEMA_VERSION}")),
        "{message}"
    );
    assert!(message.contains(FILE_NAME), "{message}");

    set_version(0);
    let error = Store::open(folder.path()).unwrap_err();
    assert!(matches!(error, StoreError::UnknownSchema { .. }), "{error}");

    set_version(i64::from(SCHEMA_VERSION));
    assert!(Store::open(folder.path()).is_ok());
}

// spec: server-config/the-server-keeps-its-data-in-its-own-folder
#[test]
fn the_store_keeps_foreign_keys_on() {
    let folder = work_folder();
    let store = Store::open(folder.path()).unwrap();
    let orphan = vyrds_server::referee::GameRecord {
        id: vyrds_server::referee::GameId([1; 16]),
        players: 2,
        seed: vyrds_rules::Seed([2; 32]),
        join_secret_hash: [3; 32],
        ruleset_hash: [4; 32],
        word_list: all_a_words().id(),
        seats: Vec::new(),
        moves: Vec::new(),
    };

    let stored = store.open_game(|_| (Some(orphan), ()));

    assert!(
        matches!(stored, Err(StoreError::Sqlite(_))),
        "a game was stored without its ruleset"
    );
    assert_eq!(store.game_count().unwrap(), 0);
}
