use super::{Generator, Seed};
use crate::board::Tile;
use crate::ruleset::Ruleset;

/// The tiles not yet drawn, front first, with the generator that orders them.
///
/// The generator's position is part of the bag: two bags are equal when they
/// hold the same tiles in the same order and would reshuffle the same way.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bag {
    tiles: Vec<Tile>,
    generator: Generator,
}

impl Bag {
    /// Every tile of the ruleset in ruleset order, shuffled once from the seed.
    pub fn new(ruleset: &Ruleset, seed: &Seed) -> Bag {
        let mut tiles = ruleset.tiles_in_order();
        let mut generator = Generator::new(seed);
        generator.shuffle(&mut tiles);
        Bag { tiles, generator }
    }

    /// The tiles in draw order: index 0 is the front of the bag.
    pub fn tiles(&self) -> &[Tile] {
        &self.tiles
    }

    pub fn len(&self) -> usize {
        self.tiles.len()
    }

    pub fn is_empty(&self) -> bool {
        self.tiles.is_empty()
    }

    /// Takes up to `count` tiles from the front; fewer when the bag runs out.
    pub fn draw(&mut self, count: usize) -> Vec<Tile> {
        let count = count.min(self.tiles.len());
        self.tiles.drain(..count).collect()
    }

    /// Puts tiles back at the end and reshuffles the whole bag, continuing
    /// the generator from where the last shuffle left it.
    pub fn put_back(&mut self, tiles: &[Tile]) {
        self.tiles.extend_from_slice(tiles);
        self.generator.shuffle(&mut self.tiles);
    }
}
