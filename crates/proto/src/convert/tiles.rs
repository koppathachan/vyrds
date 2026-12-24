use vyrds_rules::{Cell, PlacedTile, Placement, Tile};

use super::{ConvertError, from_wire, one_letter, to_wire};
use crate::v1;

impl From<Tile> for v1::Tile {
    fn from(tile: Tile) -> v1::Tile {
        match tile {
            Tile::Letter(letter) => v1::Tile {
                letter: letter.to_string(),
                blank: false,
            },
            Tile::Blank => v1::Tile {
                letter: String::new(),
                blank: true,
            },
        }
    }
}

impl TryFrom<&v1::Tile> for Tile {
    type Error = ConvertError;

    /// A blank must carry no letter, and any other tile exactly one.
    fn try_from(message: &v1::Tile) -> Result<Tile, ConvertError> {
        if !message.blank {
            return Ok(Tile::Letter(one_letter(&message.letter)?));
        }
        if message.letter.is_empty() {
            Ok(Tile::Blank)
        } else {
            Err(ConvertError::BlankWithLetter)
        }
    }
}

impl TryFrom<Placement> for v1::Placement {
    type Error = ConvertError;

    fn try_from(placement: Placement) -> Result<v1::Placement, ConvertError> {
        Ok(v1::Placement {
            row: to_wire(placement.cell.row, "row")?,
            col: to_wire(placement.cell.col, "col")?,
            letter: placement.tile.letter().to_string(),
            blank: placement.tile.is_blank(),
        })
    }
}

impl TryFrom<&v1::Placement> for Placement {
    type Error = ConvertError;

    /// A placed tile carries exactly one letter, a blank included.
    fn try_from(message: &v1::Placement) -> Result<Placement, ConvertError> {
        let letter = one_letter(&message.letter)?;
        Ok(Placement {
            cell: Cell::new(
                from_wire(message.row, "row")?,
                from_wire(message.col, "col")?,
            ),
            tile: if message.blank {
                PlacedTile::Blank(letter)
            } else {
                PlacedTile::Letter(letter)
            },
        })
    }
}
