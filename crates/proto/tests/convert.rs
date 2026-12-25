mod support;

use prost::Message;
use support::{Dice, classic, classic_spec, over_the_wire};
use vyrds_lexicon::ListId;
use vyrds_proto::convert::ConvertError;
use vyrds_proto::v1;
use vyrds_rules::{
    Cell, GameResult, LetterSpec, Move, PlacedTile, Placement, Ruleset, RulesetError, RulesetSpec,
    ScoredWord, Tile,
};

fn placement(row: usize, col: usize, tile: PlacedTile) -> Placement {
    Placement {
        cell: Cell::new(row, col),
        tile,
    }
}

fn move_of(kind: v1::r#move::Kind) -> v1::Move {
    v1::Move { kind: Some(kind) }
}

// spec: wire-contract/wire-messages-convert-to-rules-values-and-back
#[test]
fn the_classic_ruleset_survives_the_wire() {
    let spec = classic_spec();

    let message = v1::Ruleset::try_from(&spec).unwrap();
    let back = RulesetSpec::try_from(&over_the_wire(&message)).unwrap();

    assert_eq!(back, spec);
    assert_eq!(message.board.len(), 15);
    assert!(message.board.iter().all(|row| row.cells.len() == 15));
    assert_eq!(message.letters.len(), 26);
    assert_eq!(message.letters[16].letter, "Q");
    assert_eq!(message.letters[16].points, 10);
    assert_eq!(
        (message.blanks, message.rack_size, message.all_tiles_bonus),
        (2, 7, 50)
    );
}

// spec: wire-contract/wire-messages-convert-to-rules-values-and-back
#[test]
fn a_validated_ruleset_survives_the_wire() {
    let ruleset = classic();

    let message = v1::Ruleset::try_from(&ruleset).unwrap();
    let back = Ruleset::try_from(&over_the_wire(&message)).unwrap();

    assert_eq!(back, ruleset);
    assert_eq!(message, v1::Ruleset::try_from(&classic_spec()).unwrap());
    assert_eq!(
        message.encode_to_vec(),
        v1::Ruleset::try_from(&back).unwrap().encode_to_vec()
    );
}

// spec: wire-contract/wire-messages-convert-to-rules-values-and-back
#[test]
fn every_kind_of_move_survives_the_wire() {
    let moves = [
        Move::Place(vec![
            placement(7, 5, PlacedTile::Letter('H')),
            placement(7, 6, PlacedTile::Blank('O')),
            placement(7, 7, PlacedTile::Letter('R')),
        ]),
        Move::Exchange(vec![Tile::Letter('A'), Tile::Blank, Tile::Letter('A')]),
        Move::Pass,
        Move::Resign,
    ];

    for mv in &moves {
        let message = v1::Move::try_from(mv).unwrap();

        let back = Move::try_from(&over_the_wire(&message)).unwrap();

        assert_eq!(&back, mv);
    }
    let kinds: Vec<v1::r#move::Kind> = moves
        .iter()
        .map(|mv| v1::Move::try_from(mv).unwrap().kind.unwrap())
        .collect();
    assert!(matches!(kinds[0], v1::r#move::Kind::Place(_)));
    assert!(matches!(kinds[1], v1::r#move::Kind::Exchange(_)));
    assert!(matches!(kinds[2], v1::r#move::Kind::Pass(_)));
    assert!(matches!(kinds[3], v1::r#move::Kind::Resign(_)));
}

// spec: wire-contract/wire-messages-convert-to-rules-values-and-back
#[test]
fn tiles_and_placements_survive_the_wire() {
    for tile in [Tile::Letter('Q'), Tile::Letter('É'), Tile::Blank] {
        let message = v1::Tile::from(tile);

        assert_eq!(Tile::try_from(&over_the_wire(&message)), Ok(tile));
    }
    assert_eq!(
        v1::Tile::from(Tile::Blank),
        v1::Tile {
            letter: String::new(),
            blank: true
        }
    );
    for placed in [
        placement(0, 0, PlacedTile::Letter('Z')),
        placement(14, 3, PlacedTile::Blank('E')),
    ] {
        let message = v1::Placement::try_from(placed).unwrap();

        assert_eq!(Placement::try_from(&over_the_wire(&message)), Ok(placed));
    }
    assert_eq!(
        v1::Placement::try_from(placement(14, 3, PlacedTile::Blank('E'))),
        Ok(v1::Placement {
            row: 14,
            col: 3,
            letter: "E".to_owned(),
            blank: true
        })
    );
}

// spec: wire-contract/wire-messages-convert-to-rules-values-and-back
#[test]
fn a_word_list_identity_survives_the_wire() {
    let id = ListId::of_file(3, b"a compiled word list");

    let message = v1::WordListId::from(id);

    assert_eq!(message.version, 3);
    assert_eq!(message.hash, id.hash);
    assert_eq!(ListId::try_from(&over_the_wire(&message)), Ok(id));
}

// spec: wire-contract/wire-messages-convert-to-rules-values-and-back
#[test]
fn a_scored_word_and_a_result_survive_the_wire() {
    let word = ScoredWord {
        word: "HORN".to_owned(),
        start: Cell::new(7, 5),
        across: true,
        score: 14,
    };
    let results = [
        GameResult {
            final_scores: vec![34, -3, 0],
            winners: vec![1, 2],
            went_out: None,
            resigned: Some(0),
        },
        GameResult {
            final_scores: vec![221, 189],
            winners: vec![0],
            went_out: Some(0),
            resigned: None,
        },
    ];

    let word_message = v1::ScoredWord::try_from(&word).unwrap();

    assert_eq!((word_message.row, word_message.col), (7, 5));
    assert_eq!(
        ScoredWord::try_from(&over_the_wire(&word_message)),
        Ok(word)
    );
    for result in results {
        let message = v1::GameResult::try_from(&result).unwrap();

        assert_eq!(GameResult::try_from(&over_the_wire(&message)), Ok(result));
    }
    let player_zero = v1::GameResult::try_from(&GameResult {
        final_scores: vec![1, 2],
        winners: vec![0],
        went_out: Some(0),
        resigned: None,
    })
    .unwrap();
    assert_eq!(over_the_wire(&player_zero).went_out, Some(0));
    assert_eq!(over_the_wire(&player_zero).resigned, None);
}

// spec: wire-contract/wire-messages-convert-to-rules-values-and-back
#[test]
fn a_malformed_message_is_refused() {
    let two_letters = v1::Placement {
        row: 7,
        col: 7,
        letter: "AB".to_owned(),
        blank: false,
    };
    let no_kind = v1::Move { kind: None };
    let short_hash = v1::WordListId {
        version: 1,
        hash: vec![0; 5],
    };

    let placement_refusal = Placement::try_from(&two_letters).unwrap_err();
    let move_refusal = Move::try_from(&no_kind).unwrap_err();
    let identity_refusal = ListId::try_from(&short_hash).unwrap_err();

    assert_eq!(placement_refusal, ConvertError::LongLetter { chars: 2 });
    assert_eq!(move_refusal, ConvertError::MoveWithoutKind);
    assert_eq!(identity_refusal, ConvertError::HashLength { length: 5 });
    assert_eq!(
        placement_refusal.to_string(),
        "a letter is one character, and this one has 2"
    );
    assert_eq!(move_refusal.to_string(), "the move has no kind");
    assert_eq!(
        identity_refusal.to_string(),
        "a word list hash is 32 bytes, and this one has 5"
    );
}

// spec: wire-contract/wire-messages-convert-to-rules-values-and-back
#[test]
fn every_kind_of_malformed_tile_is_refused() {
    let tile = |letter: &str, blank: bool| v1::Tile {
        letter: letter.to_owned(),
        blank,
    };
    let placed = |letter: &str, blank: bool| v1::Placement {
        row: 1,
        col: 1,
        letter: letter.to_owned(),
        blank,
    };

    assert_eq!(
        Tile::try_from(&tile("", false)),
        Err(ConvertError::EmptyLetter)
    );
    assert_eq!(
        Tile::try_from(&tile("ABC", false)),
        Err(ConvertError::LongLetter { chars: 3 })
    );
    assert_eq!(
        Tile::try_from(&tile("A", true)),
        Err(ConvertError::BlankWithLetter)
    );
    assert_eq!(
        Placement::try_from(&placed("", false)),
        Err(ConvertError::EmptyLetter)
    );
    assert_eq!(
        Placement::try_from(&placed("", true)),
        Err(ConvertError::EmptyLetter)
    );
    assert_eq!(
        Placement::try_from(&placed("ÉÉ", true)),
        Err(ConvertError::LongLetter { chars: 2 })
    );
    assert_eq!(
        Placement::try_from(&placed("É", true)),
        Ok(placement(1, 1, PlacedTile::Blank('É')))
    );
}

// spec: wire-contract/wire-messages-convert-to-rules-values-and-back
#[test]
fn a_bad_tile_inside_a_move_refuses_the_move() {
    let place = move_of(v1::r#move::Kind::Place(v1::PlaceMove {
        placements: vec![
            v1::Placement {
                row: 7,
                col: 7,
                letter: "A".to_owned(),
                blank: false,
            },
            v1::Placement {
                row: 7,
                col: 8,
                letter: String::new(),
                blank: true,
            },
        ],
    }));
    let exchange = move_of(v1::r#move::Kind::Exchange(v1::ExchangeMove {
        tiles: vec![
            v1::Tile {
                letter: "A".to_owned(),
                blank: false,
            },
            v1::Tile {
                letter: "A".to_owned(),
                blank: true,
            },
        ],
    }));
    let nothing_placed = move_of(v1::r#move::Kind::Place(v1::PlaceMove::default()));

    assert_eq!(Move::try_from(&place), Err(ConvertError::EmptyLetter));
    assert_eq!(
        Move::try_from(&exchange),
        Err(ConvertError::BlankWithLetter)
    );
    assert_eq!(Move::try_from(&nothing_placed), Ok(Move::Place(Vec::new())));
    assert_eq!(
        Move::try_from(&v1::Move::decode(&[][..]).unwrap()),
        Err(ConvertError::MoveWithoutKind)
    );
}

// spec: wire-contract/wire-messages-convert-to-rules-values-and-back
#[test]
fn a_hash_of_any_other_length_is_refused() {
    for length in [0usize, 31, 33, 64] {
        let message = v1::WordListId {
            version: 1,
            hash: vec![9; length],
        };

        assert_eq!(
            ListId::try_from(&message),
            Err(ConvertError::HashLength { length })
        );
    }
}

// spec: wire-contract/wire-messages-convert-to-rules-values-and-back
#[test]
fn a_ruleset_message_that_cannot_be_played_is_refused() {
    let classic_message = v1::Ruleset::try_from(&classic_spec()).unwrap();
    let mut long_letter = classic_message.clone();
    long_letter.letters[3].letter = "DD".to_owned();
    let mut no_letter = classic_message.clone();
    no_letter.letters[0].letter.clear();
    let mut even_board = classic_message.clone();
    even_board.board.pop();
    let mut no_rack = classic_message.clone();
    no_rack.rack_size = 0;
    let empty = v1::Ruleset::default();

    assert_eq!(
        RulesetSpec::try_from(&long_letter),
        Err(ConvertError::LongLetter { chars: 2 })
    );
    assert_eq!(
        Ruleset::try_from(&no_letter),
        Err(ConvertError::EmptyLetter)
    );
    assert!(RulesetSpec::try_from(&even_board).is_ok());
    assert_eq!(
        Ruleset::try_from(&even_board),
        Err(ConvertError::Unplayable(RulesetError::NoCentre {
            rows: 14,
            cols: 15
        }))
    );
    assert_eq!(
        Ruleset::try_from(&no_rack),
        Err(ConvertError::Unplayable(RulesetError::ZeroRackSize))
    );
    assert_eq!(
        Ruleset::try_from(&empty),
        Err(ConvertError::Unplayable(RulesetError::EmptyBoard))
    );
    assert_eq!(
        Ruleset::try_from(&even_board).unwrap_err().to_string(),
        "a board of 14 rows and 15 columns has no centre cell"
    );
}

// spec: wire-contract/wire-messages-convert-to-rules-values-and-back
#[test]
fn a_number_that_does_not_fit_the_wire_is_refused() {
    let too_large = usize::try_from(u64::from(u32::MAX) + 1).unwrap();
    let far_row = placement(too_large, 0, PlacedTile::Letter('A'));
    let far_col = placement(0, too_large, PlacedTile::Letter('A'));
    let huge_rack = RulesetSpec {
        board: Vec::new(),
        letters: vec![LetterSpec {
            letter: 'A',
            count: 1,
            points: 1,
        }],
        blanks: 0,
        rack_size: too_large,
        all_tiles_bonus: 0,
    };
    let far_word = ScoredWord {
        word: "AT".to_owned(),
        start: Cell::new(0, too_large),
        across: true,
        score: 2,
    };
    let result = |winners: Vec<usize>, went_out: Option<usize>, resigned: Option<usize>| {
        v1::GameResult::try_from(&GameResult {
            final_scores: vec![0, 0],
            winners,
            went_out,
            resigned,
        })
    };
    let refused = |field: &'static str| ConvertError::NumberTooLarge { field };

    assert_eq!(v1::Placement::try_from(far_row), Err(refused("row")));
    assert_eq!(v1::Placement::try_from(far_col), Err(refused("col")));
    assert_eq!(
        v1::Move::try_from(&Move::Place(vec![far_row])),
        Err(refused("row"))
    );
    assert_eq!(v1::Ruleset::try_from(&huge_rack), Err(refused("rack_size")));
    assert_eq!(v1::ScoredWord::try_from(&far_word), Err(refused("col")));
    assert_eq!(result(vec![too_large], None, None), Err(refused("winners")));
    assert_eq!(
        result(vec![0], Some(too_large), None),
        Err(refused("went_out"))
    );
    assert_eq!(
        result(vec![0], None, Some(too_large)),
        Err(refused("resigned"))
    );
    assert_eq!(
        refused("row").to_string(),
        "the number in the field row does not fit"
    );
}

// spec: wire-contract/wire-messages-convert-to-rules-values-and-back
#[test]
fn damaged_bytes_never_panic() {
    let mut dice = Dice::new(2026);
    let whole_moves: Vec<Vec<u8>> = [
        Move::Place(vec![
            placement(7, 5, PlacedTile::Letter('H')),
            placement(7, 6, PlacedTile::Blank('O')),
        ]),
        Move::Exchange(vec![Tile::Letter('A'), Tile::Blank]),
        Move::Pass,
        Move::Resign,
    ]
    .iter()
    .map(|mv| v1::Move::try_from(mv).unwrap().encode_to_vec())
    .collect();
    let whole_ruleset = v1::Ruleset::try_from(&classic_spec())
        .unwrap()
        .encode_to_vec();
    let whole_id = v1::WordListId::from(ListId::of_file(1, b"a list")).encode_to_vec();
    let mut converted = 0;
    let mut refused = 0;

    for round in 0..20_000 {
        let whole = &whole_moves[round % whole_moves.len()];
        let bytes = dice.damaged(whole);
        if let Ok(message) = v1::Move::decode(bytes.as_slice()) {
            match Move::try_from(&message) {
                Ok(mv) => {
                    converted += 1;
                    let again = v1::Move::try_from(&mv).unwrap();
                    assert_eq!(Move::try_from(&again), Ok(mv));
                }
                Err(_) => refused += 1,
            }
        }
        if let Ok(message) = v1::WordListId::decode(dice.damaged(&whole_id).as_slice()) {
            let _ = ListId::try_from(&message);
        }
        if let Ok(message) = v1::GameResult::decode(bytes.as_slice()) {
            let _ = GameResult::try_from(&message);
        }
    }
    for _ in 0..500 {
        if let Ok(message) = v1::Ruleset::decode(dice.damaged(&whole_ruleset).as_slice()) {
            let _ = Ruleset::try_from(&message);
        }
    }

    assert!(converted > 100, "{converted} damaged moves were moves");
    assert!(refused > 100, "{refused} damaged moves were refused");
}
