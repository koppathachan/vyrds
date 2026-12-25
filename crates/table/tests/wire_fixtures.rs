mod support;

use std::collections::BTreeSet;
use std::fs;
use std::sync::Arc;

use support::fixtures::{GAME_ID, fixtures};
use support::{WIRE_FIXTURES, classic, outside};
use vyrds_proto::Message;
use vyrds_proto::v1;
use vyrds_proto::view::holds_rack;
use vyrds_rules::{PlacedTile, Tile};
use vyrds_table::{Phase, Table, read_ruleset_bytes};

/// Set to `1`, this makes the test below write the fixture files afresh.
const UPDATE: &str = "VYRDS_UPDATE_FIXTURES";

fn file_name(fixture: &str) -> String {
    format!("{fixture}.bin")
}

// spec: game-table/the-wire-fixtures-are-what-the-rust-code-encodes
#[test]
fn the_committed_fixtures_are_what_the_rust_code_encodes() {
    let folder = outside(WIRE_FIXTURES);
    let fixtures = fixtures();

    if std::env::var_os(UPDATE).is_some_and(|value| value == "1") {
        fs::create_dir_all(&folder).unwrap();
        for (name, bytes) in &fixtures {
            fs::write(folder.join(file_name(name)), bytes).unwrap();
        }
        return;
    }

    for (name, bytes) in &fixtures {
        let path = folder.join(file_name(name));
        let committed = fs::read(&path).unwrap_or_else(|error| {
            panic!(
                "{} cannot be read ({error}); run `{UPDATE}=1 cargo test -p vyrds-table \
                 --test wire_fixtures` and commit the files",
                path.display()
            )
        });
        assert!(
            committed == *bytes,
            "{} is not what the Rust code encodes; run `{UPDATE}=1 cargo test -p vyrds-table \
             --test wire_fixtures` and commit the files",
            path.display()
        );
    }
}

// spec: game-table/the-wire-fixtures-are-what-the-rust-code-encodes
#[test]
fn the_folder_holds_the_fixtures_and_nothing_else() {
    let expected: BTreeSet<String> = fixtures().iter().map(|(name, _)| file_name(name)).collect();
    assert_eq!(expected.len(), 16, "two fixtures share a name");

    let held: BTreeSet<String> = fs::read_dir(outside(WIRE_FIXTURES))
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect();

    assert_eq!(held, expected);
}

// spec: game-table/the-wire-fixtures-are-what-the-rust-code-encodes
#[test]
fn the_fixtures_are_messages_the_table_reads() {
    let fixtures = fixtures();
    let bytes_of = |wanted: &str| {
        let (_, bytes) = fixtures.iter().find(|(name, _)| *name == wanted).unwrap();
        bytes.as_slice()
    };
    let ruleset = read_ruleset_bytes(bytes_of("ruleset")).unwrap();
    assert_eq!(ruleset, Arc::new(classic()));
    let names = |bytes: &[u8]| String::from_utf8(bytes.to_vec()).ok();
    let read = |name: &str| Table::read_bytes(bytes_of(name), &GAME_ID, &ruleset, &names).unwrap();

    let waiting = read("view_waiting");
    let active = read("view_active");
    let public = read("view_public");
    let ended = read("view_ended");

    let phases = [&waiting, &active, &public, &ended].map(|table| table.snapshot().phase);
    assert_eq!(
        phases,
        [Phase::Waiting, Phase::Active, Phase::Active, Phase::Ended]
    );
    assert_eq!(waiting.snapshot().seats[0].name.as_deref(), Some("Asha"));
    assert!(!waiting.snapshot().seats[1].joined);
    assert_eq!(active.snapshot().seats[1].name.as_deref(), Some("Ben"));
    assert_eq!(active.snapshot().rack.len(), 7);
    assert_eq!(active.snapshot().rack[1], Tile::Blank);
    assert_eq!(active.snapshot().board.len(), 3);
    assert_eq!(
        active.snapshot().board[2].tile,
        PlacedTile::Blank('L'),
        "the L of the board was played from a blank"
    );
    assert!(public.snapshot().rack.is_empty());
    assert_eq!(public.snapshot().board, active.snapshot().board);
    assert_eq!(holds_rack(bytes_of("view_active")), Ok(true));
    assert_eq!(holds_rack(bytes_of("view_public")), Ok(false));
    assert_eq!(ended.snapshot().seat, 1);
    assert_eq!(ended.snapshot().rack, [Tile::Letter('Z')]);
    let result = ended.snapshot().result.clone().unwrap();
    assert_eq!(result.final_scores, [31, -4]);
    assert_eq!((result.winners, result.resigned), (vec![0], Some(1)));
    for name in ["preview_checked", "preview_unchecked", "preview_refused"] {
        assert!(v1::MovePreview::decode(bytes_of(name)).is_ok(), "{name}");
    }
    for name in ["refusal_word", "refusal_cell", "refusal_stale"] {
        let refusal = v1::MoveRefusal::decode(bytes_of(name)).unwrap();
        assert!(!refusal.detail.is_empty(), "{name}");
    }
    assert_eq!(bytes_of("move_pass"), [0x1A, 0x00]);
    assert_eq!(bytes_of("move_resign"), [0x22, 0x00]);
}
