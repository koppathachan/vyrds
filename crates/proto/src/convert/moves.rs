use vyrds_rules::{Move, Placement, Tile};

use super::ConvertError;
use crate::v1;
use crate::v1::r#move::Kind;

impl TryFrom<&Move> for v1::Move {
    type Error = ConvertError;

    fn try_from(mv: &Move) -> Result<v1::Move, ConvertError> {
        let kind = match mv {
            Move::Place(placements) => Kind::Place(v1::PlaceMove {
                placements: placements
                    .iter()
                    .map(|placement| v1::Placement::try_from(*placement))
                    .collect::<Result<_, _>>()?,
            }),
            Move::Exchange(tiles) => Kind::Exchange(v1::ExchangeMove {
                tiles: tiles.iter().map(|tile| v1::Tile::from(*tile)).collect(),
            }),
            Move::Pass => Kind::Pass(v1::PassMove {}),
            Move::Resign => Kind::Resign(v1::ResignMove {}),
        };
        Ok(v1::Move { kind: Some(kind) })
    }
}

impl TryFrom<&v1::Move> for Move {
    type Error = ConvertError;

    fn try_from(message: &v1::Move) -> Result<Move, ConvertError> {
        match &message.kind {
            None => Err(ConvertError::MoveWithoutKind),
            Some(Kind::Place(place)) => Ok(Move::Place(
                place
                    .placements
                    .iter()
                    .map(Placement::try_from)
                    .collect::<Result<_, _>>()?,
            )),
            Some(Kind::Exchange(exchange)) => Ok(Move::Exchange(
                exchange
                    .tiles
                    .iter()
                    .map(Tile::try_from)
                    .collect::<Result<_, _>>()?,
            )),
            Some(Kind::Pass(_)) => Ok(Move::Pass),
            Some(Kind::Resign(_)) => Ok(Move::Resign),
        }
    }
}
