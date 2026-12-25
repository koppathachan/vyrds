mod support;

use prost::Message;
use support::{over_the_wire, proto_files, without_comments};
use vyrds_proto::refusal::refusal_for;
use vyrds_proto::v1;
use vyrds_rules::{Cell, MoveError, PlacementError};

fn word(text: &str, row: u32, col: u32, across: bool, score: u32) -> v1::ScoredWord {
    v1::ScoredWord {
        word: text.to_owned(),
        row,
        col,
        across,
        score,
    }
}

// spec: wire-contract/the-preview-of-a-move-has-a-message
#[test]
fn a_preview_survives_the_wire() {
    let preview = v1::MovePreview {
        words: vec![word("HELLO", 7, 6, true, 16), word("OX", 7, 10, false, 9)],
        score: 25,
        words_checked: true,
        refusal: None,
    };

    let back = over_the_wire(&preview);

    assert_eq!(back, preview);
    assert_eq!(back.words.len(), 2);
    assert_eq!((back.score, back.words_checked), (25, true));
}

// spec: wire-contract/the-preview-of-a-move-has-a-message
#[test]
fn a_refused_preview_carries_the_refusal_and_nothing_else() {
    let gap = PlacementError::Gap {
        cell: Cell::new(7, 9),
    };
    let preview = v1::MovePreview {
        refusal: Some(refusal_for(&MoveError::Placement(gap))),
        ..v1::MovePreview::default()
    };

    let back = over_the_wire(&preview);

    assert_eq!(back, preview);
    assert!(back.words.is_empty());
    assert_eq!((back.score, back.words_checked), (0, false));
    let refusal = back.refusal.unwrap();
    assert_eq!(refusal.reason, i32::from(v1::MoveRefusalReason::Gap));
    assert_eq!((refusal.row, refusal.col), (Some(7), Some(9)));
}

// spec: wire-contract/the-preview-of-a-move-has-a-message
#[test]
fn the_fields_of_a_preview_have_fixed_numbers() {
    let preview = v1::MovePreview {
        words: vec![word("A", 0, 0, false, 0)],
        score: 3,
        words_checked: true,
        refusal: Some(v1::MoveRefusal::default()),
    };

    assert_eq!(
        preview.encode_to_vec(),
        [
            0x0A, 0x03, 0x0A, 0x01, b'A', 0x10, 0x03, 0x18, 0x01, 0x22, 0x00
        ]
    );
    assert_eq!(v1::MovePreview::default().encode_to_vec(), Vec::<u8>::new());
}

// spec: wire-contract/the-preview-of-a-move-has-a-message
#[test]
fn no_call_carries_a_preview() {
    let mut defined = 0;

    for file in proto_files() {
        let statements = without_comments(&file.text);
        for line in statements
            .lines()
            .filter(|line| line.contains("MovePreview"))
        {
            assert_eq!(line, "message MovePreview {", "{}: {line}", file.name);
            assert_eq!(file.name, "game.proto");
            defined += 1;
        }
    }

    assert_eq!(defined, 1);
}
