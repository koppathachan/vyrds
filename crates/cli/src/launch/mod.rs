//! From the command line to a played game: the options, the files they
//! name, the seed, and then the table.

mod error;
mod options;

use std::ffi::OsString;
use std::io::{BufRead, Write};

use vyrds_rules::Seed;

use crate::{ruleset_file, table, word_list};

pub use error::{LaunchError, OptionsError};
pub use options::{
    DEFAULT_PLAYERS, DEFAULT_RULESET, DEFAULT_WORDS, Invocation, Options, USAGE, parse,
};

/// Runs the terminal game: reads the options, loads the ruleset and the
/// word list, takes the seed from `--seed` or from the operating system, and
/// plays one game over `input` and `output`.
pub fn run<A, R, W>(args: A, input: R, mut output: W) -> Result<(), LaunchError>
where
    A: IntoIterator,
    A::Item: Into<OsString>,
    R: BufRead,
    W: Write,
{
    let options = match parse(args)? {
        Invocation::Help => {
            return output
                .write_all(USAGE.as_bytes())
                .map_err(LaunchError::Output);
        }
        Invocation::Play(options) => options,
    };
    let ruleset = ruleset_file::load(&options.ruleset)?;
    let words = word_list::load(&options.words)?;
    let seed = match options.seed {
        Some(seed) => seed,
        None => random_seed()?,
    };
    table::play(
        ruleset,
        options.players,
        seed,
        &words,
        words.identity(),
        input,
        output,
    )?;
    Ok(())
}

fn random_seed() -> Result<Seed, LaunchError> {
    let mut bytes = [0u8; 32];
    getrandom::fill(&mut bytes).map_err(LaunchError::Seed)?;
    Ok(Seed(bytes))
}
