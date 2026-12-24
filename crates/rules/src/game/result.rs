use crate::board::Tile;
use crate::ruleset::Ruleset;

/// How an ended game came out.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GameResult {
    /// Every player's score after the unplayed tiles were counted.
    pub final_scores: Vec<i32>,
    /// The winner, or every player who shares the win, in index order. A
    /// player who resigned is never among them.
    pub winners: Vec<usize>,
    /// The player who emptied their rack with the bag empty, if any.
    pub went_out: Option<usize>,
    /// The player who resigned, if any.
    pub resigned: Option<usize>,
}

/// What ended a game.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Ending {
    WentOut(usize),
    AllPassed,
    Resigned(usize),
}

impl GameResult {
    /// Counts the unplayed tiles: each player loses the points left in their
    /// rack, and a player who went out gains the points left in all the
    /// other racks. The best final score wins among the players who did not
    /// resign; equal final scores are split by the score before.
    pub(super) fn settle(
        ruleset: &Ruleset,
        scores: &[i32],
        racks: &[Vec<Tile>],
        ending: Ending,
    ) -> GameResult {
        let (went_out, resigned) = match ending {
            Ending::WentOut(player) => (Some(player), None),
            Ending::AllPassed => (None, None),
            Ending::Resigned(player) => (None, Some(player)),
        };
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
        let standings: Vec<(usize, (i32, i32))> = final_scores
            .iter()
            .zip(scores)
            .map(|(after, before)| (*after, *before))
            .enumerate()
            .filter(|(player, _)| resigned != Some(*player))
            .collect();
        let best = standings.iter().map(|(_, standing)| *standing).max();
        let winners = standings
            .iter()
            .filter(|(_, standing)| Some(*standing) == best)
            .map(|(player, _)| *player)
            .collect();
        GameResult {
            final_scores,
            winners,
            went_out,
            resigned,
        }
    }
}
