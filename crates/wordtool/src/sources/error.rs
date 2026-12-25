use thiserror::Error;

/// Why the sources do not make a word list: the file, the one-based line
/// and the reason.
#[derive(Clone, Debug, PartialEq, Eq, Error)]
#[error("{file}: line {line}: {problem}")]
pub struct SourceError {
    pub file: String,
    pub line: usize,
    pub problem: SourceProblem,
}

/// What is wrong with one line of a source file.
#[derive(Clone, Debug, PartialEq, Eq, Error)]
pub enum SourceProblem {
    #[error("{text:?} is not one word of the letters A to Z")]
    NotAWord { text: String },
    #[error("the addition {word} has {letters} letters; a word has 2 to 15")]
    AdditionLength { word: String, letters: usize },
    #[error("the addition {word} is already in the base list")]
    AdditionInBase { word: String },
    #[error("the removal {word} is in neither the base list nor the additions")]
    RemovalUnknown { word: String },
    #[error("{word} is in the additions and in the removals")]
    InBothFiles { word: String },
    #[error("{word} is already on line {first_line}")]
    Repeated { word: String, first_line: usize },
}
