use super::{Cell, PlacedTile, Placement, PlacementError};
use crate::ruleset::Ruleset;

/// The tiles on the board. It knows its size but not the bonus cells; those
/// stay in the [`Ruleset`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Board {
    rows: usize,
    cols: usize,
    cells: Vec<Option<PlacedTile>>,
}

impl Board {
    /// A board of the ruleset's size with no tile on it.
    pub fn empty(ruleset: &Ruleset) -> Board {
        let rows = ruleset.rows();
        let cols = ruleset.cols();
        Board {
            rows,
            cols,
            cells: vec![None; rows.saturating_mul(cols)],
        }
    }

    pub fn rows(&self) -> usize {
        self.rows
    }

    pub fn cols(&self) -> usize {
        self.cols
    }

    pub fn contains(&self, cell: Cell) -> bool {
        cell.row < self.rows && cell.col < self.cols
    }

    /// The tile on a cell, or `None` when the cell is empty or off the board.
    pub fn get(&self, cell: Cell) -> Option<PlacedTile> {
        self.cells.get(self.index(cell)?).copied().flatten()
    }

    pub fn is_empty(&self) -> bool {
        self.cells.iter().all(Option::is_none)
    }

    /// Every tile on the board with its cell, row by row.
    pub fn tiles(&self) -> impl Iterator<Item = Placement> + '_ {
        self.cells.iter().enumerate().filter_map(|(index, tile)| {
            let cell = Cell::new(index / self.cols, index % self.cols);
            tile.map(|tile| Placement { cell, tile })
        })
    }

    /// Puts one tile on an empty cell, with no check of the placement rules.
    ///
    /// This is how a caller that was sent a position, such as a client,
    /// rebuilds the board. A played move goes through
    /// [`Game::apply`](crate::game::Game::apply) instead.
    pub fn put(&mut self, ruleset: &Ruleset, placement: Placement) -> Result<(), PlacementError> {
        let cell = placement.cell;
        if ruleset.bonus(cell).is_none() {
            return Err(PlacementError::OffBoard { cell });
        }
        let slot = self
            .index(cell)
            .and_then(|index| self.cells.get_mut(index))
            .ok_or(PlacementError::OffBoard { cell })?;
        if slot.is_some() {
            return Err(PlacementError::Occupied { cell });
        }
        let letter = placement.tile.letter();
        if !ruleset.has_letter(letter) {
            return Err(PlacementError::UnknownLetter { letter });
        }
        *slot = Some(placement.tile);
        Ok(())
    }

    fn index(&self, cell: Cell) -> Option<usize> {
        if !self.contains(cell) {
            return None;
        }
        cell.row.checked_mul(self.cols)?.checked_add(cell.col)
    }
}
