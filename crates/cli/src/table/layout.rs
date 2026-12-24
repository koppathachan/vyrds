use thiserror::Error;
use vyrds_rules::{Board, Cell, PlacedTile, Placement};

/// Why a typed word cannot be laid on the board as it stands.
#[derive(Clone, Debug, PartialEq, Eq, Error)]
pub enum LayoutError {
    #[error("{cell} already holds {on_board}, not {typed}")]
    Disagrees {
        cell: Cell,
        on_board: char,
        typed: char,
    },
}

/// Works out which tiles are new when `word` is laid from `start`.
///
/// `word` is the whole word as it will read. A cell that already holds a
/// tile must hold the typed letter and gives no placement; every other cell
/// gets a letter tile, or a blank when its letter is typed in lower case.
/// Cells off the board are left for the rules crate to refuse.
pub fn placements_for(
    board: &Board,
    start: Cell,
    across: bool,
    word: &str,
) -> Result<Vec<Placement>, LayoutError> {
    let mut placements = Vec::new();
    for (offset, typed) in word.chars().enumerate() {
        let cell = if across {
            Cell::new(start.row, start.col.saturating_add(offset))
        } else {
            Cell::new(start.row.saturating_add(offset), start.col)
        };
        let letter = typed.to_uppercase().next().unwrap_or(typed);
        match board.get(cell) {
            Some(tile) if tile.letter() == letter => {}
            Some(tile) => {
                return Err(LayoutError::Disagrees {
                    cell,
                    on_board: tile.letter(),
                    typed: letter,
                });
            }
            None => placements.push(Placement {
                cell,
                tile: if typed.is_lowercase() {
                    PlacedTile::Blank(letter)
                } else {
                    PlacedTile::Letter(letter)
                },
            }),
        }
    }
    Ok(placements)
}
