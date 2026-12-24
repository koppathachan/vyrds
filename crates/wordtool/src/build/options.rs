use std::ffi::OsString;
use std::path::PathBuf;

use vyrds_lexicon::identity::version_from_text;

use super::OptionsError;

/// The text `--help` prints.
pub const USAGE: &str = "\
vyrds-wordtool: builds a compiled Vyrds word list from its three source files

Usage: vyrds-wordtool build [options]

  --base <path>        the base list, one word per line, quoted or not
  --additions <path>   the words Vyrds adds, one per line
  --removals <path>    the words Vyrds takes out, one per line
  --version <number>   the version of the list that is built
  --out <path>         the compiled list; its hash goes to <path>.sha256
  --help               show this text

Every option but --help is needed.
";

/// What a build reads and writes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BuildOptions {
    pub base: PathBuf,
    pub additions: PathBuf,
    pub removals: PathBuf,
    pub version: u32,
    pub out: PathBuf,
}

/// What the command line asks for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Invocation {
    Help,
    Build(BuildOptions),
}

/// Reads the arguments after the program name. A repeated option keeps its
/// last value.
pub fn parse<A>(args: A) -> Result<Invocation, OptionsError>
where
    A: IntoIterator,
    A::Item: Into<OsString>,
{
    let mut args = args.into_iter().map(Into::into);
    let command = args.next().ok_or(OptionsError::NoCommand)?;
    match command.to_str() {
        Some("--help") => return Ok(Invocation::Help),
        Some("build") => {}
        _ => {
            return Err(OptionsError::UnknownCommand {
                command: command.to_string_lossy().into_owned(),
            });
        }
    }

    let mut base = None;
    let mut additions = None;
    let mut removals = None;
    let mut version = None;
    let mut out = None;
    while let Some(arg) = args.next() {
        match arg.to_str() {
            Some("--help") => return Ok(Invocation::Help),
            Some("--base") => base = Some(PathBuf::from(value("--base", &mut args)?)),
            Some("--additions") => {
                additions = Some(PathBuf::from(value("--additions", &mut args)?));
            }
            Some("--removals") => removals = Some(PathBuf::from(value("--removals", &mut args)?)),
            Some("--out") => out = Some(PathBuf::from(value("--out", &mut args)?)),
            Some("--version") => {
                let text = value("--version", &mut args)?;
                let number = text.to_str().and_then(version_from_text);
                version = Some(number.ok_or_else(|| OptionsError::BadVersion {
                    value: text.to_string_lossy().into_owned(),
                })?);
            }
            _ => {
                return Err(OptionsError::UnknownOption {
                    option: arg.to_string_lossy().into_owned(),
                });
            }
        }
    }
    let missing = |option| OptionsError::MissingOption { option };
    Ok(Invocation::Build(BuildOptions {
        base: base.ok_or(missing("--base"))?,
        additions: additions.ok_or(missing("--additions"))?,
        removals: removals.ok_or(missing("--removals"))?,
        version: version.ok_or(missing("--version"))?,
        out: out.ok_or(missing("--out"))?,
    }))
}

fn value(
    option: &'static str,
    args: &mut impl Iterator<Item = OsString>,
) -> Result<OsString, OptionsError> {
    args.next().ok_or(OptionsError::MissingValue { option })
}
