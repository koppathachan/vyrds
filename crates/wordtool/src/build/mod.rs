//! The `build` command: three source files in, a compiled word list and its
//! hash file out.

mod error;
mod options;

use std::ffi::OsString;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use vyrds_lexicon::{ListId, WordList};

use crate::sources::{self, Source};

pub use error::{BuildError, OptionsError};
pub use options::{BuildOptions, Invocation, USAGE, parse};

/// What is added to the name of a compiled list to name its hash file.
pub const HASH_FILE_SUFFIX: &str = ".sha256";

/// A list made from sources, and how many base words were left out as too
/// short or too long.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Built {
    pub list: WordList,
    pub dropped: usize,
}

/// Makes the list of a version from the three source texts. The same texts
/// and version give the same list, with the same file, every time.
pub fn compile(
    version: u32,
    base: Source<'_>,
    additions: Source<'_>,
    removals: Source<'_>,
) -> Result<Built, BuildError> {
    let words = sources::read(base, additions, removals)?;
    Ok(Built {
        list: WordList::from_words(version, &words.words)?,
        dropped: words.dropped,
    })
}

/// The path of the hash file that sits beside a compiled list.
pub fn hash_file_path(list_path: &Path) -> PathBuf {
    let mut path = list_path.as_os_str().to_owned();
    path.push(HASH_FILE_SUFFIX);
    PathBuf::from(path)
}

/// The one line of a hash file, as `shasum -a 256 -c` reads it when run in
/// the folder of the list: the hash, two spaces and the file name.
pub fn hash_file_line(id: &ListId, file_name: &str) -> String {
    format!("{}  {file_name}\n", id.hash_hex())
}

/// Reads the three source files, and writes the compiled list and its hash
/// file.
pub fn build(options: &BuildOptions) -> Result<Built, BuildError> {
    let file_name = options
        .out
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or_else(|| BuildError::OutName {
            path: options.out.clone(),
        })?;
    let base = read(&options.base)?;
    let additions = read(&options.additions)?;
    let removals = read(&options.removals)?;
    let base_label = options.base.to_string_lossy();
    let additions_label = options.additions.to_string_lossy();
    let removals_label = options.removals.to_string_lossy();

    let built = compile(
        options.version,
        Source {
            label: &base_label,
            text: &base,
        },
        Source {
            label: &additions_label,
            text: &additions,
        },
        Source {
            label: &removals_label,
            text: &removals,
        },
    )?;

    write(&options.out, built.list.as_bytes())?;
    write(
        &hash_file_path(&options.out),
        hash_file_line(&built.list.id(), file_name).as_bytes(),
    )?;
    Ok(built)
}

/// Runs the tool: reads the command line, builds, and prints the word
/// count, the dropped count, the size of the compiled list and its identity.
pub fn run<A, W>(args: A, mut output: W) -> Result<(), BuildError>
where
    A: IntoIterator,
    A::Item: Into<OsString>,
    W: Write,
{
    let options = match parse(args)? {
        Invocation::Help => {
            return output
                .write_all(USAGE.as_bytes())
                .map_err(BuildError::Output);
        }
        Invocation::Build(options) => options,
    };
    let built = build(&options)?;
    writeln!(
        output,
        "words: {}\ndropped: {}\nbytes: {}\nidentity: {}",
        built.list.len(),
        built.dropped,
        built.list.as_bytes().len(),
        built.list.id()
    )
    .map_err(BuildError::Output)
}

fn read(path: &Path) -> Result<String, BuildError> {
    fs::read_to_string(path).map_err(|cause| BuildError::Unreadable {
        path: path.to_owned(),
        cause,
    })
}

fn write(path: &Path, bytes: &[u8]) -> Result<(), BuildError> {
    fs::write(path, bytes).map_err(|cause| BuildError::Unwritable {
        path: path.to_owned(),
        cause,
    })
}
