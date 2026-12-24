mod support;

use std::fs;
use std::path::PathBuf;

use support::{build_args, program, read, refusal, run, source, words, work_folder, write_sources};
use vyrds_lexicon::{WordError, WordList};
use vyrds_wordtool::BuildError;
use vyrds_wordtool::build::{
    self, BuildOptions, Invocation, OptionsError, USAGE, hash_file_line, hash_file_path,
};
use vyrds_wordtool::sources::{SourceError, SourceProblem, Words};

fn refused(file: &str, line: usize, problem: SourceProblem) -> SourceError {
    SourceError {
        file: file.to_owned(),
        line,
        problem,
    }
}

// spec: word-list/the-word-list-is-built-from-a-base-list-additions-and-removals
#[test]
fn quotes_and_case_are_removed() {
    assert_eq!(words("\"aa\"\n\"Zebra\"\n", "", ""), ["AA", "ZEBRA"]);
    assert_eq!(
        words("dog\r\n  \"Cat\"  \r\nEMU\n\"ant\"", "", ""),
        ["ANT", "CAT", "DOG", "EMU"]
    );
}

// spec: word-list/the-word-list-is-built-from-a-base-list-additions-and-removals
#[test]
fn the_list_is_sorted_and_holds_each_word_once() {
    let built = read(
        "\"dog\"\n\"cat\"\n\"DOG\"\n\"emu\"\n\"ant\"\n",
        "zen\nbee\n",
        "emu\n",
    )
    .unwrap();

    assert_eq!(
        built,
        Words {
            words: ["ANT", "BEE", "CAT", "DOG", "ZEN"]
                .map(str::to_owned)
                .to_vec(),
            dropped: 0
        }
    );
    assert_eq!(read("", "", "").unwrap().words, Vec::<String>::new());
}

// spec: word-list/the-word-list-is-built-from-a-base-list-additions-and-removals
#[test]
fn a_word_that_cannot_be_played_is_dropped() {
    let sixteen = "abcdefghijklmnop";
    let fifteen = &sixteen[..15];
    let base = format!("\"a\"\n\"{sixteen}\"\n\"at\"\n\"{fifteen}\"\n");

    let built = read(&base, "", "").unwrap();

    assert_eq!(built.words, ["ABCDEFGHIJKLMNO", "AT"]);
    assert_eq!(built.dropped, 2);
}

// spec: word-list/the-word-list-is-built-from-a-base-list-additions-and-removals
#[test]
fn a_removal_takes_a_word_out() {
    assert_eq!(words("\"cat\"\n\"dog\"\n", "", "dog\n"), ["CAT"]);
    assert_eq!(words("\"cat\"\n\"dog\"\n", "", "  DOG  \nCat"), [""; 0]);
}

// spec: word-list/the-word-list-is-built-from-a-base-list-additions-and-removals
#[test]
fn comments_and_empty_lines_are_skipped() {
    let additions = "# Words Vyrds adds.\n\nzen\n   \n  # ok\n";
    let removals = "# Words Vyrds takes out.\n\n#dog\n";

    assert_eq!(
        words("\"cat\"\n\"dog\"\n", additions, removals),
        ["CAT", "DOG", "ZEN"]
    );
}

// spec: word-list/the-word-list-is-built-from-a-base-list-additions-and-removals
#[test]
fn a_line_that_is_not_a_word_stops_the_build() {
    let reason = refusal("\"can\"\n\"cannot\"\n\"can't\"\n\"cat\"\n", "", "");

    assert_eq!(
        reason,
        refused(
            "base.txt",
            3,
            SourceProblem::NotAWord {
                text: "can't".to_owned()
            }
        )
    );
    let message = reason.to_string();
    assert!(message.contains("base.txt"), "{message}");
    assert!(message.contains("line 3"), "{message}");

    for line in [
        "",
        "   ",
        "\"\"",
        "\"cat",
        "cat\"",
        "\"\"cat\"\"",
        "two words",
        "c4t",
        "# a comment",
        "été",
        "cat,dog",
    ] {
        let base = format!("\"ant\"\n{line}\n\"bee\"\n");
        let reason = refusal(&base, "", "");
        assert_eq!(reason.file, "base.txt", "{line:?}");
        assert_eq!(reason.line, 2, "{line:?}");
        assert!(
            matches!(reason.problem, SourceProblem::NotAWord { .. }),
            "{line:?}"
        );
    }
    for line in ["two words", "z3n", "\"zen\"", "zen # new", "zen,vax"] {
        let own = format!("# words\n\n{line}\n");
        assert_eq!(
            refusal("\"cat\"\n", &own, ""),
            refused(
                "additions.txt",
                3,
                SourceProblem::NotAWord {
                    text: line.to_owned()
                }
            )
        );
        assert_eq!(
            refusal("\"cat\"\n", "", &own),
            refused(
                "removals.txt",
                3,
                SourceProblem::NotAWord {
                    text: line.to_owned()
                }
            )
        );
    }
}

// spec: word-list/the-word-list-is-built-from-a-base-list-additions-and-removals
#[test]
fn an_addition_the_base_list_already_has_is_refused() {
    let reason = refusal("\"ant\"\n\"cat\"\n", "# new words\nzen\nCat\n", "");

    assert_eq!(
        reason,
        refused(
            "additions.txt",
            3,
            SourceProblem::AdditionInBase {
                word: "CAT".to_owned()
            }
        )
    );
    let message = reason.to_string();
    assert!(message.contains("additions.txt"), "{message}");
    assert!(message.contains("line 3"), "{message}");
    assert!(message.contains("CAT"), "{message}");
}

// spec: word-list/the-word-list-is-built-from-a-base-list-additions-and-removals
#[test]
fn an_addition_of_the_wrong_length_is_refused() {
    let sixteen = "abcdefghijklmnop";

    assert_eq!(
        refusal("\"cat\"\n", "zen\nq\n", ""),
        refused(
            "additions.txt",
            2,
            SourceProblem::AdditionLength {
                word: "Q".to_owned(),
                letters: 1
            }
        )
    );
    let reason = refusal("\"cat\"\n", sixteen, "");
    assert_eq!(
        reason,
        refused(
            "additions.txt",
            1,
            SourceProblem::AdditionLength {
                word: sixteen.to_uppercase(),
                letters: 16
            }
        )
    );
    let message = reason.to_string();
    assert!(message.contains("additions.txt: line 1"), "{message}");
    assert!(message.contains("16 letters"), "{message}");
    assert_eq!(
        words("\"cat\"\n", &sixteen[..15], ""),
        ["ABCDEFGHIJKLMNO", "CAT"]
    );
    assert_eq!(
        refusal(&format!("\"{sixteen}\"\n"), sixteen, "").problem,
        SourceProblem::AdditionLength {
            word: sixteen.to_uppercase(),
            letters: 16
        }
    );
}

// spec: word-list/the-word-list-is-built-from-a-base-list-additions-and-removals
#[test]
fn a_removal_of_an_unknown_word_is_refused() {
    let reason = refusal("\"cat\"\n\"dog\"\n", "zen\n", "# gone\n\ndog\ncow\n");

    assert_eq!(
        reason,
        refused(
            "removals.txt",
            4,
            SourceProblem::RemovalUnknown {
                word: "COW".to_owned()
            }
        )
    );
    let message = reason.to_string();
    assert!(message.contains("removals.txt"), "{message}");
    assert!(message.contains("line 4"), "{message}");
    assert!(message.contains("COW"), "{message}");
    assert_eq!(
        refusal("\"a\"\n\"cat\"\n", "", "a\n").problem,
        SourceProblem::RemovalUnknown {
            word: "A".to_owned()
        }
    );
}

// spec: word-list/the-word-list-is-built-from-a-base-list-additions-and-removals
#[test]
fn a_word_in_both_vyrds_files_is_refused() {
    let reason = refusal("\"cat\"\n", "ok\nzen\n", "cat\nZEN\n");

    assert_eq!(
        reason,
        refused(
            "removals.txt",
            2,
            SourceProblem::InBothFiles {
                word: "ZEN".to_owned()
            }
        )
    );
    let message = reason.to_string();
    assert!(message.contains("removals.txt: line 2"), "{message}");
    assert!(message.contains("ZEN"), "{message}");
}

// spec: word-list/the-word-list-is-built-from-a-base-list-additions-and-removals
#[test]
fn a_repeated_line_is_refused() {
    let in_additions = refusal("\"cat\"\n", "zen\n# again\nok\nZen\n", "");
    let in_removals = refusal("\"cat\"\n\"dog\"\n", "", "dog\ncat\n\ndog\n");

    assert_eq!(
        in_additions,
        refused(
            "additions.txt",
            4,
            SourceProblem::Repeated {
                word: "ZEN".to_owned(),
                first_line: 1
            }
        )
    );
    assert_eq!(
        in_removals,
        refused(
            "removals.txt",
            4,
            SourceProblem::Repeated {
                word: "DOG".to_owned(),
                first_line: 1
            }
        )
    );
    let message = in_removals.to_string();
    assert!(message.contains("removals.txt: line 4"), "{message}");
    assert!(message.contains("DOG is already on line 1"), "{message}");
}

// spec: word-list/the-compiled-word-list-is-one-compact-file
#[test]
fn the_same_sources_give_the_same_bytes() {
    let compile = |version: u32| {
        build::compile(
            version,
            source("base.txt", "\"dog\"\n\"cat\"\n\"a\"\n\"emu\"\n"),
            source("additions.txt", "zen\n"),
            source("removals.txt", "emu\n"),
        )
        .unwrap()
    };

    let first = compile(4);
    let again = compile(4);

    assert_eq!(first.list.to_bytes(), again.list.to_bytes());
    assert_eq!(first, again);
    assert_eq!(first.dropped, 1);
    assert_eq!(first.list.version(), 4);
    assert_eq!(
        first.list.words().collect::<Vec<_>>(),
        ["CAT", "DOG", "ZEN"]
    );
    assert_eq!(
        first.list,
        WordList::from_words(4, ["CAT", "DOG", "ZEN"]).unwrap()
    );
    assert_ne!(first.list.to_bytes(), compile(5).list.to_bytes());
}

// spec: word-list/the-compiled-word-list-is-one-compact-file
#[test]
fn the_build_command_writes_the_same_files_every_time() {
    let folder = work_folder("the_build_command_writes_the_same_files_every_time");
    write_sources(
        &folder,
        "\"dog\"\n\"cat\"\n\"a\"\n\"emu\"\n",
        "# added\nzen\n",
        "# removed\nemu\n",
    );
    let out = folder.join("out.vwl");
    let hash_file = folder.join("out.vwl.sha256");

    let (outcome, printed) = run(&build_args(&folder, "4"));
    let first = fs::read(&out).unwrap();
    let first_hash_file = fs::read_to_string(&hash_file).unwrap();
    let (again_outcome, printed_again) = run(&build_args(&folder, "4"));

    assert!(outcome.is_ok(), "{outcome:?}");
    assert!(again_outcome.is_ok(), "{again_outcome:?}");
    assert_eq!(fs::read(&out).unwrap(), first);
    assert_eq!(fs::read_to_string(&hash_file).unwrap(), first_hash_file);
    assert_eq!(printed_again, printed);
    let list = WordList::from_bytes(&first).unwrap();
    assert_eq!(
        list,
        WordList::from_words(4, ["CAT", "DOG", "ZEN"]).unwrap()
    );
    assert_eq!(
        printed,
        format!(
            "words: 3\ndropped: 1\nbytes: {}\nidentity: {}\n",
            first.len(),
            list.id()
        )
    );
}

// spec: word-list/a-word-list-has-an-identity
#[test]
fn the_build_command_writes_a_hash_file_beside_the_list() {
    let folder = work_folder("the_build_command_writes_a_hash_file_beside_the_list");
    write_sources(&folder, "\"dog\"\n\"cat\"\n", "", "");
    let out = folder.join("out.vwl");

    let (outcome, _) = run(&build_args(&folder, "12"));

    assert!(outcome.is_ok(), "{outcome:?}");
    let bytes = fs::read(&out).unwrap();
    let hash_file = fs::read_to_string(folder.join("out.vwl.sha256")).unwrap();
    let hex = support::sha256_hex(&bytes);
    assert_eq!(hash_file, format!("{hex}  out.vwl\n"));
    let id = WordList::from_bytes(&bytes).unwrap().id();
    assert_eq!(id.version, 12);
    assert_eq!(id.hash_hex(), hex);
    assert_eq!(hash_file_line(&id, "out.vwl"), hash_file);
    assert_eq!(hash_file_path(&out), folder.join("out.vwl.sha256"));
}

// spec: word-list/the-word-list-is-built-from-a-base-list-additions-and-removals
#[test]
fn a_failed_build_names_the_file_and_the_line_and_writes_nothing() {
    let folder = work_folder("a_failed_build_names_the_file_and_the_line_and_writes_nothing");
    write_sources(&folder, "\"can\"\n\"cannot\"\n\"can't\"\n", "", "");
    let args = build_args(&folder, "1");

    let output = program(&args);
    let (in_process, printed) = run(&args);

    assert!(!output.status.success());
    let message = String::from_utf8(output.stderr).unwrap();
    assert!(
        message.contains(&support::text(&folder.join("base.txt"))),
        "{message}"
    );
    assert!(message.contains("line 3"), "{message}");
    assert!(!message.contains("panicked"), "{message}");
    assert!(output.stdout.is_empty());
    assert!(matches!(
        in_process,
        Err(BuildError::Source(SourceError { line: 3, .. }))
    ));
    assert!(printed.is_empty());
    assert!(!folder.join("out.vwl").exists());
    assert!(!folder.join("out.vwl.sha256").exists());
}

// spec: word-list/the-word-list-is-built-from-a-base-list-additions-and-removals
#[test]
fn a_missing_source_file_is_named() {
    let folder = work_folder("a_missing_source_file_is_named");
    fs::write(folder.join("base.txt"), "\"cat\"\n").unwrap();
    fs::write(folder.join("additions.txt"), "").unwrap();

    let (outcome, _) = run(&build_args(&folder, "1"));

    let reason = outcome.unwrap_err();
    assert!(matches!(reason, BuildError::Unreadable { .. }), "{reason}");
    let message = reason.to_string();
    assert!(
        message.contains(&support::text(&folder.join("removals.txt"))),
        "{message}"
    );
    assert!(message.contains("cannot read"), "{message}");
    assert!(!folder.join("out.vwl").exists());
}

// spec: word-list/the-word-list-is-built-from-a-base-list-additions-and-removals
#[test]
fn the_options_name_the_three_sources_the_version_and_the_output() {
    let parse = |args: &[&str]| build::parse(args.iter().copied());
    let whole = [
        "build",
        "--base",
        "b.txt",
        "--additions",
        "a.txt",
        "--removals",
        "r.txt",
        "--version",
        "7",
        "--out",
        "words.vwl",
    ];

    assert_eq!(
        parse(&whole),
        Ok(Invocation::Build(BuildOptions {
            base: PathBuf::from("b.txt"),
            additions: PathBuf::from("a.txt"),
            removals: PathBuf::from("r.txt"),
            version: 7,
            out: PathBuf::from("words.vwl"),
        }))
    );
    assert_eq!(parse(&["--help"]), Ok(Invocation::Help));
    assert_eq!(parse(&["build", "--help"]), Ok(Invocation::Help));
    assert_eq!(parse(&[]), Err(OptionsError::NoCommand));
    assert_eq!(
        parse(&["compile"]),
        Err(OptionsError::UnknownCommand {
            command: "compile".to_owned()
        })
    );
    assert_eq!(
        parse(&["build", "--fast"]),
        Err(OptionsError::UnknownOption {
            option: "--fast".to_owned()
        })
    );
    assert_eq!(
        parse(&["build", "--out"]),
        Err(OptionsError::MissingValue { option: "--out" })
    );
    for (position, option) in [
        (1, "--base"),
        (3, "--additions"),
        (5, "--removals"),
        (7, "--version"),
        (9, "--out"),
    ] {
        let mut args = whole.to_vec();
        args.drain(position..position + 2);
        assert_eq!(
            parse(&args),
            Err(OptionsError::MissingOption { option }),
            "{option}"
        );
        assert!(USAGE.contains(option), "{option}");
    }
    for version in ["", "one", "-1", "+1", "01", "1.5", "4294967296"] {
        let mut args = whole.to_vec();
        args[8] = version;
        assert_eq!(
            parse(&args),
            Err(OptionsError::BadVersion {
                value: version.to_owned()
            }),
            "{version:?}"
        );
    }

    let (help, printed) = run(&["--help".to_owned()]);
    assert!(help.is_ok());
    assert_eq!(printed, USAGE);
    let unknown = program(&["--fast".to_owned()]);
    assert!(!unknown.status.success());
    assert!(
        String::from_utf8(unknown.stderr)
            .unwrap()
            .contains("--fast is not a command; try --help")
    );
}

// spec: word-list/the-word-list-is-built-from-a-base-list-additions-and-removals
#[test]
fn every_built_word_is_one_a_word_list_takes() {
    let built = build::compile(
        1,
        source("base.txt", "\"I\"\n\"at\"\n\"Abcdefghijklmnop\"\n"),
        source("additions.txt", "zen\n"),
        source("removals.txt", ""),
    )
    .unwrap();

    assert_eq!(built.list.words().collect::<Vec<_>>(), ["AT", "ZEN"]);
    assert_eq!(built.dropped, 2);
    assert_eq!(
        WordList::from_words(1, ["at"]),
        Err(WordError::NotLetters {
            word: "at".to_owned()
        })
    );
}
