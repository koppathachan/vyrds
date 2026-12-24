mod support;

use support::{fixture, outside, text};
use vyrds_rules::{Cell, CellBonus, Ruleset, RulesetError};
use vyrds_ruleset_file::{RulesetFileError, RulesetProblem, load, parse};

// spec: terminal-game/the-terminal-game-loads-its-ruleset-and-word-list-from-files
#[test]
fn the_shipped_classic_file_loads() {
    let ruleset = load(&outside("data/classic.json")).unwrap();
    let count = |wanted: CellBonus| {
        (0..ruleset.rows())
            .flat_map(|row| (0..ruleset.cols()).map(move |col| Cell::new(row, col)))
            .filter(|cell| ruleset.bonus(*cell) == Some(wanted))
            .count()
    };

    assert_eq!(ruleset.rows(), 15);
    assert_eq!(ruleset.cols(), 15);
    assert_eq!(count(CellBonus { letter: 1, word: 3 }), 8);
    assert_eq!(count(CellBonus { letter: 1, word: 2 }), 17);
    assert_eq!(count(CellBonus { letter: 3, word: 1 }), 12);
    assert_eq!(count(CellBonus { letter: 2, word: 1 }), 24);
    assert_eq!(ruleset.tile_count(), 100);
    assert_eq!(ruleset.total_points(), 187);
    assert_eq!(ruleset.blanks(), 2);
    assert_eq!(ruleset.rack_size(), 7);
    assert_eq!(ruleset.all_tiles_bonus(), 50);
}

// spec: terminal-game/the-terminal-game-loads-its-ruleset-and-word-list-from-files
#[test]
fn every_malformed_ruleset_file_is_refused_with_its_name_and_its_problem() {
    let load = |name: &str| {
        let path = fixture(name);
        let error = load(&path).unwrap_err();
        assert!(error.to_string().contains(&text(&path)), "{error}");
        error
    };
    let problem = |name: &str| match load(name) {
        RulesetFileError::Invalid { problem, .. } => problem,
        other => panic!("{name} was readable, yet: {other}"),
    };

    assert!(matches!(
        load("no-such-file.json"),
        RulesetFileError::Unreadable { .. }
    ));
    assert!(matches!(
        problem("cut-off.json"),
        RulesetProblem::BadJson(_)
    ));
    assert!(matches!(
        problem("format-2.json"),
        RulesetProblem::UnsupportedFormat { found: 2 }
    ));
    assert!(matches!(
        problem("unknown-symbol.json"),
        RulesetProblem::UnknownSymbol {
            symbol: '#',
            row: 2
        }
    ));
    assert!(matches!(
        problem("long-legend-symbol.json"),
        RulesetProblem::LegendSymbol { symbol } if symbol == "ww"
    ));
    assert!(matches!(
        problem("long-letter.json"),
        RulesetProblem::Letter { letter } if letter == "AB"
    ));
    assert!(matches!(
        problem("even-board.json"),
        RulesetProblem::Unplayable(RulesetError::NoCentre { rows: 6, cols: 7 })
    ));
}

// spec: terminal-game/the-terminal-game-loads-its-ruleset-and-word-list-from-files
#[test]
fn a_cut_off_ruleset_file_never_panics() {
    let whole = std::fs::read_to_string(outside("data/classic.json")).unwrap();
    assert!(parse(&whole).is_ok());

    for end in (0..whole.len()).filter(|end| whole.is_char_boundary(*end)) {
        let cut = &whole[..end];
        if cut.trim_end() == whole.trim_end() {
            continue;
        }

        assert!(parse(cut).is_err(), "cut at {end}");
    }
    for junk in [
        "",
        "[]",
        "7",
        "{}",
        "{\"format\": \"1\"}",
        "{\"format\": -1}",
    ] {
        assert!(parse(junk).is_err(), "{junk}");
    }
}

// spec: terminal-game/the-terminal-game-loads-its-ruleset-and-word-list-from-files
#[test]
fn the_text_of_a_file_gives_the_values_the_file_gives() {
    let path = outside("data/classic.json");
    let whole = std::fs::read_to_string(&path).unwrap();

    let spec = parse(&whole).unwrap();

    assert_eq!(spec.board.len(), 15);
    assert_eq!(spec.letters.len(), 26);
    assert_eq!(spec.letters[0].letter, 'A');
    assert_eq!(spec.letters[25].letter, 'Z');
    assert_eq!(Ruleset::new(spec).unwrap(), load(&path).unwrap());
}
