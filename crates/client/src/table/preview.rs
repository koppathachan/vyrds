use vyrds_lexicon::WordList;
use vyrds_proto::refusal::{not_started, refusal_for};
use vyrds_rules::{Lexicon, MoveError, Placement, ScoredWord, Tile, evaluate};

use super::refusal::Refusal;
use super::snapshot::Phase;
use super::view::Table;

/// What a placement would give if it were played now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Preview {
    /// The word along the placement's line first, then the crossing words.
    pub words: Vec<ScoredWord>,
    /// The sum of the word scores, plus the all-tiles bonus when earned.
    pub score: u32,
    /// True when every word was looked up in the game's word list. False
    /// when the seat does not hold the list: then every word was taken as
    /// allowed, and the server may still refuse one.
    pub words_checked: bool,
}

/// A lexicon for a seat that holds no word list: it knows every word.
struct EveryWord;

impl Lexicon for EveryWord {
    fn contains(&self, _word: &str) -> bool {
        true
    }
}

impl Table {
    /// Previews a placement by this seat: the words and the score, or the
    /// refusal the server would give, in the server's order. The game must
    /// be running, it must be this seat's turn, the tiles must be in the
    /// rack, and the placement must keep the rules of the board.
    ///
    /// `words` is the word list this seat holds. Only the list the game is
    /// pinned to is used; with any other, or with none, the words are not
    /// checked and the preview says so.
    pub fn preview(
        &self,
        placements: &[Placement],
        words: Option<&WordList>,
    ) -> Result<Preview, Refusal> {
        let snapshot = self.snapshot();
        let refused = |error: MoveError| Refusal::from(&refusal_for(&error));
        match snapshot.phase {
            Phase::Waiting => return Err(Refusal::from(&not_started())),
            Phase::Ended => return Err(refused(MoveError::GameOver)),
            Phase::Active => {}
        }
        if snapshot.to_move != snapshot.seat {
            return Err(refused(MoveError::NotYourTurn {
                to_move: snapshot.to_move,
            }));
        }
        in_rack(&snapshot.rack, placements).map_err(refused)?;

        let pinned = words.filter(|list| list.id() == snapshot.word_list);
        let lexicon: &dyn Lexicon = match pinned {
            Some(list) => list,
            None => &EveryWord,
        };
        let play = evaluate(self.board(), &snapshot.ruleset, placements, lexicon)
            .map_err(|error| refused(MoveError::Placement(error)))?;
        Ok(Preview {
            words: play.words,
            score: play.score,
            words_checked: pinned.is_some(),
        })
    }
}

/// Checks that the rack holds the tiles a placement uses, each rack tile
/// used at most once, as the rules do when the move is played.
fn in_rack(rack: &[Tile], placements: &[Placement]) -> Result<(), MoveError> {
    if placements.len() > rack.len() {
        return Err(MoveError::TooManyTiles);
    }
    let mut left = rack.to_vec();
    for placement in placements {
        let tile = placement.tile.rack_tile();
        let Some(position) = left.iter().position(|held| *held == tile) else {
            return Err(MoveError::NotInRack { tile });
        };
        left.swap_remove(position);
    }
    Ok(())
}
