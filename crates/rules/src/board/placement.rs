use std::collections::BTreeMap;

use super::{Board, Cell, PlacedTile, Placement, PlacementError};
use crate::lexicon::Lexicon;
use crate::ruleset::Ruleset;

/// One tile of a word a placement forms.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WordTile {
    pub cell: Cell,
    pub tile: PlacedTile,
    /// True when the placement puts this tile down; false when it was
    /// already on the board.
    pub new: bool,
}

/// A run of two or more tiles that a placement forms or extends.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FormedWord {
    /// The first cell of the word: its leftmost or its topmost.
    pub start: Cell,
    /// True when the word reads along a row, false when down a column.
    pub across: bool,
    pub tiles: Vec<WordTile>,
}

impl FormedWord {
    /// The word as the lexicon is asked for it.
    pub fn text(&self) -> String {
        self.tiles.iter().map(|tile| tile.tile.letter()).collect()
    }
}

/// Checks a placement against the board and returns the words it forms: the
/// word along its line first, then the crossing words in line order.
///
/// The checks run in this order: the cells (on the board, empty, named once,
/// a letter of the ruleset), one line, no gap, the centre and two tiles on an
/// empty board or contact with a tile otherwise, and last every word against
/// the lexicon.
pub fn words_formed(
    board: &Board,
    ruleset: &Ruleset,
    placements: &[Placement],
    lexicon: &dyn Lexicon,
) -> Result<Vec<FormedWord>, PlacementError> {
    let proposed = Proposed::new(board, ruleset, placements)?;
    let (first, last, across) = proposed.line()?;
    proposed.check_no_gap(first, last, across)?;
    proposed.check_anchor(ruleset)?;
    let words = proposed.words(first, across);
    if words.is_empty() {
        return Err(PlacementError::NoWordFormed);
    }
    for word in &words {
        let text = word.text();
        if !lexicon.contains(&text) {
            return Err(PlacementError::NotAWord { word: text });
        }
    }
    Ok(words)
}

struct Proposed<'a> {
    board: &'a Board,
    new: BTreeMap<Cell, PlacedTile>,
}

impl<'a> Proposed<'a> {
    fn new(
        board: &'a Board,
        ruleset: &Ruleset,
        placements: &[Placement],
    ) -> Result<Proposed<'a>, PlacementError> {
        if placements.is_empty() {
            return Err(PlacementError::NoTiles);
        }
        let mut new = BTreeMap::new();
        for placement in placements {
            let cell = placement.cell;
            if !board.contains(cell) || ruleset.bonus(cell).is_none() {
                return Err(PlacementError::OffBoard { cell });
            }
            if board.get(cell).is_some() {
                return Err(PlacementError::Occupied { cell });
            }
            let letter = placement.tile.letter();
            if !ruleset.has_letter(letter) {
                return Err(PlacementError::UnknownLetter { letter });
            }
            if new.insert(cell, placement.tile).is_some() {
                return Err(PlacementError::DuplicateCell { cell });
            }
        }
        Ok(Proposed { board, new })
    }

    fn tile(&self, cell: Cell) -> Option<WordTile> {
        if let Some(tile) = self.new.get(&cell) {
            return Some(WordTile {
                cell,
                tile: *tile,
                new: true,
            });
        }
        self.board.get(cell).map(|tile| WordTile {
            cell,
            tile,
            new: false,
        })
    }

    fn line(&self) -> Result<(Cell, Cell, bool), PlacementError> {
        let (Some(first), Some(last)) = (
            self.new.keys().next().copied(),
            self.new.keys().next_back().copied(),
        ) else {
            return Err(PlacementError::NoTiles);
        };
        if self.new.keys().all(|cell| cell.row == first.row) {
            Ok((first, last, true))
        } else if self.new.keys().all(|cell| cell.col == first.col) {
            Ok((first, last, false))
        } else {
            Err(PlacementError::NotOneLine)
        }
    }

    fn check_no_gap(&self, first: Cell, last: Cell, across: bool) -> Result<(), PlacementError> {
        let mut at = first;
        while at < last {
            if self.tile(at).is_none() {
                return Err(PlacementError::Gap { cell: at });
            }
            let Some(next) = at.step(across) else {
                break;
            };
            at = next;
        }
        Ok(())
    }

    fn check_anchor(&self, ruleset: &Ruleset) -> Result<(), PlacementError> {
        if self.board.is_empty() {
            let centre = ruleset.centre();
            if !self.new.contains_key(&centre) {
                return Err(PlacementError::MissesCentre { centre });
            }
            if self.new.len() < 2 {
                return Err(PlacementError::FirstMoveTooShort);
            }
            return Ok(());
        }
        let touches = self.new.keys().any(|cell| {
            [
                cell.step(true),
                cell.step_back(true),
                cell.step(false),
                cell.step_back(false),
            ]
            .into_iter()
            .flatten()
            .any(|neighbour| self.board.get(neighbour).is_some())
        });
        if touches {
            Ok(())
        } else {
            Err(PlacementError::NotConnected)
        }
    }

    fn words(&self, first: Cell, across: bool) -> Vec<FormedWord> {
        let main = self.run(first, across);
        let crossing = self.new.keys().map(|cell| self.run(*cell, !across));
        std::iter::once(main)
            .chain(crossing)
            .filter(|word| word.tiles.len() >= 2)
            .collect()
    }

    fn run(&self, through: Cell, across: bool) -> FormedWord {
        let mut start = through;
        while let Some(previous) = start.step_back(across) {
            if self.tile(previous).is_none() {
                break;
            }
            start = previous;
        }
        let mut tiles = Vec::new();
        let mut next = Some(start);
        while let Some(tile) = next.and_then(|cell| self.tile(cell)) {
            tiles.push(tile);
            next = tile.cell.step(across);
        }
        FormedWord {
            start,
            across,
            tiles,
        }
    }
}
