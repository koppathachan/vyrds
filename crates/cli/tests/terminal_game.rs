mod support;

use std::io::Cursor;
use std::path::PathBuf;

use support::{
    SHIPPED_WORDS, classic, classic_game, fixture, holds, launch, outside, passes, program,
    program_with_default_files, rack_text, real_game, screens, script, seed, seed_hex, seed_where,
    shipped_words_hash, small, small_game, small_seed, stderr, stdout, text, work_file,
};
use vyrds_cli::command::{self, Command, CommandError};
use vyrds_cli::launch::{Invocation, Options, OptionsError, USAGE};
use vyrds_cli::ruleset_file::{self, RulesetFileError, RulesetProblem};
use vyrds_cli::table::{self, CLEAR_SCREEN, LayoutError, placements_for};
use vyrds_cli::word_list::{self, WordList, WordListError, WordListProblem, Words};
use vyrds_cli::{LaunchError, run};
use vyrds_lexicon::FormatError;
use vyrds_rules::{Board, Cell, CellBonus, PlacedTile, Placement, RulesetError, Seed, Tile};

const HORN_ROW: &str = " 8  =  .  .  '  .  H  O  R  N  .  .  '  .  .  =";

// spec: terminal-game/the-terminal-game-loads-its-ruleset-and-word-list-from-files
#[test]
fn the_shipped_classic_file_loads() {
    let ruleset = ruleset_file::load(&outside("data/classic.json")).unwrap();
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
fn the_tiny_test_word_list_loads() {
    let words = word_list::load(&outside("data/test-words.txt")).unwrap();

    assert!(matches!(words, Words::Text(_)));
    assert!(words.len() > 300);
    for word in [
        "HORN", "FARM", "PASTE", "FARMS", "MOB", "NOT", "BE", "BIT", "PI", "AT",
    ] {
        assert!(words.contains(word), "{word}");
    }
    assert!(!words.contains("QZX"));
}

// spec: terminal-game/the-terminal-game-loads-its-ruleset-and-word-list-from-files
#[test]
fn the_shipped_compiled_word_list_loads() {
    let words = word_list::load(&outside(SHIPPED_WORDS)).unwrap();

    assert!(matches!(words, Words::Compiled(_)));
    assert!(words.len() > 190_000);
    assert!(!words.is_empty());
    for word in ["HORN", "FARM", "PASTE", "QI", "ZA", "EMAIL", "ZEN", "OK"] {
        assert!(words.contains(word), "{word}");
    }
    assert!(!words.contains("QZX"));
    assert!(!words.contains("horn"));
    let identity = words.identity().unwrap();
    assert_eq!(identity.version, 1);
    assert_eq!(identity.hash_hex(), shipped_words_hash());
}

// spec: terminal-game/the-terminal-game-loads-its-ruleset-and-word-list-from-files
#[test]
fn the_default_word_list_is_the_real_one() {
    let tiny = word_list::load(&outside("data/test-words.txt")).unwrap();
    assert!(!tiny.contains("QI"));
    let seed = seed_where(&classic(), 2, |game| holds(game, 0, "QI"));
    let default_files = ["--seed".to_owned(), seed_hex(&seed)];
    let typed = script(&[&["place H8 across QI"], &[]]);

    let output = program_with_default_files(&default_files, &typed);
    let (_, with_the_tiny_list) = launch(&classic_game(&seed), &typed);

    assert!(output.status.success());
    assert!(stderr(&output).is_empty());
    let shown = stdout(&output);
    let screens = screens(&shown);
    assert!(!screens[0].contains("Refused"));
    assert!(screens[1].starts_with("Player 1 played QI 22, for 22 points.\n"));
    assert!(with_the_tiny_list.contains("Refused: QI is not in the word list.\n"));
    assert!(!with_the_tiny_list.contains("Player 1 played"));
}

// spec: terminal-game/the-terminal-game-loads-its-ruleset-and-word-list-from-files
#[test]
fn a_plain_text_word_list_still_loads() {
    let words = word_list::load(&fixture("small-words.txt")).unwrap();
    let typed = script(&[&["place C4 across COAT", "place C4 across CAT"], &[]]);

    let (outcome, shown) = launch(&small_game(&small_seed()), &typed);

    assert!(matches!(words, Words::Text(_)));
    assert_eq!(words.identity(), None);
    assert!(!words.contains("COAT"));
    assert!(
        word_list::load(&outside(SHIPPED_WORDS))
            .unwrap()
            .contains("COAT")
    );
    assert!(outcome.is_ok());
    let screens = screens(&shown);
    assert!(screens[0].contains("Refused: COAT is not in the word list.\n"));
    assert!(screens[1].starts_with("Player 1 played CAT 10, for 10 points.\n"));
}

// spec: terminal-game/the-terminal-game-loads-its-ruleset-and-word-list-from-files
#[test]
fn a_damaged_compiled_list_is_reported() {
    let whole = std::fs::read(outside(SHIPPED_WORDS)).unwrap();
    let cut = work_file("a_damaged_compiled_list_is_reported.vwl");
    std::fs::write(&cut, &whole[..whole.len() / 2]).unwrap();
    let args = [
        "--ruleset".to_owned(),
        text(&outside("data/classic.json")),
        "--words".to_owned(),
        text(&cut),
    ];

    let output = program(&args, "\npass\n");
    let refusal = word_list::load(&cut).unwrap_err();

    assert!(!output.status.success());
    let message = stderr(&output);
    assert!(message.contains(&text(&cut)), "{message}");
    assert!(message.contains("the body is cut short"), "{message}");
    assert!(!message.contains("panicked"), "{message}");
    assert!(stdout(&output).is_empty());
    assert!(matches!(
        refusal,
        WordListError::Invalid {
            problem: WordListProblem::Compiled(FormatError::TruncatedBody),
            ..
        }
    ));
    assert!(refusal.to_string().contains(&text(&cut)));
}

// spec: terminal-game/the-terminal-game-loads-its-ruleset-and-word-list-from-files
#[test]
fn a_word_list_file_is_compiled_only_when_it_starts_with_the_magic() {
    let whole = std::fs::read(outside(SHIPPED_WORDS)).unwrap();
    let mut other_format = whole.clone();
    other_format[8] = 2;
    let mut text_first = b"CAT\n".to_vec();
    text_first.extend(&whole);

    assert!(matches!(Words::parse(&whole), Ok(Words::Compiled(_))));
    assert_eq!(
        Words::parse(&other_format),
        Err(WordListProblem::Compiled(FormatError::UnsupportedFormat {
            found: 2
        }))
    );
    assert_eq!(
        Words::parse(&whole[..17]),
        Err(WordListProblem::Compiled(FormatError::TruncatedBody))
    );
    assert_eq!(Words::parse(&text_first), Err(WordListProblem::NotText));
    assert_eq!(Words::parse(&[0xff, 0xfe]), Err(WordListProblem::NotText));
    assert_eq!(
        Words::parse(b"cat\ndog\n"),
        Ok(Words::Text(WordList::parse("CAT\nDOG").unwrap()))
    );
    assert_eq!(
        Words::parse(b"cat\nnot a word\n"),
        Err(WordListProblem::NotOneWord { line: 2 })
    );
}

// spec: terminal-game/the-terminal-game-loads-its-ruleset-and-word-list-from-files
#[test]
fn the_default_files_are_the_shipped_ones() {
    let output = program_with_default_files(&[], "\n");

    assert!(output.status.success());
    let shown = stdout(&output);
    assert!(shown.contains("    A  B  C  D  E  F  G  H  I  J  K  L  M  N  O\n"));
    assert!(shown.contains("Bag: 86 tiles"));
}

// spec: terminal-game/the-terminal-game-loads-its-ruleset-and-word-list-from-files
#[test]
fn another_ruleset_file_is_chosen() {
    let (outcome, shown) = launch(&small_game(&seed(1)), "\n");

    assert!(outcome.is_ok());
    assert!(shown.contains("   A  B  C  D  E  F  G\n"));
    assert!(shown.contains("\n7  =  .  .  '  .  .  =\n"));
    assert!(!shown.contains("\n8  "));
    assert!(shown.contains("Bag: 0 tiles"));
}

// spec: terminal-game/the-terminal-game-loads-its-ruleset-and-word-list-from-files
#[test]
fn a_cell_symbol_missing_from_the_legend_is_reported() {
    let file = fixture("unknown-symbol.json");
    let args = ["--ruleset".to_owned(), text(&file)];

    let output = program(&args, "");

    assert!(!output.status.success());
    let message = stderr(&output);
    assert!(message.contains(&text(&file)), "{message}");
    assert!(message.contains("'#'"), "{message}");
    assert!(message.contains("board row 3"), "{message}");
    assert!(!message.contains("panicked"), "{message}");
    assert!(stdout(&output).is_empty());
}

// spec: terminal-game/the-terminal-game-loads-its-ruleset-and-word-list-from-files
#[test]
fn every_malformed_ruleset_file_is_refused_with_its_name_and_its_problem() {
    let load = |name: &str| {
        let path = fixture(name);
        let error = ruleset_file::load(&path).unwrap_err();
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
    assert!(ruleset_file::parse(&whole).is_ok());

    for end in (0..whole.len()).filter(|end| whole.is_char_boundary(*end)) {
        let cut = &whole[..end];
        if cut.trim_end() == whole.trim_end() {
            continue;
        }

        assert!(ruleset_file::parse(cut).is_err(), "cut at {end}");
    }
    for junk in [
        "",
        "[]",
        "7",
        "{}",
        "{\"format\": \"1\"}",
        "{\"format\": -1}",
    ] {
        assert!(ruleset_file::parse(junk).is_err(), "{junk}");
    }
}

// spec: terminal-game/the-terminal-game-loads-its-ruleset-and-word-list-from-files
#[test]
fn a_word_list_is_trimmed_and_upper_cased() {
    let words = word_list::load(&fixture("small-words.txt")).unwrap();

    assert_eq!(words.len(), 14);
    for word in ["CAT", "ANT", "TO", "NO"] {
        assert!(words.contains(word), "{word}");
    }
    assert!(!words.contains("cat"));
    assert!(!words.contains(""));
    assert_eq!(
        WordList::parse(" horn \n\n\r\nFarm\r\n").unwrap(),
        WordList::parse("FARM\nHORN").unwrap()
    );
    assert!(WordList::parse("").unwrap().is_empty());
}

// spec: terminal-game/the-terminal-game-loads-its-ruleset-and-word-list-from-files
#[test]
fn a_missing_or_malformed_word_list_is_refused_with_its_name_and_its_problem() {
    let missing = fixture("no-such-words.txt");
    let malformed = fixture("bad-words.txt");

    let unreadable = word_list::load(&missing).unwrap_err();
    let invalid = word_list::load(&malformed).unwrap_err();

    assert!(matches!(unreadable, WordListError::Unreadable { .. }));
    assert!(unreadable.to_string().contains(&text(&missing)));
    assert!(matches!(
        invalid,
        WordListError::Invalid {
            problem: WordListProblem::NotOneWord { line: 3 },
            ..
        }
    ));
    assert!(invalid.to_string().contains(&text(&malformed)));
    assert!(invalid.to_string().contains("line 3"));
}

// spec: terminal-game/the-terminal-game-loads-its-ruleset-and-word-list-from-files
#[test]
fn a_missing_file_ends_the_program_with_a_failing_status() {
    let ruleset = fixture("no-such-file.json");
    let words = fixture("no-such-words.txt");
    let no_ruleset = ["--ruleset".to_owned(), text(&ruleset)];
    let no_words = [
        "--ruleset".to_owned(),
        text(&fixture("small.json")),
        "--words".to_owned(),
        text(&words),
    ];

    for (args, file) in [(&no_ruleset[..], &ruleset), (&no_words[..], &words)] {
        let output = program(args, "\npass\n");

        assert!(!output.status.success());
        let message = stderr(&output);
        assert!(message.contains(&text(file)), "{message}");
        assert!(message.contains("cannot read"), "{message}");
        assert!(!message.contains("panicked"), "{message}");
    }
}

// spec: terminal-game/players-take-turns-at-one-terminal
#[test]
fn a_placement_is_typed_and_scored() {
    let seed = seed_where(&classic(), 2, |game| holds(game, 0, "HORN"));
    let typed = script(&[&["place F8 across HORN"], &[]]);

    let (outcome, shown) = launch(&classic_game(&seed), &typed);

    assert!(outcome.is_ok());
    let screens = screens(&shown);
    assert!(!screens[0].contains(HORN_ROW));
    assert!(screens[0].contains("Scores:   Player 1: 0   Player 2: 0"));
    assert!(screens[0].contains("Bag: 86 tiles"));
    assert!(screens[0].contains("Player 1's rack: "));
    assert!(screens[1].starts_with("Player 1 played HORN 14, for 14 points.\n"));
    assert!(screens[1].contains("Player 2: press Enter\n"));
    assert!(screens[1].contains(HORN_ROW));
    assert!(screens[1].contains("Scores:   Player 1: 14   Player 2: 0"));
    assert!(screens[1].contains("Bag: 82 tiles"));
    assert!(screens[1].contains("Player 2's rack: "));
}

// spec: terminal-game/players-take-turns-at-one-terminal
#[test]
fn a_refused_move_is_explained() {
    let seed = seed_where(&classic(), 2, |game| holds(game, 0, "HORN"));
    let typed = script(&[&["place F8 across NORH", "place F8 across HORN"]]);

    let (outcome, shown) = launch(&classic_game(&seed), &typed);

    assert!(outcome.is_ok());
    let screens = screens(&shown);
    assert!(screens[0].contains("> Refused: NORH is not in the word list.\n> "));
    assert_eq!(screens.len(), 2);
    assert!(screens[1].starts_with("Player 1 played HORN 14, for 14 points.\n"));
}

// spec: terminal-game/players-take-turns-at-one-terminal
#[test]
fn every_kind_of_refusal_asks_the_same_person_again() {
    let typed = script(&[&[
        "",
        "dance",
        "place",
        "place Z99 across CAT",
        "place C4 sideways CAT",
        "place C4 across C4T",
        "exchange",
        "exchange A!",
        "pass now",
        "place A1 across CAT",
        "place D4 across C",
        "place C4 across CAN",
        "place F4 across CAT",
        "exchange C",
        "place C4 across CAT",
    ]]);

    let (outcome, shown) = launch(&small_game(&small_seed()), &typed);

    assert!(outcome.is_ok());
    let screens = screens(&shown);
    for reason in [
        "Not understood: nothing was typed; type a command, or help.",
        "Not understood: \"dance\" is not a command; type help.",
        "Not understood: place needs a cell, a direction and a word, as in: place F8 across HORN.",
        "Refused: cell Z99 is not on the board.",
        "Not understood: \"sideways\" is not a direction; type across or down.",
        "Not understood: a word holds letters only, and '4' is not one.",
        "Not understood: exchange needs the tiles to swap, as in: exchange AE?.",
        "Not understood: '!' is not a tile; type letters, and ? for a blank.",
        "Not understood: pass takes nothing after it.",
        "Refused: the first placement must cover D4.",
        "Refused: the first placement needs at least two tiles.",
        "Refused: your rack does not hold N that often.",
        "Refused: cell H4 is not on the board.",
        "Refused: the bag holds 0 tiles, and an exchange needs 4.",
    ] {
        assert!(screens[0].contains(reason), "{reason}\n{}", screens[0]);
    }
    assert_eq!(screens.len(), 2);
    assert!(screens[1].starts_with("Player 1 played CAT 10, for 10 points.\n"));
}

// spec: terminal-game/players-take-turns-at-one-terminal
#[test]
fn a_blank_is_typed_with_its_letter() {
    let typed = script(&[&["place C4 across CAT"], &["place D4 down AnT"], &[]]);
    let mut shown = Vec::new();

    let game = table::play(
        small(),
        2,
        small_seed(),
        &word_list::load(&fixture("small-words.txt")).unwrap(),
        None,
        Cursor::new(typed.as_bytes()),
        &mut shown,
    )
    .unwrap();

    assert_eq!(
        game.board().get(Cell::from_name("D5").unwrap()),
        Some(PlacedTile::Blank('N'))
    );
    assert_eq!(rack_text(&game, 1), "AN");
    assert_eq!(game.scores(), [10, 2]);
    let shown = String::from_utf8(shown).unwrap();
    let screens = screens(&shown);
    assert!(screens[2].starts_with("Player 2 played ANT 2, for 2 points.\n"));
    assert!(screens[2].contains("\n5  .  .  \"  n  \"  .  .\n"));
    assert!(screens[2].contains("\n6  .  -  .  T  .  -  .\n"));
}

// spec: terminal-game/players-take-turns-at-one-terminal
#[test]
fn a_word_through_a_tile_on_the_board_is_typed_whole() {
    let typed = script(&[
        &["place C4 across CAT"],
        &["place D4 down ONT", "place D4 down ANT"],
    ]);

    let (outcome, shown) = launch(&small_game(&small_seed()), &typed);

    assert!(outcome.is_ok());
    let screens = screens(&shown);
    assert!(screens[1].contains("Refused: D4 already holds A, not O.\n"));
    assert!(screens[2].starts_with("Player 2 played ANT 3, for 3 points.\n"));
}

// spec: terminal-game/players-take-turns-at-one-terminal
#[test]
fn a_typed_word_becomes_only_its_new_tiles() {
    let ruleset = small();
    let mut board = Board::empty(&ruleset);
    let d4 = Cell::from_name("D4").unwrap();
    board
        .put(
            &ruleset,
            Placement {
                cell: d4,
                tile: PlacedTile::Letter('A'),
            },
        )
        .unwrap();

    let placements = placements_for(&board, d4, false, "anT").unwrap();

    assert_eq!(
        placements,
        [
            Placement {
                cell: Cell::from_name("D5").unwrap(),
                tile: PlacedTile::Blank('N')
            },
            Placement {
                cell: Cell::from_name("D6").unwrap(),
                tile: PlacedTile::Letter('T')
            },
        ]
    );
    assert_eq!(
        placements_for(&board, d4, true, "TO"),
        Err(LayoutError::Disagrees {
            cell: d4,
            on_board: 'A',
            typed: 'T'
        })
    );
    assert_eq!(placements_for(&board, d4, true, "A"), Ok(Vec::new()));
}

// spec: terminal-game/players-take-turns-at-one-terminal
#[test]
fn tiles_are_exchanged_and_a_turn_is_passed() {
    let seed = seed_where(&classic(), 2, |game| {
        holds(game, 0, "?") && !holds(game, 0, "Q")
    });
    let typed = script(&[&["exchange Q", "x ?"], &["PASS"], &[]]);

    let (outcome, shown) = launch(&classic_game(&seed), &typed);

    assert!(outcome.is_ok());
    let screens = screens(&shown);
    assert!(screens[0].contains("Refused: your rack does not hold Q that often.\n"));
    assert!(screens[1].starts_with("Player 1 exchanged 1 tile.\nPlayer 2: press Enter\n"));
    assert!(screens[1].contains("Bag: 86 tiles"));
    assert!(screens[2].starts_with("Player 2 passed.\nPlayer 1: press Enter\n"));
    assert!(screens[2].contains("Scores:   Player 1: 0   Player 2: 0"));
}

// spec: terminal-game/players-take-turns-at-one-terminal
#[test]
fn the_rack_is_hidden_between_turns() {
    let seed = seed_where(&classic(), 2, |game| holds(game, 0, "HORN"));
    let args = classic_game(&seed);

    let (_, before_enter) = launch(&args, &script(&[&["place F8 across HORN"]]));
    let (_, after_enter) = launch(&args, &script(&[&["place F8 across HORN"], &[]]));

    let (_, last_screen) = before_enter.rsplit_once(CLEAR_SCREEN).unwrap();
    assert!(last_screen.starts_with("Player 1 played HORN 14, for 14 points.\n"));
    assert!(last_screen.contains("Player 2: press Enter\n"));
    assert!(!last_screen.contains("rack"));
    assert_eq!(before_enter.matches("Player 2's rack").count(), 0);
    assert_eq!(after_enter.matches("Player 2's rack").count(), 1);
    assert_eq!(after_enter.matches("Player 1's rack").count(), 1);
    assert!(screens(&after_enter)[0].contains("Player 1's rack"));
    assert!(!screens(&after_enter)[1].contains("Player 1's rack"));
}

// spec: terminal-game/players-take-turns-at-one-terminal
#[test]
fn a_whole_game_runs_from_a_script() {
    let seed = small_seed();
    let typed = script(&[
        &["place C4 across CAT"],
        &["place D4 down ANT"],
        &["place E4 down TO"],
    ]);

    let output = program(&small_game(&seed), &typed);

    assert!(output.status.success());
    assert!(stderr(&output).is_empty());
    let shown = stdout(&output);
    let screens = screens(&shown);
    assert_eq!(screens.len(), 4);
    assert!(screens[0].contains("Player 1's rack: "));
    assert!(screens[1].starts_with("Player 1 played CAT 10, for 10 points.\n"));
    assert!(screens[2].starts_with("Player 2 played ANT 3, for 3 points.\n"));
    assert!(screens[3].starts_with("Player 1 played NO 4, TO 4, for 8 points.\n"));
    assert!(screens[3].contains("The game is over: Player 1 went out.\n"));
    assert!(screens[3].contains("\n4  '  .  C  A  T  .  '\n"));
    assert!(screens[3].contains("\n5  .  .  \"  N  O  .  .\n"));
    assert!(
        screens[3].contains("Final scores, unplayed tiles counted:   Player 1: 19   Player 2: 2\n")
    );
    assert!(screens[3].contains("Winner: Player 1\n"));
    assert!(screens[3].ends_with(&format!("Seed: {}\n", seed_hex(&seed))));
}

// spec: terminal-game/players-take-turns-at-one-terminal
#[test]
fn a_game_ends_when_everyone_passes_twice_in_a_row() {
    let seed = seed(3);
    let mut args = classic_game(&seed);
    args.extend(["--players".to_owned(), "3".to_owned()]);
    let typed = passes(6);

    let (outcome, shown) = launch(&args, &typed);

    assert!(outcome.is_ok());
    let screens = screens(&shown);
    assert_eq!(screens.len(), 7);
    assert!(screens[0].contains("Scores:   Player 1: 0   Player 2: 0   Player 3: 0\n"));
    assert!(screens[2].contains("Player 3's rack: "));
    assert!(screens[6].starts_with("Player 3 passed.\n"));
    assert!(screens[6].contains("The game is over: every player passed twice in a row.\n"));
    assert!(screens[6].contains("Final scores, unplayed tiles counted:   Player 1: -"));
    assert!(screens[6].contains("Winner: Player ") || screens[6].contains("Shared win: Player "));
    assert!(screens[6].ends_with(&format!("Seed: {}\n", seed_hex(&seed))));
}

// spec: terminal-game/players-take-turns-at-one-terminal
#[test]
fn a_shared_win_names_everyone_who_shares_it() {
    let ruleset = classic();
    let seed = seed_where(&ruleset, 2, |game| {
        let points = |player: usize| -> u32 {
            game.rack(player)
                .unwrap()
                .iter()
                .map(|tile| ruleset.tile_points(*tile))
                .sum()
        };
        points(0) == points(1)
    });

    let (outcome, shown) = launch(&classic_game(&seed), &passes(4));

    assert!(outcome.is_ok());
    assert!(shown.contains("Shared win: Player 1 and Player 2\n"));
}

// spec: terminal-game/players-take-turns-at-one-terminal
#[test]
fn help_shows_the_commands_and_asks_again() {
    let typed = script(&[&["HELP", "pass"]]);

    let (outcome, shown) = launch(&small_game(&small_seed()), &typed);

    assert!(outcome.is_ok());
    let screens = screens(&shown);
    assert!(screens[0].contains(command::HELP));
    assert!(screens[1].starts_with("Player 1 passed.\n"));
    for word in [
        "place", "exchange", "pass", "help", "across", "down", "blank",
    ] {
        assert!(command::HELP.contains(word), "{word}");
    }
    assert!(command::HELP.contains("p for place, x for exchange"));
}

// spec: terminal-game/players-take-turns-at-one-terminal
#[test]
fn typed_lines_are_understood_as_commands() {
    let f8 = Cell::from_name("F8").unwrap();
    let place = |across: bool, word: &str| Command::Place {
        start: f8,
        across,
        word: word.to_owned(),
    };

    assert_eq!(
        command::parse("place F8 across HORN"),
        Ok(place(true, "HORN"))
    );
    assert_eq!(
        command::parse("  PLACE f8 DOWN HoRN  "),
        Ok(place(false, "HoRN"))
    );
    assert_eq!(command::parse("p F8 a HORN"), Ok(place(true, "HORN")));
    assert_eq!(command::parse("P F8 d horn"), Ok(place(false, "horn")));
    assert_eq!(
        command::parse("exchange ae?"),
        Ok(Command::Exchange(vec![
            Tile::Letter('A'),
            Tile::Letter('E'),
            Tile::Blank
        ]))
    );
    assert_eq!(
        command::parse("X Q ?"),
        Ok(Command::Exchange(vec![Tile::Letter('Q'), Tile::Blank]))
    );
    assert_eq!(command::parse("pass"), Ok(Command::Pass));
    assert_eq!(command::parse("Pass"), Ok(Command::Pass));
    assert_eq!(command::parse("help"), Ok(Command::Help));
    assert_eq!(command::parse("   "), Err(CommandError::Empty));
    assert_eq!(
        command::parse("place F8 across"),
        Err(CommandError::PlaceUsage)
    );
    assert_eq!(
        command::parse("place F8 across HORN now"),
        Err(CommandError::PlaceUsage)
    );
    assert_eq!(
        command::parse("place 8F across HORN"),
        Err(CommandError::BadCell {
            name: "8F".to_owned()
        })
    );
    assert_eq!(
        command::parse("place F8 up HORN"),
        Err(CommandError::BadDirection {
            direction: "up".to_owned()
        })
    );
    assert_eq!(
        command::parse("place F8 across HO?N"),
        Err(CommandError::BadLetter { symbol: '?' })
    );
    assert_eq!(command::parse("exchange"), Err(CommandError::ExchangeUsage));
    assert_eq!(
        command::parse("exchange A1"),
        Err(CommandError::BadTile { symbol: '1' })
    );
    assert_eq!(
        command::parse("help me"),
        Err(CommandError::Extra {
            keyword: "help".to_owned()
        })
    );
    assert_eq!(
        command::parse("resign"),
        Err(CommandError::Unknown {
            keyword: "resign".to_owned()
        })
    );
}

// spec: terminal-game/players-take-turns-at-one-terminal
#[test]
fn the_end_of_input_ends_the_program_without_a_failure() {
    let args = small_game(&small_seed());

    for typed in [
        "",
        "\n",
        "\nplace C4 across CAT\n",
        "\npass",
        "\n\u{0}\u{ff}pass",
    ] {
        let (outcome, shown) = launch(&args, typed);

        assert!(outcome.is_ok(), "{typed:?}");
        assert!(shown.ends_with("The input ended before the game did. Goodbye.\n"));
        assert!(!shown.contains("Seed"));
    }
    let output = program(&args, "\nplace C4 across CAT\n");
    assert!(output.status.success());
    assert!(stderr(&output).is_empty());

    let not_text = [b'\n', 0xff, 0xfe, b'\n', b'p', b'a', b's', b's', b'\n'];
    let mut shown = Vec::new();
    let outcome = run(&args, Cursor::new(&not_text[..]), &mut shown);
    assert!(outcome.is_ok());
    assert!(
        String::from_utf8(shown)
            .unwrap()
            .contains("Player 1 passed.")
    );
}

// spec: terminal-game/players-take-turns-at-one-terminal
#[test]
fn the_options_choose_the_files_the_people_and_the_seed() {
    let parse = |args: &[&str]| vyrds_cli::launch::parse(args.iter().copied());

    assert_eq!(parse(&[]), Ok(Invocation::Play(Options::default())));
    assert_eq!(
        Options::default(),
        Options {
            seed: None,
            ruleset: PathBuf::from("data/classic.json"),
            words: PathBuf::from("data/words/vyrds-words-1.vwl"),
            players: 2,
        }
    );
    let hex = "000102030405060708090a0b0c0d0e0f101112131415161718191A1B1C1D1E1F";
    let mut bytes = [0u8; 32];
    for (byte, value) in bytes.iter_mut().zip(0u8..) {
        *byte = value;
    }
    assert_eq!(
        parse(&[
            "--players",
            "4",
            "--seed",
            hex,
            "--ruleset",
            "a.json",
            "--words",
            "w.txt"
        ]),
        Ok(Invocation::Play(Options {
            seed: Some(Seed(bytes)),
            ruleset: PathBuf::from("a.json"),
            words: PathBuf::from("w.txt"),
            players: 4,
        }))
    );
    assert_eq!(parse(&["--players", "3", "--help"]), Ok(Invocation::Help));
    assert_eq!(
        parse(&["--fast"]),
        Err(OptionsError::UnknownOption {
            option: "--fast".to_owned()
        })
    );
    assert_eq!(
        parse(&["--words"]),
        Err(OptionsError::MissingValue { option: "--words" })
    );
    for players in ["1", "5", "two", ""] {
        assert_eq!(
            parse(&["--players", players]),
            Err(OptionsError::BadPlayers {
                value: players.to_owned()
            })
        );
    }
    for seed in [
        "",
        "00",
        &hex[1..],
        &format!("{hex}00"),
        &hex.replace('f', "g"),
        &format!("+{}", &hex[1..]),
    ] {
        assert_eq!(
            parse(&["--seed", seed]),
            Err(OptionsError::BadSeed),
            "{seed}"
        );
    }
}

// spec: terminal-game/players-take-turns-at-one-terminal
#[test]
fn a_bad_option_ends_the_program_with_a_failing_status() {
    let unknown = program(&["--fast".to_owned()], "");
    let help = program(&["--help".to_owned()], "");
    let (in_process, shown) = launch(&["--players".to_owned(), "9".to_owned()], "");

    assert!(!unknown.status.success());
    assert!(stderr(&unknown).contains("--fast is not an option; try --help"));
    assert!(stdout(&unknown).is_empty());
    assert!(help.status.success());
    assert_eq!(stdout(&help), USAGE);
    assert!(matches!(
        in_process,
        Err(LaunchError::Options(OptionsError::BadPlayers { .. }))
    ));
    assert!(shown.is_empty());
    for option in ["--players", "--ruleset", "--words", "--seed", "--help"] {
        assert!(USAGE.contains(option), "{option}");
    }
}

// spec: terminal-game/the-seed-of-a-terminal-game-is-chosen-or-random
#[test]
fn a_chosen_seed_repeats_a_game() {
    let typed = script(&[&["exchange ?"], &["pass"], &["pass"], &["pass"], &["pass"]]);
    let ruleset = classic();
    let first_seed = seed_where(&ruleset, 2, |game| holds(game, 0, "?"));
    let first_rack = support::game(&first_seed).rack(0).unwrap().to_vec();
    let other_seed = seed_where(&ruleset, 2, |game| {
        holds(game, 0, "?") && game.rack(0).unwrap() != first_rack
    });

    let (first_outcome, first) = launch(&classic_game(&first_seed), &typed);
    let (again_outcome, again) = launch(&classic_game(&first_seed), &typed);
    let (_, other) = launch(&classic_game(&other_seed), &typed);

    assert!(first_outcome.is_ok());
    assert!(again_outcome.is_ok());
    assert!(first.contains("The game is over"));
    assert_eq!(first, again);
    assert_ne!(first, other);
}

// spec: terminal-game/the-seed-of-a-terminal-game-is-chosen-or-random
#[test]
fn the_seed_is_shown_at_the_end() {
    let files = [
        "--ruleset".to_owned(),
        text(&outside("data/classic.json")),
        "--words".to_owned(),
        text(&outside("data/test-words.txt")),
    ];
    let typed = passes(4);

    let (outcome, shown) = launch(&files, &typed);
    let (_, another) = launch(&files, &typed);

    assert!(outcome.is_ok());
    let (_, seed) = shown.trim_end().rsplit_once("\nSeed: ").unwrap();
    assert_eq!(seed.len(), 64);
    assert!(seed.chars().all(|digit| digit.is_ascii_hexdigit()));
    assert_ne!(shown, another, "two games without --seed share a seed");

    let mut replay = files.to_vec();
    replay.extend(["--seed".to_owned(), seed.to_owned()]);
    let (_, replayed) = launch(&replay, &typed);
    assert_eq!(replayed, shown);
}

// spec: terminal-game/the-seed-of-a-terminal-game-is-chosen-or-random
#[test]
fn the_seed_is_not_shown_before_the_end() {
    let seed = small_seed();
    let hex = seed_hex(&seed);
    let whole = script(&[
        &["place C4 across CAT"],
        &["place D4 down ANT"],
        &["place E4 down TO"],
    ]);
    let cut_short = script(&[
        &["place C4 across CAT"],
        &["help", "place D4 down ANT"],
        &[],
    ]);

    let (_, finished) = launch(&small_game(&seed), &whole);
    let (_, unfinished) = launch(&small_game(&seed), &cut_short);

    assert_eq!(finished.matches(&hex).count(), 1);
    assert!(finished.find(&hex).unwrap() > finished.find("The game is over").unwrap());
    assert!(!unfinished.contains(&hex));
    assert!(!unfinished.to_lowercase().contains("seed"));
}

// spec: terminal-game/the-terminal-game-names-the-word-list-it-used
#[test]
fn a_compiled_list_is_named_at_the_end() {
    let seed = seed(3);
    let hash = shipped_words_hash();
    let named = format!("Word list: version 1, sha256 {hash}\n");

    let (outcome, shown) = launch(&real_game(&seed), &passes(4));
    let by_default =
        program_with_default_files(&["--seed".to_owned(), seed_hex(&seed)], &passes(4));

    assert!(outcome.is_ok());
    let screens = screens(&shown);
    let last = screens[4];
    assert!(last.contains("The game is over"));
    assert_eq!(last.matches(&named).count(), 1, "{last}");
    assert!(last.ends_with(&format!("{named}Seed: {}\n", seed_hex(&seed))));
    assert_eq!(shown.matches("Word list").count(), 1);
    assert!(by_default.status.success());
    assert_eq!(stdout(&by_default), shown);
}

// spec: terminal-game/the-terminal-game-names-the-word-list-it-used
#[test]
fn a_plain_text_list_has_no_version() {
    let seed = small_seed();
    let typed = script(&[
        &["place C4 across CAT"],
        &["place D4 down ANT"],
        &["place E4 down TO"],
    ]);

    let (outcome, shown) = launch(&small_game(&seed), &typed);
    let (_, with_the_tiny_list) = launch(&classic_game(&seed), &passes(4));

    assert!(outcome.is_ok());
    let screens = screens(&shown);
    let named = "Word list: a plain text list, which has no version\n";
    assert!(screens[3].contains("The game is over"));
    assert!(screens[3].ends_with(&format!("{named}Seed: {}\n", seed_hex(&seed))));
    assert_eq!(shown.matches("Word list").count(), 1);
    assert!(!shown.contains("sha256"));
    assert!(with_the_tiny_list.contains(named));
}

// spec: terminal-game/the-terminal-game-names-the-word-list-it-used
#[test]
fn the_word_list_is_not_named_before_the_end() {
    let typed = script(&[
        &["place C4 across CAT"],
        &["help", "place D4 down ANT"],
        &[],
    ]);

    let (_, plain_text) = launch(&small_game(&small_seed()), &typed);
    let (_, compiled) = launch(&real_game(&seed(3)), &passes(3));

    for unfinished in [plain_text, compiled] {
        assert!(unfinished.ends_with("The input ended before the game did. Goodbye.\n"));
        assert!(!unfinished.contains("Word list"));
        assert!(!unfinished.contains("sha256"));
        assert!(!unfinished.contains(&shipped_words_hash()));
    }
}
