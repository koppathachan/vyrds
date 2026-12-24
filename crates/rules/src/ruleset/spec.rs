/// The multipliers of one board cell. A plain cell has 1 and 1.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct CellBonus {
    /// Multiplies the points of the tile placed on the cell.
    pub letter: u32,
    /// Multiplies every word formed through the tile placed on the cell.
    pub word: u32,
}

/// One letter of the tile set: how many tiles carry it and what each scores.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct LetterSpec {
    pub letter: char,
    pub count: u32,
    pub points: u32,
}

/// The unchecked values a [`Ruleset`](super::Ruleset) is built from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RulesetSpec {
    /// The board, top row first.
    pub board: Vec<Vec<CellBonus>>,
    /// The letters, in the order the bag is filled before it is shuffled.
    pub letters: Vec<LetterSpec>,
    /// The number of blank tiles.
    pub blanks: u32,
    /// The number of tiles a full rack holds.
    pub rack_size: usize,
    /// The points added when one placement uses a full rack of tiles.
    pub all_tiles_bonus: u32,
}
