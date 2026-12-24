//! Moves a game must refuse, for the property that a refusal leaves no trace.

use vyrds_rules::{Cell, Game, Move, MoveError, PlacedTile, Placement, PlacementError, Tile};

use super::cases::neighbours;

/// A move that must be refused, with the lexicon it is tried under.
pub struct Refused {
    pub kind: &'static str,
    pub player: usize,
    pub mv: Move,
    pub every_word_allowed: bool,
    pub is_expected: fn(&MoveError) -> bool,
}

fn refused(
    kind: &'static str,
    player: usize,
    mv: Move,
    is_expected: fn(&MoveError) -> bool,
) -> Refused {
    Refused {
        kind,
        player,
        mv,
        every_word_allowed: true,
        is_expected,
    }
}

/// One tile on one cell; a blank is played as `stand_in`.
fn one_tile(cell: Cell, tile: Tile, stand_in: char) -> Move {
    let tile = match tile {
        Tile::Letter(letter) => PlacedTile::Letter(letter),
        Tile::Blank => PlacedTile::Blank(stand_in),
    };
    Move::Place(vec![Placement { cell, tile }])
}

/// Moves of several kinds that the game must refuse as it stands, given the
/// move it will accept next.
pub fn refused_moves(game: &Game, next: &Move) -> Vec<Refused> {
    let mover = game.to_move();
    let players = game.players();
    let rack = game.rack(mover).expect("the player to move exists");
    let board = game.board();
    let ruleset = game.ruleset();
    let held = rack[0];
    let not_held = Tile::Letter('#');
    let stand_in = ruleset.letters()[0].letter;
    let all_cells =
        || (0..board.rows()).flat_map(|row| (0..board.cols()).map(move |col| Cell::new(row, col)));

    let mut moves = vec![
        refused("wrong player", (mover + 1) % players, Move::Pass, |error| {
            matches!(error, MoveError::NotYourTurn { .. })
        }),
        refused("no such player", players, Move::Pass, |error| {
            matches!(error, MoveError::NoSuchPlayer { .. })
        }),
        refused(
            "exchange of nothing",
            mover,
            Move::Exchange(Vec::new()),
            |error| matches!(error, MoveError::ExchangeEmpty),
        ),
        refused(
            "placement of nothing",
            mover,
            Move::Place(Vec::new()),
            |error| matches!(error, MoveError::Placement(PlacementError::NoTiles)),
        ),
        refused(
            "exchange of a tile not held",
            mover,
            Move::Exchange(vec![not_held]),
            |error| matches!(error, MoveError::NotInRack { .. }),
        ),
        refused(
            "placement of a tile not held",
            mover,
            one_tile(ruleset.centre(), not_held, stand_in),
            |error| matches!(error, MoveError::NotInRack { .. }),
        ),
        refused(
            "more tiles than the rack holds",
            mover,
            Move::Exchange([rack, &[held]].concat()),
            |error| matches!(error, MoveError::TooManyTiles),
        ),
        refused(
            "cell off the board",
            mover,
            one_tile(Cell::new(board.rows(), 0), held, stand_in),
            |error| matches!(error, MoveError::Placement(PlacementError::OffBoard { .. })),
        ),
    ];
    if let Some(taken) = board.tiles().next() {
        moves.push(refused(
            "occupied cell",
            mover,
            one_tile(taken.cell, held, stand_in),
            |error| matches!(error, MoveError::Placement(PlacementError::Occupied { .. })),
        ));
        let lonely = all_cells().find(|cell| {
            board.get(*cell).is_none()
                && neighbours(*cell)
                    .into_iter()
                    .all(|near| board.get(near).is_none())
        });
        if let Some(cell) = lonely {
            moves.push(refused(
                "disconnected placement",
                mover,
                one_tile(cell, held, stand_in),
                |error| matches!(error, MoveError::Placement(PlacementError::NotConnected)),
            ));
        }
    } else {
        moves.push(refused(
            "first placement off the centre",
            mover,
            one_tile(Cell::new(0, 0), held, stand_in),
            |error| {
                matches!(
                    error,
                    MoveError::Placement(PlacementError::MissesCentre { .. })
                )
            },
        ));
    }
    if game.bag().len() < ruleset.rack_size() {
        moves.push(refused(
            "exchange with a low bag",
            mover,
            Move::Exchange(vec![held]),
            |error| matches!(error, MoveError::BagTooLow { .. }),
        ));
    }
    if matches!(next, Move::Place(_)) {
        moves.push(Refused {
            kind: "word the lexicon lacks",
            player: mover,
            mv: next.clone(),
            every_word_allowed: false,
            is_expected: |error| {
                matches!(error, MoveError::Placement(PlacementError::NotAWord { .. }))
            },
        });
    }
    moves
}
