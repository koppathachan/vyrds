mod support;

use std::collections::BTreeSet;

use support::{
    Dice, body_of, body_refusal, decompressed, file_from_body, header, list, long_body, refusal,
    sha256, sorted, words_of,
};
use vyrds_lexicon::word_list::{FORMAT, HEADER_LEN, MAGIC, MAX_BODY_BYTES, check_word};
use vyrds_lexicon::{
    FormatError, Library, LibraryError, ListId, ListIdError, PinError, WordError, WordList,
};
use vyrds_rules::Lexicon;

const CASES: u64 = 200;

// spec: word-list/the-compiled-word-list-is-one-compact-file
#[test]
fn writing_then_reading_gives_the_same_list() {
    for case in 0..CASES {
        let mut dice = Dice::new(case);
        let version = dice.number();
        let words = dice.words(400);
        let written = WordList::from_words(version, &words).unwrap();

        let read = WordList::from_bytes(&written.to_bytes()).unwrap();

        assert_eq!(read, written, "case {case}");
        assert_eq!(read.version(), version, "case {case}");
        assert_eq!(words_of(&read), sorted(&words), "case {case}");
        assert_eq!(read.len(), sorted(&words).len(), "case {case}");
        assert_eq!(read.words().len(), read.len(), "case {case}");
        assert_eq!(read.is_empty(), words.is_empty(), "case {case}");
    }
}

// spec: word-list/the-compiled-word-list-is-one-compact-file
#[test]
fn the_edges_of_what_a_list_holds_read_back() {
    let fifteen = "ABCDEFGHIJKLMNO";
    let every_last_letter: Vec<String> = ('A'..='Z')
        .map(|last| format!("{}{last}", &fifteen[..14]))
        .collect();
    let every_pair: Vec<String> = ('A'..='Z')
        .flat_map(|first| ('A'..='Z').map(move |second| format!("{first}{second}")))
        .collect();
    let growing: Vec<String> = (2..=15).map(|letters| "Z".repeat(letters)).collect();

    for words in [Vec::new(), every_last_letter, every_pair, growing] {
        let written = WordList::from_words(0, &words).unwrap();

        let read = WordList::from_bytes(&written.to_bytes()).unwrap();

        assert_eq!(read, written);
        assert_eq!(words_of(&read), sorted(&words));
    }
}

// spec: word-list/the-compiled-word-list-is-one-compact-file
#[test]
fn the_same_words_give_the_same_bytes() {
    for case in 0..CASES {
        let mut dice = Dice::new(case);
        let words = dice.words(200);
        let mut turned = words.clone();
        turned.reverse();
        turned.extend(words.iter().take(3).cloned());

        let first = WordList::from_words(5, &words).unwrap().to_bytes();
        let again = WordList::from_words(5, &words).unwrap().to_bytes();
        let other_order = WordList::from_words(5, &turned).unwrap().to_bytes();
        let other_version = WordList::from_words(6, &words).unwrap().to_bytes();

        assert_eq!(first, again, "case {case}");
        assert_eq!(first, other_order, "case {case}");
        assert_ne!(first, other_version, "case {case}");
    }
}

// spec: word-list/the-compiled-word-list-is-one-compact-file
#[test]
fn the_file_is_a_header_and_the_words_with_shared_prefixes_removed() {
    let file = list(0x0102_0304, &["DOG", "CATS", "CAT", "CATTLE", "DO"]).to_bytes();

    assert_eq!(&file[..8], b"VYRDSWL\0");
    assert_eq!(MAGIC, *b"VYRDSWL\0");
    assert_eq!(file[8], 1);
    assert_eq!(FORMAT, 1);
    assert_eq!(&file[9..13], [4, 3, 2, 1]);
    assert_eq!(&file[13..17], [5, 0, 0, 0]);
    assert_eq!(HEADER_LEN, 17);
    assert_eq!(
        decompressed(&file[HEADER_LEN..]),
        b"\x00CAT\x03S\x03TLE\x00DO\x02G"
    );
    assert_eq!(
        decompressed(&file[HEADER_LEN..]),
        body_of(&["CAT", "CATS", "CATTLE", "DO", "DOG"])
    );
}

// spec: word-list/the-compiled-word-list-is-one-compact-file
#[test]
fn only_words_of_2_to_15_upper_case_letters_are_written() {
    let sixteen = "A".repeat(16);
    let not_letters = ["cat", "Cat", "CA T", "C4T", "CAT\n", "ÉTÉ", "CAT'S"];
    let wrong_length = ["", "A", sixteen.as_str()];

    for word in not_letters {
        let refused = WordError::NotLetters {
            word: word.to_owned(),
        };
        assert_eq!(check_word(word), Err(refused.clone()), "{word:?}");
        assert_eq!(
            WordList::from_words(1, ["DOG", word, "CAT"]),
            Err(refused),
            "{word:?}"
        );
    }
    for word in wrong_length {
        let refused = WordError::BadLength {
            word: word.to_owned(),
            letters: word.len(),
        };
        assert_eq!(check_word(word), Err(refused.clone()), "{word:?}");
        assert_eq!(
            WordList::from_words(1, ["DOG", word, "CAT"]),
            Err(refused),
            "{word:?}"
        );
    }
    assert_eq!(check_word("AA"), Ok(()));
    assert_eq!(check_word(&"A".repeat(15)), Ok(()));
}

// spec: word-list/the-compiled-word-list-is-one-compact-file
#[test]
fn words_that_a_reader_would_refuse_as_too_many_are_not_written() {
    let count = 1_500_000;
    let letters = Dice::new(1).letters(count * 15);
    let words: Vec<&str> = (0..count)
        .map(|index| &letters[index * 15..(index + 1) * 15])
        .collect();

    let refused = WordList::from_words(1, words).unwrap_err();

    assert!(
        matches!(
            refused,
            WordError::TooLarge { bytes, limit } if bytes > limit && limit == MAX_BODY_BYTES
        ),
        "{refused}"
    );
}

// spec: word-list/a-damaged-word-list-file-is-refused
#[test]
fn a_text_file_is_not_a_compiled_list() {
    for text in ["CAT\nDOG\n", "A", "VYRDS\nWORDS\nARE\nMANY\nAND\nLONG\n"] {
        let reason = refusal(text.as_bytes());

        assert_eq!(reason, FormatError::BadMagic, "{text:?}");
        assert!(reason.to_string().contains("the magic is wrong"));
    }
    let mut other_magic = list(1, &["CAT"]).to_bytes();
    other_magic[7] = 1;
    assert_eq!(refusal(&other_magic), FormatError::BadMagic);
}

// spec: word-list/a-damaged-word-list-file-is-refused
#[test]
fn a_newer_format_is_refused() {
    let mut file = list(1, &["CAT", "DOG"]).to_bytes();
    file[8] = 2;

    let reason = refusal(&file);

    assert_eq!(reason, FormatError::UnsupportedFormat { found: 2 });
    assert!(reason.to_string().contains("format 2 is not supported"));
    assert_eq!(
        refusal(&header(0, 1, 0)),
        FormatError::UnsupportedFormat { found: 0 }
    );
}

// spec: word-list/a-damaged-word-list-file-is-refused
#[test]
fn a_cut_file_never_panics() {
    let mut dice = Dice::new(7);
    let words = dice.words(600);
    for file in [
        WordList::from_words(1, &words).unwrap().to_bytes(),
        list(2, &[]).to_bytes(),
        file_from_body(3, 2, &body_of(&["CAT", "DOG"])),
    ] {
        assert!(WordList::from_bytes(&file).is_ok());

        for end in 0..file.len() {
            let reason = refusal(&file[..end]);

            if end < HEADER_LEN {
                assert_eq!(
                    reason,
                    FormatError::TruncatedHeader {
                        need: 17,
                        have: end
                    }
                );
            } else {
                assert_eq!(reason, FormatError::TruncatedBody, "cut at {end}");
            }
            assert!(reason.to_string().contains("cut short"), "cut at {end}");
        }
    }
}

// spec: word-list/a-damaged-word-list-file-is-refused
#[test]
fn a_body_that_does_not_decompress_is_refused() {
    let whole = list(1, &["CAT", "DOG"]).to_bytes();
    let mut junk_body = header(FORMAT, 1, 2);
    junk_body.extend([0xff; 64]);
    let mut longer = whole.clone();
    longer.push(0);

    assert_eq!(refusal(&junk_body), FormatError::BadCompression);
    assert_eq!(refusal(&longer), FormatError::TrailingBytes { count: 1 });
    let original = WordList::from_bytes(&whole).unwrap();
    for at in HEADER_LEN..whole.len() {
        for bit in 0..8 {
            let mut flipped = whole.clone();
            flipped[at] ^= 1 << bit;

            if let Ok(read) = WordList::from_bytes(&flipped) {
                assert_eq!(read.len(), 2, "bit {bit} of byte {at}");
                assert_ne!(read.id(), original.id(), "bit {bit} of byte {at}");
            }
        }
    }
}

// spec: word-list/a-damaged-word-list-file-is-refused
#[test]
fn a_body_of_more_than_16_mb_is_refused() {
    let words_at_the_limit = u32::try_from(MAX_BODY_BYTES / 16).unwrap();
    let at_the_limit = long_body(words_at_the_limit);
    let over_the_limit = long_body(words_at_the_limit + 1);
    assert_eq!(at_the_limit.len(), 16 * 1024 * 1024);

    let read = WordList::from_bytes(&file_from_body(1, words_at_the_limit, &at_the_limit));
    let reason = body_refusal(words_at_the_limit + 1, &over_the_limit);

    assert_eq!(read.unwrap().len(), 1_048_576);
    assert_eq!(
        reason,
        FormatError::BodyTooLarge {
            limit: 16 * 1024 * 1024
        }
    );
    assert_eq!(
        body_refusal(0, &vec![0xff; MAX_BODY_BYTES + 1]),
        FormatError::BadByte {
            position: 0,
            byte: 0xff
        }
    );
}

// spec: word-list/a-damaged-word-list-file-is-refused
#[test]
fn a_byte_that_is_neither_a_prefix_count_nor_a_letter_is_refused() {
    for byte in [15, 31, b' ', b'@', b'[', b'a', b'z', 0x80, 0xff] {
        let mut body = body_of(&["CAT"]);
        body.push(byte);

        assert_eq!(
            body_refusal(1, &body),
            FormatError::BadByte { position: 4, byte },
            "byte {byte}"
        );
    }
    assert_eq!(body_refusal(1, b"CAT"), FormatError::NoPrefix);
}

// spec: word-list/a-damaged-word-list-file-is-refused
#[test]
fn a_prefix_longer_than_the_word_before_is_refused() {
    assert_eq!(
        body_refusal(2, b"\x00CAT\x04S"),
        FormatError::PrefixTooLong {
            index: 2,
            prefix: 4,
            previous: 3
        }
    );
    assert_eq!(
        body_refusal(1, b"\x01AT"),
        FormatError::PrefixTooLong {
            index: 1,
            prefix: 1,
            previous: 0
        }
    );
    assert!(WordList::from_bytes(&file_from_body(1, 2, b"\x00CAT\x03S")).is_ok());
}

// spec: word-list/a-damaged-word-list-file-is-refused
#[test]
fn a_word_of_fewer_than_2_or_more_than_15_letters_is_refused() {
    let mut sixteen = vec![0];
    sixteen.extend([b'A'; 16]);
    let mut fifteen_and_two = body_of(&["ABCDEFGHIJKLMNO"]);
    fifteen_and_two.extend(b"\x0eZZ");

    assert_eq!(
        body_refusal(1, b"\x00A"),
        FormatError::WordTooShort {
            index: 1,
            letters: 1
        }
    );
    assert_eq!(
        body_refusal(1, b"\x00"),
        FormatError::WordTooShort {
            index: 1,
            letters: 0
        }
    );
    assert_eq!(
        body_refusal(3, b"\x00CAT\x01\x00DOG"),
        FormatError::WordTooShort {
            index: 2,
            letters: 1
        }
    );
    assert_eq!(
        body_refusal(1, &sixteen),
        FormatError::WordTooLong { index: 1 }
    );
    assert_eq!(
        body_refusal(2, &fifteen_and_two),
        FormatError::WordTooLong { index: 2 }
    );
    assert!(WordList::from_bytes(&file_from_body(1, 1, &sixteen[..16])).is_ok());
}

// spec: word-list/a-damaged-word-list-file-is-refused
#[test]
fn words_out_of_order_are_refused() {
    let reason = body_refusal(2, &body_of(&["DOG", "CAT"]));

    assert_eq!(reason, FormatError::OutOfOrder { index: 2 });
    assert!(reason.to_string().contains("the words are out of order"));
    assert_eq!(
        body_refusal(3, &body_of(&["CAT", "CATS", "CAT"])),
        FormatError::OutOfOrder { index: 3 }
    );
    assert_eq!(
        body_refusal(3, &body_of(&["AA", "ZZ", "CAT"])),
        FormatError::OutOfOrder { index: 3 }
    );
}

// spec: word-list/a-damaged-word-list-file-is-refused
#[test]
fn a_repeated_word_is_refused() {
    assert_eq!(
        body_refusal(2, b"\x00CAT\x00CAT"),
        FormatError::Repeated { index: 2 }
    );
    assert_eq!(
        body_refusal(3, b"\x00CAT\x00DOG\x03"),
        FormatError::Repeated { index: 3 }
    );
}

// spec: word-list/a-damaged-word-list-file-is-refused
#[test]
fn a_wrong_word_count_is_refused() {
    let two_words = body_of(&["CAT", "DOG"]);

    let reason = body_refusal(3, &two_words);

    assert_eq!(reason, FormatError::CountMismatch { header: 3, body: 2 });
    let text = reason.to_string();
    assert!(text.contains("says 3 words"), "{text}");
    assert!(text.contains("holds 2"), "{text}");
    assert_eq!(
        body_refusal(1, &two_words),
        FormatError::CountMismatch { header: 1, body: 2 }
    );
    assert_eq!(
        body_refusal(u32::MAX, &[]),
        FormatError::CountMismatch {
            header: u32::MAX,
            body: 0
        }
    );
    assert!(WordList::from_bytes(&file_from_body(1, 2, &two_words)).is_ok());
}

// spec: word-list/a-damaged-word-list-file-is-refused
#[test]
fn no_generated_junk_makes_reading_panic() {
    for case in 0..2_000 {
        let mut dice = Dice::new(case);
        let length = dice.below(48);
        let junk: Vec<u8> = (0..length)
            .map(|_| match dice.below(4) {
                0 => u8::try_from(dice.below(15)).unwrap(),
                1 => u8::try_from(dice.below(256)).unwrap(),
                _ => b'A' + u8::try_from(dice.below(26)).unwrap(),
            })
            .collect();
        let count = u32::try_from(dice.below(8)).unwrap();
        let mut raw = header(FORMAT, 1, count);
        raw.extend(&junk);

        let as_body = WordList::from_bytes(&file_from_body(1, count, &junk));
        let as_stream = WordList::from_bytes(&raw);
        let as_file = WordList::from_bytes(&junk);

        if let Ok(read) = as_body {
            assert_eq!(read.len(), usize::try_from(count).unwrap(), "case {case}");
            let words = words_of(&read);
            assert!(words.is_sorted(), "case {case}");
            assert!(words.iter().all(|word| check_word(word).is_ok()));
        }
        if let Ok(read) = as_stream {
            assert_eq!(read.len(), usize::try_from(count).unwrap(), "case {case}");
        }
        assert!(as_file.is_err(), "case {case}");
    }
}

// spec: word-list/a-word-list-has-an-identity
#[test]
fn the_identity_comes_from_the_file() {
    let written = list(3, &["CAT", "DOG", "ZEN"]);
    let file = written.to_bytes();
    let other_compression = file_from_body(3, 3, &body_of(&["CAT", "DOG", "ZEN"]));
    assert_ne!(other_compression, file);

    let read = WordList::from_bytes(&file).unwrap();
    let read_other = WordList::from_bytes(&other_compression).unwrap();

    let expected = ListId {
        version: 3,
        hash: sha256(&file),
    };
    assert_eq!(read.id(), expected);
    assert_eq!(written.id(), expected);
    assert_eq!(ListId::of_file(3, &file), expected);
    assert_eq!(read.as_bytes(), file);
    assert_eq!(
        read_other.id(),
        ListId {
            version: 3,
            hash: sha256(&other_compression)
        }
    );
    assert_eq!(read_other.to_bytes(), other_compression);
    assert_eq!(words_of(&read_other), words_of(&read));
    assert_ne!(read_other, read);
}

// spec: word-list/a-word-list-has-an-identity
#[test]
fn one_changed_word_changes_the_identity() {
    let first = list(1, &["CAT", "DOG", "ZEN"]);
    let other_word = list(1, &["CAT", "DOG", "ZEE"]);
    let one_more = list(1, &["CAT", "DOG", "ZEN", "ZA"]);
    let other_version = list(2, &["CAT", "DOG", "ZEN"]);

    assert_eq!(first.id(), list(1, &["ZEN", "DOG", "CAT", "DOG"]).id());
    assert_eq!(first.id().version, other_word.id().version);
    assert_ne!(first.id().hash, other_word.id().hash);
    assert_ne!(first.id(), other_word.id());
    assert_ne!(first.id().hash, one_more.id().hash);
    assert_ne!(first.id().hash, other_version.id().hash);
}

// spec: word-list/a-word-list-has-an-identity
#[test]
fn the_text_form_reads_back() {
    let mut hash = [0u8; 32];
    for (byte, value) in hash.iter_mut().zip((0u8..=255).step_by(8)) {
        *byte = value;
    }
    let id = ListId { version: 3, hash };

    let text = id.to_string();

    assert_eq!(
        text,
        "3:0008101820283038404850586068707880889098a0a8b0b8c0c8d0d8e0e8f0f8"
    );
    assert_eq!(id.hash_hex(), text[2..]);
    assert_eq!(vyrds_lexicon::identity::hash_hex(&hash), text[2..]);
    assert_eq!(text.parse(), Ok(id));
    for case in 0..CASES {
        let mut dice = Dice::new(case);
        let id = ListId {
            version: dice.number() >> dice.below(32),
            hash: dice.hash(),
        };

        let text = id.to_string();

        let (version, hex) = text.split_once(':').unwrap();
        assert_eq!(version, id.version.to_string());
        assert_eq!(hex.len(), 64);
        assert!(
            hex.chars()
                .all(|digit| digit.is_ascii_digit() || ('a'..='f').contains(&digit))
        );
        assert_eq!(text.parse(), Ok(id), "{text}");
    }
    let list_id = list(4_294_967_295, &["CAT"]).id();
    assert_eq!(list_id.to_string().parse(), Ok(list_id));
}

// spec: word-list/a-word-list-has-an-identity
#[test]
fn a_malformed_identity_text_is_refused() {
    let hex = "00".repeat(32);
    let read = |text: &str| text.parse::<ListId>();

    assert!(read(&format!("0:{hex}")).is_ok());
    for text in ["", "3", &hex, &format!("3 {hex}"), &format!("3{hex}")] {
        assert_eq!(read(text), Err(ListIdError::NoColon), "{text:?}");
    }
    for version in [
        "",
        "x",
        "one",
        "+1",
        "-1",
        "01",
        " 1",
        "1 ",
        "1.0",
        "4294967296",
    ] {
        assert_eq!(
            read(&format!("{version}:{hex}")),
            Err(ListIdError::BadVersion {
                found: version.to_owned()
            }),
            "{version:?}"
        );
    }
    for hash in [
        "",
        "abc",
        &hex[1..],
        &format!("{hex}0"),
        &hex.replace("00", "0g"),
        &hex.replace("00", "AB"),
        &format!("{}:", &hex[1..]),
        &format!(" {}", &hex[1..]),
        &format!("+{}", &hex[1..]),
    ] {
        assert_eq!(
            read(&format!("3:{hash}")),
            Err(ListIdError::BadHash {
                length: hash.chars().count()
            }),
            "{hash:?}"
        );
    }
    for refusal in [
        ListIdError::NoColon,
        ListIdError::BadVersion {
            found: "x".to_owned(),
        },
        ListIdError::BadHash { length: 3 },
    ] {
        assert!(!refusal.to_string().is_empty());
    }
}

// spec: word-list/a-compiled-word-list-answers-lookups
#[test]
fn listed_and_unlisted_words() {
    let written = list(1, &["CAT", "CATS", "DOG"]);
    let read = WordList::from_bytes(&written.to_bytes()).unwrap();

    for words in [&written, &read] {
        let lexicon: &dyn Lexicon = words;
        for word in ["CAT", "CATS", "DOG"] {
            assert!(words.contains(word), "{word}");
            assert!(lexicon.contains(word), "{word}");
        }
        for word in ["CA", "CATSS", "COT"] {
            assert!(!words.contains(word), "{word}");
            assert!(!lexicon.contains(word), "{word}");
        }
        assert_eq!(words.len(), 3);
        assert!(!words.is_empty());
    }
    assert!(list(1, &[]).is_empty());
    assert!(!list(1, &[]).contains("CAT"));
}

// spec: word-list/a-compiled-word-list-answers-lookups
#[test]
fn lower_case_is_not_found() {
    let fifteen = "ABCDEFGHIJKLMNO";
    let words = list(1, &["CAT", "AT", fifteen]);
    let lexicon: &dyn Lexicon = &words;

    assert!(lexicon.contains("CAT"));
    assert!(lexicon.contains(fifteen));
    for word in [
        "cat",
        "Cat",
        "CAt",
        "at",
        "",
        "C",
        "CAT ",
        " AT",
        "C-T",
        "CÄT",
        "ÄT",
        "CAT\0",
        &fifteen.to_lowercase(),
        &format!("{fifteen}P"),
        &fifteen.repeat(40),
    ] {
        assert!(!words.contains(word), "{word:?}");
        assert!(!lexicon.contains(word), "{word:?}");
    }
}

// spec: word-list/a-compiled-word-list-answers-lookups
#[test]
fn every_word_of_a_list_is_found_and_no_other() {
    for case in 0..CASES {
        let mut dice = Dice::new(case);
        let words = dice.words(400);
        let held: BTreeSet<&str> = words.iter().map(String::as_str).collect();
        let read =
            WordList::from_bytes(&WordList::from_words(1, &words).unwrap().to_bytes()).unwrap();

        for word in &words {
            assert!(read.contains(word), "case {case}: {word}");
        }
        for _ in 0..200 {
            let alphabet = 1 + dice.below(26);
            let asked = dice.word(alphabet);
            assert_eq!(
                read.contains(&asked),
                held.contains(asked.as_str()),
                "case {case}: {asked}"
            );
        }
        for word in words.iter().take(20) {
            let longer = format!("{word}A");
            let shorter = &word[..word.len() - 1];
            assert_eq!(read.contains(&longer), held.contains(longer.as_str()));
            assert_eq!(read.contains(shorter), held.contains(shorter));
        }
    }
}

// spec: word-list/a-game-pins-the-word-list-it-started-with
#[test]
fn a_new_game_gets_the_newest_list() {
    let mut library = Library::new();
    assert!(library.is_empty());
    assert!(library.newest().is_none());

    library.add(list(2, &["CAT", "DOG"])).unwrap();
    library.add(list(1, &["CAT"])).unwrap();
    library.add(list(10, &["CAT", "DOG", "ZEN"])).unwrap();
    library.add(list(9, &["CAT", "DOG"])).unwrap();

    assert_eq!(library.len(), 4);
    assert!(!library.is_empty());
    let newest = library.newest().unwrap();
    assert_eq!(newest.version(), 10);
    assert!(newest.contains("ZEN"));

    let mut two = Library::new();
    two.add(list(1, &["CAT"])).unwrap();
    two.add(list(2, &["DOG"])).unwrap();
    assert_eq!(two.newest().unwrap().version(), 2);
}

// spec: word-list/a-game-pins-the-word-list-it-started-with
#[test]
fn an_old_game_keeps_its_list() {
    let mut library = Library::new();
    let first = list(1, &["CAT", "DOG", "ZEN"]);
    let pin = first.id();
    library.add(first).unwrap();
    assert!(library.newest().unwrap().contains("ZEN"));

    library.add(list(2, &["CAT", "DOG"])).unwrap();

    assert!(!library.newest().unwrap().contains("ZEN"));
    let pinned = library.get(&pin).unwrap();
    assert_eq!(pinned.id(), pin);
    assert!(pinned.contains("ZEN"));
    let stored_pin: ListId = pin.to_string().parse().unwrap();
    assert!(library.get(&stored_pin).unwrap().contains("ZEN"));
}

// spec: word-list/a-game-pins-the-word-list-it-started-with
#[test]
fn an_unknown_pin_finds_nothing() {
    let mut library = Library::new();
    let held = list(1, &["CAT", "DOG"]);
    let id = held.id();
    library.add(held).unwrap();

    let other_hash = list(1, &["CAT", "COT"]).id();
    let other_version = ListId {
        version: 2,
        hash: id.hash,
    };

    assert!(library.get(&id).is_some());
    assert_eq!(other_hash.version, 1);
    assert!(library.get(&other_hash).is_none());
    assert!(library.get(&other_version).is_none());
    assert!(Library::new().get(&id).is_none());
}

// spec: word-list/a-game-pins-the-word-list-it-started-with
#[test]
fn a_download_is_checked_against_the_pin() {
    let wanted = list(1, &["CAT", "DOG", "ZEN"]);
    let pin = wanted.id();
    let sent = list(1, &["CAT", "DOG"]);
    let other_version = list(2, &["CAT", "DOG", "ZEN"]);

    let reason = WordList::from_bytes_pinned(&sent.to_bytes(), &pin).unwrap_err();

    assert_eq!(
        reason,
        PinError::Mismatch {
            pinned: pin,
            found: sent.id()
        }
    );
    let text = reason.to_string();
    assert!(text.contains(&pin.to_string()), "{text}");
    assert!(text.contains(&sent.id().to_string()), "{text}");
    assert_eq!(
        WordList::from_bytes_pinned(&wanted.to_bytes(), &pin),
        Ok(wanted.clone())
    );
    assert_eq!(
        WordList::from_bytes_pinned(&other_version.to_bytes(), &pin),
        Err(PinError::Mismatch {
            pinned: pin,
            found: other_version.id()
        })
    );
    assert_eq!(
        WordList::from_bytes_pinned(b"CAT\nDOG\n", &pin),
        Err(PinError::Format(FormatError::BadMagic))
    );
    let cut = &wanted.as_bytes()[..wanted.as_bytes().len() - 1];
    let cut_pin = ListId::of_file(1, cut);
    assert!(matches!(
        WordList::from_bytes_pinned(cut, &pin),
        Err(PinError::Mismatch { .. })
    ));
    assert_eq!(
        WordList::from_bytes_pinned(cut, &cut_pin),
        Err(PinError::Format(FormatError::TruncatedBody))
    );
}

// spec: word-list/a-game-pins-the-word-list-it-started-with
#[test]
fn two_lists_cannot_share_a_version() {
    let mut library = Library::new();
    let first = list(1, &["CAT", "DOG", "ZEN"]);
    let second = list(1, &["CAT", "DOG"]);
    library.add(first.clone()).unwrap();

    let refused = library.add(second.clone());

    assert_eq!(
        refused,
        Err(LibraryError::VersionTaken {
            held: first.id(),
            offered: second.id()
        })
    );
    let text = refused.unwrap_err().to_string();
    assert!(text.contains(&first.id().to_string()), "{text}");
    assert!(text.contains(&second.id().to_string()), "{text}");
    assert_eq!(library.len(), 1);
    assert_eq!(library.newest(), Some(&first));
    assert_eq!(library.get(&first.id()), Some(&first));
    assert!(library.get(&second.id()).is_none());

    let before = library.clone();
    assert_eq!(library.add(first), Ok(()));
    assert_eq!(library, before);
}
