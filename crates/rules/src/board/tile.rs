use std::fmt;

use super::Cell;

/// A tile in a rack or in the bag.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Tile {
    Letter(char),
    Blank,
}

impl fmt::Display for Tile {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Tile::Letter(letter) => write!(f, "{letter}"),
            Tile::Blank => write!(f, "a blank"),
        }
    }
}

/// A tile on the board. A blank carries the letter it stands for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum PlacedTile {
    Letter(char),
    Blank(char),
}

impl PlacedTile {
    /// The letter the tile reads as in a word.
    pub fn letter(self) -> char {
        match self {
            PlacedTile::Letter(letter) | PlacedTile::Blank(letter) => letter,
        }
    }

    pub fn is_blank(self) -> bool {
        matches!(self, PlacedTile::Blank(_))
    }

    /// The rack tile this tile is played from.
    pub fn rack_tile(self) -> Tile {
        match self {
            PlacedTile::Letter(letter) => Tile::Letter(letter),
            PlacedTile::Blank(_) => Tile::Blank,
        }
    }
}

/// One tile put on one cell.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Placement {
    pub cell: Cell,
    pub tile: PlacedTile,
}
