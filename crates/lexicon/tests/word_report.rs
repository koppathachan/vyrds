mod support;

use support::{Dice, report};
use vyrds_lexicon::{ReportError, ReportRequest, WordError, WordReport};

// spec: word-report/a-word-report-is-one-line-of-text
#[test]
fn a_report_is_written() {
    let add = report(ReportRequest::Add, "ZEN", 1);
    let remove = report(ReportRequest::Remove, "ABSTEMIOUSNESS", 4_294_967_295);

    assert_eq!(add.to_line(), "1\tadd\tZEN\t1");
    assert_eq!(remove.to_line(), "1\tremove\tABSTEMIOUSNESS\t4294967295");
    assert_eq!(add.request(), ReportRequest::Add);
    assert_eq!(add.word(), "ZEN");
    assert_eq!(add.list_version(), 1);
}

// spec: word-report/a-word-report-is-one-line-of-text
#[test]
fn a_line_reads_back() {
    for case in 0..500 {
        let mut dice = Dice::new(case);
        let request = [ReportRequest::Add, ReportRequest::Remove][dice.below(2)];
        let first = report(request, &dice.word(26), dice.number());

        let line = first.to_line();

        assert_eq!(WordReport::from_line(&line), Ok(first), "{line:?}");
        assert_eq!(line.matches('\t').count(), 3, "{line:?}");
        assert!(!line.contains('\n'), "{line:?}");
    }
    assert_eq!(
        WordReport::from_line("1\tremove\tQI\t0"),
        Ok(report(ReportRequest::Remove, "QI", 0))
    );
}

// spec: word-report/a-word-report-is-one-line-of-text
#[test]
fn a_malformed_line_is_refused() {
    let three_fields = WordReport::from_line("1\tadd\tZEN").unwrap_err();
    let unknown_format = WordReport::from_line("2\tadd\tZEN\t1").unwrap_err();
    let unknown_request = WordReport::from_line("1\tfix\tZEN\t1").unwrap_err();
    let lower_case = WordReport::from_line("1\tadd\tzen\t1").unwrap_err();
    let bad_version = WordReport::from_line("1\tadd\tZEN\tone").unwrap_err();

    assert_eq!(three_fields, ReportError::FieldCount { found: 3 });
    assert_eq!(
        unknown_format,
        ReportError::UnknownFormat {
            found: "2".to_owned()
        }
    );
    assert_eq!(
        unknown_request,
        ReportError::UnknownRequest {
            found: "fix".to_owned()
        }
    );
    assert_eq!(
        lower_case,
        ReportError::Word(WordError::NotLetters {
            word: "zen".to_owned()
        })
    );
    assert_eq!(
        bad_version,
        ReportError::BadVersion {
            found: "one".to_owned()
        }
    );
    let reasons = [
        three_fields.to_string(),
        unknown_format.to_string(),
        unknown_request.to_string(),
        lower_case.to_string(),
        bad_version.to_string(),
    ];
    for (index, reason) in reasons.iter().enumerate() {
        assert!(!reason.is_empty());
        assert!(!reasons[..index].contains(reason), "{reason}");
    }
}

// spec: word-report/a-word-report-is-one-line-of-text
#[test]
fn only_the_exact_shape_is_read() {
    let field_count = |line: &str, found: usize| {
        assert_eq!(
            WordReport::from_line(line),
            Err(ReportError::FieldCount { found }),
            "{line:?}"
        );
    };
    field_count("", 1);
    field_count("1 add ZEN 1", 1);
    field_count("1\tadd\tZEN", 3);
    field_count("1\tadd\t\tZEN\t1", 5);

    for line in ["01\tadd\tZEN\t1", " 1\tadd\tZEN\t1", "\tadd\tZEN\t1"] {
        assert!(
            matches!(
                WordReport::from_line(line),
                Err(ReportError::UnknownFormat { .. })
            ),
            "{line:?}"
        );
    }
    for line in ["1\tADD\tZEN\t1", "1\tadd \tZEN\t1", "1\t\tZEN\t1"] {
        assert!(
            matches!(
                WordReport::from_line(line),
                Err(ReportError::UnknownRequest { .. })
            ),
            "{line:?}"
        );
    }
    for version in [
        "",
        "-1",
        "+1",
        "01",
        "1.0",
        "1 ",
        "1\n",
        "1\r",
        "4294967296",
    ] {
        let line = format!("1\tadd\tZEN\t{version}");
        assert_eq!(
            WordReport::from_line(&line),
            Err(ReportError::BadVersion {
                found: version.to_owned()
            }),
            "{line:?}"
        );
    }
}

// spec: word-report/a-word-report-names-no-person-and-no-game
#[test]
fn a_fifth_field_is_refused() {
    for line in [
        "1\tadd\tZEN\t1\tgame 7",
        "1\tadd\tZEN\t1\t",
        "1\tadd\tZEN\t1\t2026-12-24\tseat 2",
    ] {
        assert!(
            matches!(
                WordReport::from_line(line),
                Err(ReportError::FieldCount { found }) if found > 4
            ),
            "{line:?}"
        );
    }
}

// spec: word-report/a-word-report-names-no-person-and-no-game
#[test]
fn a_word_that_could_carry_other_text_is_refused() {
    let sixteen = "A".repeat(16);
    let not_letters = ["ZEN MASTER", "Z3N", "ZEN!", "Zen", "ZÉN", "ZEN\n", " ZEN"];
    let wrong_length = ["", "Z", sixteen.as_str()];

    for word in not_letters {
        let refusal = ReportError::Word(WordError::NotLetters {
            word: word.to_owned(),
        });
        assert_eq!(
            WordReport::new(ReportRequest::Add, word, 1),
            Err(refusal.clone()),
            "{word:?}"
        );
        assert_eq!(
            WordReport::from_line(&format!("1\tadd\t{word}\t1")),
            Err(refusal),
            "{word:?}"
        );
    }
    for word in wrong_length {
        let refusal = ReportError::Word(WordError::BadLength {
            word: word.to_owned(),
            letters: word.len(),
        });
        assert_eq!(
            WordReport::new(ReportRequest::Remove, word, 1),
            Err(refusal.clone()),
            "{word:?}"
        );
        assert_eq!(
            WordReport::from_line(&format!("1\tremove\t{word}\t1")),
            Err(refusal),
            "{word:?}"
        );
    }
    assert!(WordReport::new(ReportRequest::Add, &"A".repeat(15), 1).is_ok());
}
