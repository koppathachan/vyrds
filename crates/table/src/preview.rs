use vyrds_lexicon::WordList;
use vyrds_proto::Message;
use vyrds_proto::convert::ConvertError;
use vyrds_proto::refusal::{malformed, not_started, refusal_for};
use vyrds_proto::v1;
use vyrds_rules::{Lexicon, Move, MoveError, Placement, ScoredWord, Tile, evaluate};

use crate::refusal::Refusal;
use crate::snapshot::Phase;
use crate::view::Table;

/// What a placement would give if it were played now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Preview {
    /// The word along the placement's line first, then the crossing words.
    pub words: Vec<ScoredWord>,
    /// The sum of the word scores, plus the all-tiles bonus when earned.
    pub score: u32,
    /// True when every word was looked up in the game's word list. False
    /// when the seat does not hold the list: then every word was taken as
    /// allowed, and the referee may still refuse one.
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
    /// refusal the referee would give, in the referee's order. The game
    /// must be running, it must be this seat's turn, the tiles must be in
    /// the rack, and the placement must keep the rules of the board.
    ///
    /// `words` is the word list this seat holds. Only the list the game is
    /// pinned to is used; with any other, or with none, the words are not
    /// checked and the preview says so.
    pub fn preview(
        &self,
        placements: &[Placement],
        words: Option<&WordList>,
    ) -> Result<Preview, Refusal> {
        self.judged(placements, words)
            .map_err(|refusal| Refusal::from(&refusal))
    }

    /// The same preview as the wire contract's `MovePreview` message: the
    /// words and the score, or the refusal alone.
    pub fn preview_message(
        &self,
        placements: &[Placement],
        words: Option<&WordList>,
    ) -> v1::MovePreview {
        match self.judged(placements, words) {
            Ok(preview) => given(&preview),
            Err(refusal) => refused(refusal),
        }
    }

    /// Previews a move given as the bytes of a `Move` message and gives the
    /// bytes of the `MovePreview` message, so a bridge carries both without
    /// reading them.
    ///
    /// Only a placement is previewed. Bytes that are no move, a move with
    /// no kind, an exchange, a pass, a resignation and a placement that is
    /// no placement of the rules each give a preview whose refusal has the
    /// reason `MALFORMED`.
    pub fn preview_bytes(&self, mv: &[u8], words: Option<&WordList>) -> Vec<u8> {
        let preview = match placements_of(mv) {
            Ok(placements) => self.preview_message(&placements, words),
            Err(error) => refused(malformed(&error)),
        };
        preview.encode_to_vec()
    }

    /// The one judgement every preview is built on, with the refusal as the
    /// wire carries it.
    fn judged(
        &self,
        placements: &[Placement],
        words: Option<&WordList>,
    ) -> Result<Preview, v1::MoveRefusal> {
        let snapshot = self.snapshot();
        let refused = |error: MoveError| refusal_for(&error);
        match snapshot.phase {
            Phase::Waiting => return Err(not_started()),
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

/// The placements of a move given as the bytes of its message.
fn placements_of(mv: &[u8]) -> Result<Vec<Placement>, ConvertError> {
    let message = v1::Move::decode(mv).map_err(|_| ConvertError::UnreadableMove)?;
    match Move::try_from(&message)? {
        Move::Place(placements) => Ok(placements),
        Move::Exchange(_) | Move::Pass | Move::Resign => Err(ConvertError::NotAPlacement),
    }
}

/// A preview as its message. A word whose cell does not fit the wire makes
/// the preview a refusal.
fn given(preview: &Preview) -> v1::MovePreview {
    let words: Result<Vec<v1::ScoredWord>, ConvertError> =
        preview.words.iter().map(v1::ScoredWord::try_from).collect();
    match words {
        Ok(words) => v1::MovePreview {
            words,
            score: preview.score,
            words_checked: preview.words_checked,
            refusal: None,
        },
        Err(error) => refused(malformed(&error)),
    }
}

/// The preview of a move that would be refused: the refusal and nothing
/// else.
fn refused(refusal: v1::MoveRefusal) -> v1::MovePreview {
    v1::MovePreview {
        refusal: Some(refusal),
        ..v1::MovePreview::default()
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
