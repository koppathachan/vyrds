use std::ffi::OsString;
use std::path::PathBuf;

use vyrds_rules::Seed;

use super::OptionsError;

pub const DEFAULT_RULESET: &str = "data/classic.json";
pub const DEFAULT_WORDS: &str = "data/words/vyrds-words-1.vwl";
pub const DEFAULT_PLAYERS: usize = 2;

/// The text `--help` prints.
pub const USAGE: &str = "\
vyrds: a tile word game for two to four people at one terminal

Usage: vyrds [options]

  --players <2|3|4>   how many people play (default 2)
  --ruleset <path>    the ruleset file (default data/classic.json)
  --words <path>      the word list: a compiled list, or text with one word per
                      line (default data/words/vyrds-words-1.vwl)
  --seed <hex>        64 hex digits that fix the order of the bag (default: random)
  --help              show this text

In the game, type help to see the commands.
";

/// How a game is to be started.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Options {
    /// The seed from `--seed`; `None` asks for a random one.
    pub seed: Option<Seed>,
    pub ruleset: PathBuf,
    pub words: PathBuf,
    pub players: usize,
}

impl Default for Options {
    fn default() -> Options {
        Options {
            seed: None,
            ruleset: PathBuf::from(DEFAULT_RULESET),
            words: PathBuf::from(DEFAULT_WORDS),
            players: DEFAULT_PLAYERS,
        }
    }
}

/// What the command line asks for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Invocation {
    Help,
    Play(Options),
}

/// Reads the arguments after the program name. A repeated option keeps its
/// last value.
pub fn parse<A>(args: A) -> Result<Invocation, OptionsError>
where
    A: IntoIterator,
    A::Item: Into<OsString>,
{
    let mut options = Options::default();
    let mut args = args.into_iter().map(Into::into);
    while let Some(arg) = args.next() {
        match arg.to_str() {
            Some("--help") => return Ok(Invocation::Help),
            Some("--ruleset") => options.ruleset = PathBuf::from(value("--ruleset", &mut args)?),
            Some("--words") => options.words = PathBuf::from(value("--words", &mut args)?),
            Some("--seed") => {
                let text = value("--seed", &mut args)?;
                let seed = text.to_str().and_then(seed_from_hex);
                options.seed = Some(seed.ok_or(OptionsError::BadSeed)?);
            }
            Some("--players") => {
                let text = value("--players", &mut args)?;
                options.players = match text.to_str() {
                    Some("2") => 2,
                    Some("3") => 3,
                    Some("4") => 4,
                    _ => {
                        return Err(OptionsError::BadPlayers {
                            value: text.to_string_lossy().into_owned(),
                        });
                    }
                };
            }
            _ => {
                return Err(OptionsError::UnknownOption {
                    option: arg.to_string_lossy().into_owned(),
                });
            }
        }
    }
    Ok(Invocation::Play(options))
}

fn value(
    option: &'static str,
    args: &mut impl Iterator<Item = OsString>,
) -> Result<OsString, OptionsError> {
    args.next().ok_or(OptionsError::MissingValue { option })
}

fn seed_from_hex(text: &str) -> Option<Seed> {
    let mut bytes = [0u8; 32];
    let (pairs, rest) = text.as_bytes().as_chunks::<2>();
    if pairs.len() != bytes.len() || !rest.is_empty() {
        return None;
    }
    for (byte, pair) in bytes.iter_mut().zip(pairs) {
        let [high, low] = pair.map(|digit| char::from(digit).to_digit(16));
        *byte = u8::try_from(high? * 16 + low?).ok()?;
    }
    Some(Seed(bytes))
}
