mod support;

use support::{
    across, active_view, blank, letter, move_bytes, placement_bytes, preview_of, small_words,
    table, view_after,
};
use vyrds_proto::Message;
use vyrds_proto::convert::ConvertError;
use vyrds_proto::refusal::{malformed, not_started, refusal_for};
use vyrds_proto::v1;
use vyrds_proto::v1::MoveRefusalReason as Reason;
use vyrds_rules::{Cell, Move, MoveError, Placement, PlacementError, Tile};
use vyrds_table::{Refusal, Table};

fn only_a_refusal(refusal: v1::MoveRefusal) -> v1::MovePreview {
    v1::MovePreview {
        refusal: Some(refusal),
        ..v1::MovePreview::default()
    }
}

// spec: game-table/a-preview-is-given-as-bytes
#[test]
fn move_bytes_go_in_and_preview_bytes_come_out() {
    let table = table(&active_view("CATSEXR"));

    let preview = preview_of(&table, &placement_bytes(&across(4, 4, "CAT")), true);

    assert_eq!(
        preview,
        v1::MovePreview {
            words: vec![v1::ScoredWord {
                word: "CAT".to_owned(),
                row: 4,
                col: 4,
                across: true,
                score: 14,
            }],
            score: 14,
            words_checked: true,
            refusal: None,
        }
    );
}

// spec: game-table/a-preview-is-given-as-bytes
#[test]
fn without_the_list_the_preview_bytes_say_the_words_were_not_checked() {
    let table = table(&active_view("CATSEXR"));

    let preview = preview_of(&table, &placement_bytes(&across(4, 4, "XAT")), false);

    assert_eq!(preview.refusal, None);
    assert!(!preview.words_checked);
    assert_eq!(preview.score, 24);
    assert_eq!(preview.words.len(), 1);
    assert_eq!(preview.words[0].word, "XAT");
}

// spec: game-table/a-preview-is-given-as-bytes
#[test]
fn a_refusal_travels_in_the_preview() {
    let table = table(&active_view("CATSEXR"));
    let apart = [letter(4, 4, 'C'), letter(4, 6, 'T')];

    let preview = preview_of(&table, &placement_bytes(&apart), true);

    let refusal = preview.refusal.clone().unwrap();
    assert_eq!(refusal.reason, i32::from(Reason::Gap));
    assert_eq!((refusal.row, refusal.col), (Some(4), Some(5)));
    assert!(preview.words.is_empty());
    assert_eq!((preview.score, preview.words_checked), (0, false));
    let gap = PlacementError::Gap {
        cell: Cell::new(4, 5),
    };
    assert_eq!(
        preview,
        only_a_refusal(refusal_for(&MoveError::Placement(gap)))
    );
}

// spec: game-table/a-preview-is-given-as-bytes
#[test]
fn a_word_the_list_lacks_travels_with_its_word() {
    let table = table(&active_view("CATSEXR"));

    let preview = preview_of(&table, &placement_bytes(&across(4, 4, "XAT")), true);

    let not_a_word = PlacementError::NotAWord {
        word: "XAT".to_owned(),
    };
    assert_eq!(
        preview,
        only_a_refusal(refusal_for(&MoveError::Placement(not_a_word)))
    );
    assert_eq!(preview.refusal.unwrap().word, "XAT");
}

// spec: game-table/a-preview-is-given-as-bytes
#[test]
fn bytes_that_are_no_placement_are_malformed() {
    let table = table(&active_view("CATSEXR"));
    let two_letters = v1::Move {
        kind: Some(v1::r#move::Kind::Place(v1::PlaceMove {
            placements: vec![v1::Placement {
                row: 4,
                col: 4,
                letter: "CA".to_owned(),
                blank: false,
            }],
        })),
    };
    let cases: [(Vec<u8>, ConvertError); 7] = [
        (move_bytes(&Move::Pass), ConvertError::NotAPlacement),
        (move_bytes(&Move::Resign), ConvertError::NotAPlacement),
        (
            move_bytes(&Move::Exchange(vec![Tile::Letter('C'), Tile::Blank])),
            ConvertError::NotAPlacement,
        ),
        (Vec::new(), ConvertError::MoveWithoutKind),
        (
            two_letters.encode_to_vec(),
            ConvertError::LongLetter { chars: 2 },
        ),
        (vec![0xFF, 0xFF, 0xFF], ConvertError::UnreadableMove),
        (vec![0x0A, 0x09, 0x0A], ConvertError::UnreadableMove),
    ];

    for (bytes, error) in cases {
        for with_words in [true, false] {
            let preview = preview_of(&table, &bytes, with_words);

            assert_eq!(preview, only_a_refusal(malformed(&error)), "{error:?}");
            let refusal = preview.refusal.unwrap();
            assert_eq!(refusal.reason, i32::from(Reason::Malformed), "{error:?}");
            assert_eq!(refusal.detail, error.to_string());
        }
    }
    assert_eq!(
        ConvertError::UnreadableMove.to_string(),
        "the bytes are not a move"
    );
    assert_eq!(
        ConvertError::NotAPlacement.to_string(),
        "the move is not a placement"
    );
}

// spec: game-table/a-preview-is-given-as-bytes
#[test]
fn damaged_move_bytes_give_a_preview_and_never_a_panic() {
    let table = table(&active_view("CATSEXR"));
    let whole = placement_bytes(&across(4, 4, "CAT"));
    let mut refused = 0;

    for at in 0..whole.len() {
        for flipped in [0x01u8, 0x08, 0x80, 0xFF] {
            let mut changed = whole.clone();
            changed[at] ^= flipped;
            for bytes in [&changed[..], &changed[..at]] {
                let preview = preview_of(&table, bytes, true);
                match preview.refusal {
                    Some(_) => {
                        assert!(preview.words.is_empty());
                        assert_eq!((preview.score, preview.words_checked), (0, false));
                        refused += 1;
                    }
                    None => assert!(!preview.words.is_empty()),
                }
            }
        }
    }

    assert!(
        refused > whole.len(),
        "only {refused} previews were refusals"
    );
}

// spec: game-table/a-preview-is-given-as-bytes
#[test]
fn the_three_previews_never_disagree() {
    let words = small_words();
    let empty = table(&active_view("C?TSEXR"));
    let with_cat = table(&view_after("SATEEXR", 2, &across(4, 4, "CAT")));
    let mut waiting = active_view("");
    waiting.state = v1::GameState::Waiting.into();
    waiting.seats[1] = v1::Seat::default();
    let waiting = table(&waiting);
    let cases: [(&Table, Vec<Placement>); 9] = [
        (
            &empty,
            vec![letter(4, 4, 'C'), blank(4, 5, 'A'), letter(4, 6, 'T')],
        ),
        (&empty, across(4, 4, "XAT")),
        (&empty, across(0, 0, "CAT")),
        (&empty, across(4, 4, "CAT")),
        (&empty, Vec::new()),
        (&with_cat, vec![letter(4, 7, 'S')]),
        (&with_cat, vec![letter(3, 5, 'T')]),
        (&with_cat, vec![letter(4, 5, 'S')]),
        (&waiting, across(4, 4, "CAT")),
    ];
    let mut given = 0;

    for (table, placements) in &cases {
        for list in [Some(&words), None] {
            let plain = table.preview(placements, list);
            let message = table.preview_message(placements, list);
            let bytes = table.preview_bytes(&placement_bytes(placements), list);

            assert_eq!(
                v1::MovePreview::decode(bytes.as_slice()),
                Ok(message.clone())
            );
            match plain {
                Ok(preview) => {
                    let sent: Vec<v1::ScoredWord> = preview
                        .words
                        .iter()
                        .map(|word| v1::ScoredWord::try_from(word).unwrap())
                        .collect();
                    assert_eq!(message.words, sent);
                    assert_eq!(message.score, preview.score);
                    assert_eq!(message.words_checked, preview.words_checked);
                    assert_eq!(message.refusal, None);
                    given += 1;
                }
                Err(refusal) => {
                    let sent = message.refusal.clone().unwrap();
                    assert_eq!(Refusal::from(&sent), refusal);
                    assert_eq!(message, only_a_refusal(sent));
                }
            }
        }
    }

    assert!(given >= 6, "only {given} previews gave words");
    assert_eq!(
        waiting.preview_message(&across(4, 4, "CAT"), None),
        only_a_refusal(not_started())
    );
}
