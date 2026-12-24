use super::{CellBonus, LetterSpec, RulesetError, RulesetSpec};
use crate::board::{Cell, Tile};

/// A ruleset that passed validation. Game code never meets an unplayable one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ruleset {
    rows: usize,
    cols: usize,
    cells: Vec<CellBonus>,
    letters: Vec<LetterSpec>,
    blanks: u32,
    rack_size: usize,
    all_tiles_bonus: u32,
}

impl Ruleset {
    /// Validates the values and builds the ruleset, or says why they cannot be played.
    pub fn new(spec: RulesetSpec) -> Result<Ruleset, RulesetError> {
        let rows = spec.board.len();
        let cols = spec.board.first().map_or(0, Vec::len);
        if rows == 0 || cols == 0 {
            return Err(RulesetError::EmptyBoard);
        }
        for (row, cells) in spec.board.iter().enumerate() {
            if cells.len() != cols {
                return Err(RulesetError::UnevenRow {
                    row,
                    len: cells.len(),
                    expected: cols,
                });
            }
        }
        if rows.is_multiple_of(2) || cols.is_multiple_of(2) {
            return Err(RulesetError::NoCentre { rows, cols });
        }
        for (row, cells) in spec.board.iter().enumerate() {
            for (col, bonus) in cells.iter().enumerate() {
                if bonus.letter < 1 || bonus.word < 1 {
                    return Err(RulesetError::MultiplierBelowOne {
                        cell: Cell { row, col },
                    });
                }
            }
        }
        let mut seen = Vec::with_capacity(spec.letters.len());
        for letter in &spec.letters {
            if seen.contains(&letter.letter) {
                return Err(RulesetError::DuplicateLetter {
                    letter: letter.letter,
                });
            }
            if letter.count == 0 {
                return Err(RulesetError::ZeroCount {
                    letter: letter.letter,
                });
            }
            seen.push(letter.letter);
        }
        if spec.rack_size == 0 {
            return Err(RulesetError::ZeroRackSize);
        }
        Ok(Ruleset {
            rows,
            cols,
            cells: spec.board.into_iter().flatten().collect(),
            letters: spec.letters,
            blanks: spec.blanks,
            rack_size: spec.rack_size,
            all_tiles_bonus: spec.all_tiles_bonus,
        })
    }

    pub fn rows(&self) -> usize {
        self.rows
    }

    pub fn cols(&self) -> usize {
        self.cols
    }

    /// The cell the first placement must cover.
    pub fn centre(&self) -> Cell {
        Cell {
            row: self.rows / 2,
            col: self.cols / 2,
        }
    }

    /// The multipliers of a cell, or `None` when the cell is not on the board.
    pub fn bonus(&self, cell: Cell) -> Option<CellBonus> {
        if cell.row >= self.rows || cell.col >= self.cols {
            return None;
        }
        let index = cell.row.checked_mul(self.cols)?.checked_add(cell.col)?;
        self.cells.get(index).copied()
    }

    /// The letters of the tile set, in bag order.
    pub fn letters(&self) -> &[LetterSpec] {
        &self.letters
    }

    /// The number of blank tiles.
    pub fn blanks(&self) -> u32 {
        self.blanks
    }

    /// The points of a letter tile, or `None` when the ruleset lacks the letter.
    pub fn points(&self, letter: char) -> Option<u32> {
        self.letters
            .iter()
            .find(|spec| spec.letter == letter)
            .map(|spec| spec.points)
    }

    pub fn has_letter(&self, letter: char) -> bool {
        self.points(letter).is_some()
    }

    /// The points a tile is worth in a rack: a blank is worth nothing.
    pub fn tile_points(&self, tile: Tile) -> u32 {
        match tile {
            Tile::Letter(letter) => self.points(letter).unwrap_or(0),
            Tile::Blank => 0,
        }
    }

    pub fn rack_size(&self) -> usize {
        self.rack_size
    }

    pub fn all_tiles_bonus(&self) -> u32 {
        self.all_tiles_bonus
    }

    /// The number of tiles in the set, blanks included.
    pub fn tile_count(&self) -> usize {
        self.letters
            .iter()
            .map(|spec| spec.count)
            .chain([self.blanks])
            .fold(0usize, |sum, count| {
                sum.saturating_add(usize::try_from(count).unwrap_or(usize::MAX))
            })
    }

    /// The points of every tile in the set, added up.
    pub fn total_points(&self) -> u32 {
        self.letters.iter().fold(0u32, |sum, spec| {
            sum.saturating_add(spec.count.saturating_mul(spec.points))
        })
    }

    /// The bag before it is shuffled: each letter repeated by its count, in
    /// the order the letters were given, then the blanks.
    pub fn tiles_in_order(&self) -> Vec<Tile> {
        let mut tiles = Vec::new();
        for spec in &self.letters {
            tiles.extend((0..spec.count).map(|_| Tile::Letter(spec.letter)));
        }
        tiles.extend((0..self.blanks).map(|_| Tile::Blank));
        tiles
    }
}
