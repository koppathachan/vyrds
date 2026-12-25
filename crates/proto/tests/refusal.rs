use vyrds_proto::convert::ConvertError;
use vyrds_proto::refusal::{malformed, not_started, refusal_for, stale};
use vyrds_proto::v1;
use vyrds_proto::v1::MoveRefusalReason as Reason;
use vyrds_rules::{Cell, MoveError, PlacementError, Tile};

fn reason_of(refusal: &v1::MoveRefusal) -> Option<Reason> {
    Reason::try_from(refusal.reason).ok()
}

// spec: game-server/the-server-referees-every-move
#[test]
fn every_refusal_of_the_rules_has_a_reason_and_the_rules_sentence() {
    let cell = Cell::new(4, 9);
    let on_cell = [
        (PlacementError::OffBoard { cell }, Reason::OffBoard),
        (PlacementError::Occupied { cell }, Reason::Occupied),
        (
            PlacementError::DuplicateCell { cell },
            Reason::DuplicateCell,
        ),
        (PlacementError::Gap { cell }, Reason::Gap),
        (
            PlacementError::MissesCentre { centre: cell },
            Reason::MissesCentre,
        ),
    ];
    let on_no_cell = [
        (PlacementError::NoTiles, Reason::NoTiles),
        (PlacementError::NotOneLine, Reason::NotOneLine),
        (PlacementError::FirstMoveTooShort, Reason::FirstMoveTooShort),
        (PlacementError::NotConnected, Reason::NotConnected),
        (
            PlacementError::UnknownLetter { letter: 'Q' },
            Reason::UnknownLetter,
        ),
        (PlacementError::NoWordFormed, Reason::NoWordFormed),
    ];
    let of_the_game = [
        (MoveError::GameOver, Reason::GameOver),
        (MoveError::NoSuchPlayer { player: 9 }, Reason::Malformed),
        (MoveError::NotYourTurn { to_move: 1 }, Reason::NotYourTurn),
        (MoveError::TooManyTiles, Reason::TooManyTiles),
        (
            MoveError::NotInRack {
                tile: Tile::Letter('Z'),
            },
            Reason::NotInRack,
        ),
        (MoveError::ExchangeEmpty, Reason::ExchangeEmpty),
        (
            MoveError::BagTooLow { bag: 3, needed: 7 },
            Reason::BagTooLow,
        ),
    ];

    for (error, expected) in on_cell {
        let error = MoveError::Placement(error);
        let refusal = refusal_for(&error);
        assert_eq!(reason_of(&refusal), Some(expected), "{error:?}");
        assert_eq!((refusal.row, refusal.col), (Some(4), Some(9)), "{error:?}");
        assert_eq!(refusal.word, "", "{error:?}");
        assert_eq!(refusal.detail, error.to_string());
    }
    for (error, expected) in on_no_cell
        .into_iter()
        .map(|(error, reason)| (MoveError::Placement(error), reason))
        .chain(of_the_game)
    {
        let refusal = refusal_for(&error);
        assert_eq!(reason_of(&refusal), Some(expected), "{error:?}");
        assert_eq!((refusal.row, refusal.col), (None, None), "{error:?}");
        assert_eq!(refusal.word, "", "{error:?}");
        assert_eq!(refusal.detail, error.to_string());
    }
}

// spec: game-server/the-server-referees-every-move
#[test]
fn a_word_the_lexicon_lacks_is_named() {
    let error = MoveError::Placement(PlacementError::NotAWord {
        word: "ZZXQ".to_owned(),
    });

    let refusal = refusal_for(&error);

    assert_eq!(reason_of(&refusal), Some(Reason::NotAWord));
    assert_eq!(refusal.word, "ZZXQ");
    assert_eq!((refusal.row, refusal.col), (None, None));
    assert_eq!(refusal.detail, "ZZXQ is not in the lexicon");
}

// spec: game-server/the-server-referees-every-move
#[test]
fn the_refusals_the_rules_do_not_give_have_their_own_reasons() {
    let waiting = not_started();
    let old = stale(1, 4);
    let no_move = malformed(&ConvertError::MoveWithoutKind);

    assert_eq!(reason_of(&waiting), Some(Reason::NotStarted));
    assert_eq!(
        waiting.detail,
        "the game has not started: a seat is still free"
    );
    assert_eq!(reason_of(&old), Some(Reason::Stale));
    assert_eq!(
        old.detail,
        "the move follows move 1, and the game has 4 moves"
    );
    assert_eq!(reason_of(&no_move), Some(Reason::Malformed));
    assert_eq!(no_move.detail, ConvertError::MoveWithoutKind.to_string());
    for refusal in [waiting, old, no_move] {
        assert_eq!((refusal.row, refusal.col), (None, None));
        assert_eq!(refusal.word, "");
    }
}
