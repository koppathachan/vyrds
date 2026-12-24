use super::result::Ending;
use super::{GameResult, Move, MoveError, Outcome, ReplayError, StartError};
use crate::bag::{Bag, Seed};
use crate::board::{Board, Placement, Tile};
use crate::lexicon::Lexicon;
use crate::ruleset::Ruleset;
use crate::scoring::evaluate;

const MIN_PLAYERS: usize = 2;
const MAX_PLAYERS: usize = 4;
const PASS_ROUNDS_TO_END: usize = 2;

/// A whole game: board, racks, bag, scores and whose turn it is.
///
/// It is a plain value. Two games are equal when every part is equal, the
/// position of the bag's generator and the count of passes included.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Game {
    ruleset: Ruleset,
    board: Board,
    racks: Vec<Vec<Tile>>,
    bag: Bag,
    scores: Vec<i32>,
    to_move: usize,
    passes: usize,
    result: Option<GameResult>,
}

impl Game {
    /// Starts a game for two to four players: the bag is ordered from the
    /// seed, each player draws a full rack in player order, and player 0 is
    /// to move.
    pub fn new(ruleset: Ruleset, players: usize, seed: Seed) -> Result<Game, StartError> {
        if !(MIN_PLAYERS..=MAX_PLAYERS).contains(&players) {
            return Err(StartError::PlayerCount { players });
        }
        let tiles = ruleset.tile_count();
        let needed = players.saturating_mul(ruleset.rack_size());
        if tiles < needed {
            return Err(StartError::TooFewTiles { tiles, needed });
        }
        let mut bag = Bag::new(&ruleset, &seed);
        let racks = (0..players)
            .map(|_| bag.draw(ruleset.rack_size()))
            .collect();
        Ok(Game {
            board: Board::empty(&ruleset),
            ruleset,
            racks,
            bag,
            scores: vec![0; players],
            to_move: 0,
            passes: 0,
            result: None,
        })
    }

    /// Plays one move for one player, or refuses it and changes nothing.
    ///
    /// The checks run in this order: the game is not over, the player is in
    /// the game, it is that player's turn, the tiles are in the rack, and
    /// last the rules of the move itself. A resignation needs only the first
    /// two: any player of a running game may resign, whoever's turn it is.
    pub fn apply(
        &mut self,
        player: usize,
        mv: &Move,
        lexicon: &dyn Lexicon,
    ) -> Result<Outcome, MoveError> {
        if self.result.is_some() {
            return Err(MoveError::GameOver);
        }
        let Some(rack) = self.racks.get(player) else {
            return Err(MoveError::NoSuchPlayer { player });
        };
        let outcome = match mv {
            Move::Resign => {
                self.finish(Ending::Resigned(player));
                return Ok(Outcome::Resigned);
            }
            _ if player != self.to_move => {
                return Err(MoveError::NotYourTurn {
                    to_move: self.to_move,
                });
            }
            Move::Place(placements) => {
                let kept = without(rack, placements.iter().map(|p| p.tile.rack_tile()))?;
                self.place(player, placements, kept, lexicon)?
            }
            Move::Exchange(tiles) => {
                if tiles.is_empty() {
                    return Err(MoveError::ExchangeEmpty);
                }
                let kept = without(rack, tiles.iter().copied())?;
                self.exchange(player, tiles, kept)?
            }
            Move::Pass => self.pass(),
        };
        self.to_move = (self.to_move + 1) % self.racks.len();
        Ok(outcome)
    }

    /// Rebuilds a game from its seed and the moves it accepted, by applying
    /// them in order to a fresh game. A refused move stops the replay.
    pub fn replay(
        ruleset: Ruleset,
        players: usize,
        seed: Seed,
        moves: &[(usize, Move)],
        lexicon: &dyn Lexicon,
    ) -> Result<Game, ReplayError> {
        let mut game = Game::new(ruleset, players, seed)?;
        for (index, (player, mv)) in moves.iter().enumerate() {
            game.apply(*player, mv, lexicon)
                .map_err(|error| ReplayError::Move { index, error })?;
        }
        Ok(game)
    }

    pub fn ruleset(&self) -> &Ruleset {
        &self.ruleset
    }

    pub fn board(&self) -> &Board {
        &self.board
    }

    /// A player's rack, or `None` when the game has no such player.
    pub fn rack(&self, player: usize) -> Option<&[Tile]> {
        self.racks.get(player).map(Vec::as_slice)
    }

    /// The tiles left in the bag, front first.
    pub fn bag(&self) -> &[Tile] {
        self.bag.tiles()
    }

    /// The scores from play, one per player. The unplayed tiles of an ended
    /// game are counted in [`GameResult::final_scores`], not here.
    pub fn scores(&self) -> &[i32] {
        &self.scores
    }

    /// The player whose turn it is. It means nothing once the game has ended.
    pub fn to_move(&self) -> usize {
        self.to_move
    }

    pub fn players(&self) -> usize {
        self.racks.len()
    }

    /// The result, once the game has ended.
    pub fn result(&self) -> Option<&GameResult> {
        self.result.as_ref()
    }

    fn place(
        &mut self,
        player: usize,
        placements: &[Placement],
        kept: Vec<Tile>,
        lexicon: &dyn Lexicon,
    ) -> Result<Outcome, MoveError> {
        let play = evaluate(&self.board, &self.ruleset, placements, lexicon)?;
        let mut board = self.board.clone();
        for placement in placements {
            board.put(&self.ruleset, *placement)?;
        }
        let gained = i32::try_from(play.score).unwrap_or(i32::MAX);

        self.board = board;
        let mut rack = kept;
        let drawn = self
            .bag
            .draw(self.ruleset.rack_size().saturating_sub(rack.len()));
        rack.extend_from_slice(&drawn);
        let went_out = rack.is_empty();
        self.set_rack(player, rack);
        if let Some(score) = self.scores.get_mut(player) {
            *score = score.saturating_add(gained);
        }
        self.passes = 0;
        if went_out {
            self.finish(Ending::WentOut(player));
        }
        Ok(Outcome::Placed {
            play,
            drawn: drawn.len(),
        })
    }

    fn exchange(
        &mut self,
        player: usize,
        returned: &[Tile],
        kept: Vec<Tile>,
    ) -> Result<Outcome, MoveError> {
        let needed = self.ruleset.rack_size();
        if self.bag.len() < needed {
            return Err(MoveError::BagTooLow {
                bag: self.bag.len(),
                needed,
            });
        }

        let mut rack = kept;
        rack.extend(self.bag.draw(returned.len()));
        self.set_rack(player, rack);
        self.bag.put_back(returned);
        self.passes = 0;
        Ok(Outcome::Exchanged {
            count: returned.len(),
        })
    }

    fn pass(&mut self) -> Outcome {
        self.passes += 1;
        if self.passes >= PASS_ROUNDS_TO_END * self.racks.len() {
            self.finish(Ending::AllPassed);
        }
        Outcome::Passed
    }

    fn set_rack(&mut self, player: usize, rack: Vec<Tile>) {
        if let Some(slot) = self.racks.get_mut(player) {
            *slot = rack;
        }
    }

    fn finish(&mut self, ending: Ending) {
        self.result = Some(GameResult::settle(
            &self.ruleset,
            &self.scores,
            &self.racks,
            ending,
        ));
    }
}

/// The rack without the tiles a move uses, each rack tile used at most once.
fn without(
    rack: &[Tile],
    used: impl ExactSizeIterator<Item = Tile>,
) -> Result<Vec<Tile>, MoveError> {
    if used.len() > rack.len() {
        return Err(MoveError::TooManyTiles);
    }
    let mut kept = rack.to_vec();
    for tile in used {
        let Some(position) = kept.iter().position(|held| *held == tile) else {
            return Err(MoveError::NotInRack { tile });
        };
        kept.remove(position);
    }
    Ok(kept)
}
