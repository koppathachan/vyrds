mod support;

use std::collections::BTreeSet;
use std::sync::LazyLock;

use support::{
    ADDITIONS, BASE, REMOVALS, Shipped, build_shipped, classic, newest_shipped, outside_text,
    sha256_hex, shipped_lists,
};
use vyrds_lexicon::WordList;
use vyrds_rules::{
    Cell, Game, Move, MoveError, Outcome, PlacedTile, Placement, PlacementError, Seed, Tile,
};
use vyrds_wordtool::build::Built;

/// The newest shipped list and the shipped sources built as its version,
/// made once for all the tests here.
static NEWEST: LazyLock<(Shipped, Built)> = LazyLock::new(|| {
    let shipped = newest_shipped();
    let built = build_shipped(shipped.version);
    (shipped, built)
});

fn forbidden_name() -> String {
    ["scra", "bble"].concat()
}

fn forbidden_nicknames() -> [String; 3] {
    let nickname = ["bin", "go"].concat();
    [
        nickname.clone(),
        format!("{nickname}s"),
        format!("{nickname}es"),
    ]
}

// spec: word-list/the-word-list-is-built-from-a-base-list-additions-and-removals
#[test]
fn the_shipped_sources_build_the_shipped_list() {
    let (_, built) = &*NEWEST;
    let list = &built.list;

    for word in [
        "QI", "ZA", "EMAIL", "SELFIE", "OK", "ZEN", "EMOJI", "WIFI", "VAX",
    ] {
        assert!(list.contains(word), "{word}");
    }
    assert!(list.words().all(|word| (2..=15).contains(&word.len())));
    assert!(list.words().any(|word| word.len() == 15));
    assert!(list.len() > 190_000);
    assert!(built.dropped > 0);
    assert!(list.len() + built.dropped >= outside_text(BASE).lines().count());
}

// spec: word-list/the-compiled-word-list-is-one-compact-file
#[test]
fn the_shipped_file_matches_its_sources() {
    let (shipped, built) = &*NEWEST;

    assert!(
        built.list.as_bytes() == shipped.bytes,
        "{} is not what the sources build; rebuild it as a new version",
        shipped.file_name
    );
    assert_eq!(built.list.version(), shipped.version);
}

// spec: word-list/the-compiled-word-list-is-one-compact-file
#[test]
fn the_shipped_file_is_small() {
    let lists = shipped_lists();

    assert!(
        lists
            .iter()
            .any(|list| list.file_name == "vyrds-words-1.vwl")
    );
    for list in lists {
        assert!(
            list.bytes.len() < 300_000,
            "{} has {} bytes",
            list.file_name,
            list.bytes.len()
        );
    }
}

// spec: word-list/a-word-list-has-an-identity
#[test]
fn the_shipped_hash_file_is_true() {
    for shipped in shipped_lists() {
        let hex = sha256_hex(&shipped.bytes);

        assert_eq!(
            shipped.hash_file,
            format!("{hex}  {}\n", shipped.file_name),
            "{}",
            shipped.file_name
        );
        let id = WordList::from_bytes(&shipped.bytes).unwrap().id();
        assert_eq!(id.version, shipped.version, "{}", shipped.file_name);
        assert_eq!(id.hash_hex(), hex, "{}", shipped.file_name);
        assert_eq!(id.to_string(), format!("{}:{hex}", shipped.version));
    }
}

// spec: word-list/a-compiled-word-list-answers-lookups
#[test]
fn every_word_of_the_shipped_list_is_found() {
    let (shipped, built) = &*NEWEST;
    let list = WordList::from_bytes(&shipped.bytes).unwrap();

    let mut count = 0;
    for word in built.list.words() {
        assert!(list.contains(word), "{word}");
        count += 1;
    }

    assert_eq!(list.len(), count);
    assert!(list.words().eq(built.list.words()));
    for word in ["QZ", "ZENN", "zen", "", "Z", "ABCDEFGHIJKLMNOP"] {
        assert!(!list.contains(word), "{word:?}");
    }
}

// spec: word-list/a-compiled-word-list-answers-lookups
#[test]
fn the_rules_accept_a_move_through_the_real_list() {
    let (shipped, _) = &*NEWEST;
    let list = WordList::from_bytes(&shipped.bytes).unwrap();
    let ruleset = classic::ruleset();
    let holds = |game: &Game, letter: char| {
        game.rack(0)
            .is_some_and(|rack| rack.contains(&Tile::Letter(letter)))
    };
    let mut game = (0u64..100_000)
        .map(|number| {
            let mut bytes = [0u8; 32];
            bytes[..8].copy_from_slice(&number.to_le_bytes());
            Game::new(ruleset.clone(), 2, Seed(bytes)).unwrap()
        })
        .find(|game| "ZEN".chars().all(|letter| holds(game, letter)))
        .expect("a seed that deals Z, E and N to the first player");
    let across_the_centre = |word: &str| {
        Move::Place(
            ["G8", "H8", "I8"]
                .into_iter()
                .zip(word.chars())
                .map(|(cell, letter)| Placement {
                    cell: Cell::from_name(cell).unwrap(),
                    tile: PlacedTile::Letter(letter),
                })
                .collect(),
        )
    };

    let not_a_word = game.apply(0, &across_the_centre("ZNE"), &list);
    let accepted = game.apply(0, &across_the_centre("ZEN"), &list);

    assert_eq!(
        not_a_word,
        Err(MoveError::Placement(PlacementError::NotAWord {
            word: "ZNE".to_owned()
        }))
    );
    let Ok(Outcome::Placed { play, .. }) = accepted else {
        panic!("ZEN is refused: {accepted:?}");
    };
    assert_eq!(play.words.len(), 1);
    assert_eq!(play.words[0].word, "ZEN");
    assert_eq!(play.score, 24);
    assert_eq!(game.scores(), [24, 0]);
}

// spec: word-list/the-shipped-word-list-follows-the-wording-rule
#[test]
fn the_shipped_sources_leave_the_words_out() {
    let name = forbidden_name();
    let nicknames = forbidden_nicknames();

    for file in [BASE, ADDITIONS, REMOVALS] {
        let text = outside_text(file);
        assert!(text.lines().count() > 0, "{file} is empty");
        for (index, line) in text.lines().enumerate() {
            let line = line.to_lowercase();
            let word = line.trim().trim_matches('"');
            assert!(!line.contains(&name), "{file}: line {}", index + 1);
            assert!(
                !nicknames.iter().any(|nickname| word == nickname),
                "{file}: line {}",
                index + 1
            );
        }
    }
}

// spec: word-list/the-shipped-word-list-follows-the-wording-rule
#[test]
fn the_shipped_list_leaves_the_words_out() {
    let name = forbidden_name().to_uppercase();
    let nicknames: BTreeSet<String> = forbidden_nicknames()
        .iter()
        .map(|nickname| nickname.to_uppercase())
        .collect();

    for shipped in shipped_lists() {
        let list = WordList::from_bytes(&shipped.bytes).unwrap();
        assert!(list.len() > 190_000, "{}", shipped.file_name);

        let mut position = 0;
        for word in list.words() {
            position += 1;
            assert!(
                !word.contains(&name),
                "{}: word {position}",
                shipped.file_name
            );
            assert!(
                !nicknames.contains(word),
                "{}: word {position}",
                shipped.file_name
            );
        }
        for nickname in &nicknames {
            assert!(!list.contains(nickname), "{}", shipped.file_name);
        }
    }
}
