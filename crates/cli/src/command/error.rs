use thiserror::Error;

/// Why a typed line is not a command.
#[derive(Clone, Debug, PartialEq, Eq, Error)]
pub enum CommandError {
    #[error("nothing was typed; type a command, or help")]
    Empty,
    #[error("{keyword:?} is not a command; type help")]
    Unknown { keyword: String },
    #[error("place needs a cell, a direction and a word, as in: place F8 across HORN")]
    PlaceUsage,
    #[error("{name:?} is not a cell; a cell is a column letter and a row number, as in H8")]
    BadCell { name: String },
    #[error("{direction:?} is not a direction; type across or down")]
    BadDirection { direction: String },
    #[error("a word holds letters only, and {symbol:?} is not one")]
    BadLetter { symbol: char },
    #[error("exchange needs the tiles to swap, as in: exchange AE?")]
    ExchangeUsage,
    #[error("{symbol:?} is not a tile; type letters, and ? for a blank")]
    BadTile { symbol: char },
    #[error("{keyword} takes nothing after it")]
    Extra { keyword: String },
}
