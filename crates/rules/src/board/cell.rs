use std::fmt;

const COLUMN_LETTERS: &[u8; 26] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ";

/// A board cell by zero-based row and column. Row 0 is the top row and
/// column 0 the leftmost column.
///
/// A cell is written as a column letter and a one-based row number, so row 7,
/// column 7 is `H8`. Columns past `Z` continue with `AA`, `AB` and so on.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Cell {
    pub row: usize,
    pub col: usize,
}

impl Cell {
    pub const fn new(row: usize, col: usize) -> Cell {
        Cell { row, col }
    }

    /// Reads a cell name such as `H8`. The cell need not be on any board.
    pub fn from_name(name: &str) -> Option<Cell> {
        let split = name.find(|c: char| !c.is_ascii_alphabetic())?;
        let (letters, digits) = name.split_at_checked(split)?;
        if letters.is_empty() || !digits.bytes().all(|byte| byte.is_ascii_digit()) {
            return None;
        }
        let mut column: usize = 0;
        for byte in letters.bytes() {
            let value = usize::from(byte.to_ascii_uppercase().checked_sub(b'A')?);
            column = column.checked_mul(26)?.checked_add(value)?.checked_add(1)?;
        }
        let row: usize = digits.parse().ok()?;
        Some(Cell {
            row: row.checked_sub(1)?,
            col: column.checked_sub(1)?,
        })
    }

    pub(super) fn step(self, across: bool) -> Option<Cell> {
        if across {
            Some(Cell::new(self.row, self.col.checked_add(1)?))
        } else {
            Some(Cell::new(self.row.checked_add(1)?, self.col))
        }
    }

    pub(super) fn step_back(self, across: bool) -> Option<Cell> {
        if across {
            Some(Cell::new(self.row, self.col.checked_sub(1)?))
        } else {
            Some(Cell::new(self.row.checked_sub(1)?, self.col))
        }
    }
}

impl fmt::Display for Cell {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut letters = Vec::new();
        let mut rest = self.col;
        loop {
            letters.push(COLUMN_LETTERS[rest % 26]);
            if rest < 26 {
                break;
            }
            rest = rest / 26 - 1;
        }
        for letter in letters.iter().rev() {
            write!(f, "{}", char::from(*letter))?;
        }
        write!(f, "{}", self.row.saturating_add(1))
    }
}
