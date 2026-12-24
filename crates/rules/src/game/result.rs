use crate::board::Tile;
use crate::ruleset::Ruleset;

/// How an ended game came out.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GameResult {
    /// Every player's score after the unplayed tiles were counted.
    pub final_scores: Vec<i32>,
    /// The winner, or every player who shares the win, in index order.
    pub winners: Vec<usize>,
    /// The player who emptied their rack with the bag empty, if any.
    pub went_out: Option<usize>,
}

impl GameResult {
    /// Counts the unplayed tiles: each player loses the points left in their
    /// rack, and a player who went out gains the points left in all the
    /// other racks. Equal final scores are split by the score before.
    pub(super) fn settle(
        ruleset: &Ruleset,
        scores: &[i32],
        racks: &[Vec<Tile>],
        went_out: Option<usize>,
    ) -> GameResult {
        let unplayed: Vec<i32> = racks
            .iter()
            .map(|rack| {
                let points = rack.iter().fold(0u32, |sum, tile| {
                    sum.saturating_add(ruleset.tile_points(*tile))
                });
                i32::try_from(points).unwrap_or(i32::MAX)
            })
            .collect();
        let all_unplayed = unplayed
            .iter()
            .fold(0i32, |sum, points| sum.saturating_add(*points));
        let final_scores: Vec<i32> = scores
            .iter()
            .zip(&unplayed)
            .enumerate()
            .map(|(player, (score, left))| {
                let reduced = score.saturating_sub(*left);
                if went_out == Some(player) {
                    reduced.saturating_add(all_unplayed.saturating_sub(*left))
                } else {
                    reduced
                }
            })
            .collect();
        let best = final_scores
            .iter()
            .zip(scores)
            .map(|(after, before)| (*after, *before))
            .max();
        let winners = final_scores
            .iter()
            .zip(scores)
            .enumerate()
            .filter(|(_, (after, before))| Some((**after, **before)) == best)
            .map(|(player, _)| player)
            .collect();
        GameResult {
            final_scores,
            winners,
            went_out,
        }
    }
}
