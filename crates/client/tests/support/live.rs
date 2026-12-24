//! A real server in a temporary folder, and a search for a placement a
//! seat can play. Only the full-path test uses this.

use std::collections::BTreeSet;
use std::future::Future;
use std::path::{Path, PathBuf};
use std::time::Duration;

use tempfile::TempDir;
use tokio_stream::StreamExt;
use vyrds_client::table::Preview;
use vyrds_client::{MoveOutcome, Phase, Session, Watch};
use vyrds_rules::{Cell, PlacedTile, Placement, Tile};
use vyrds_server::{Running, Settings, TlsSettings, dev_cert};

pub const CLASSIC: &str = "data/classic.json";

/// The compiled word list the repository ships.
pub const SHIPPED_WORDS: &str = "data/words/vyrds-words-1.vwl";

/// The files outside this crate that its tests read. A test reaches them
/// only through [`outside`], so this list cannot drift from what is read.
const OUTSIDE_PATHS: [&str; 2] = [CLASSIC, SHIPPED_WORDS];

/// How long a test waits for something that must happen.
pub const PATIENCE: Duration = Duration::from_secs(20);

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .expect("the crate sits two folders below the repository root")
        .to_owned()
}

/// The full path of a declared file outside this crate.
pub fn outside(path: &str) -> PathBuf {
    assert!(
        OUTSIDE_PATHS.contains(&path),
        "{path} is not a declared outside path of the vyrds-client tests"
    );
    repo_root().join(path)
}

pub async fn in_time<T>(what: impl Future<Output = T>) -> T {
    tokio::time::timeout(PATIENCE, what)
        .await
        .expect("the server answers in time")
}

/// A server that listens on a free loopback port, with its data in a
/// folder that is removed when this is dropped.
pub struct Live {
    pub running: Running,
    /// Where a client reaches it: `https://127.0.0.1:<port>`.
    pub address: String,
    /// The one certificate a client is to trust.
    pub certificate_pem: String,
    folder: TempDir,
}

/// Starts a server with a certificate made for it, the classic ruleset and
/// the shipped word list, and no knock target.
pub async fn start() -> Live {
    let folder = tempfile::Builder::new()
        .prefix("vyrds-client-")
        .tempdir_in(env!("CARGO_TARGET_TMPDIR"))
        .expect("the work folder is made");
    let made = dev_cert::write(&folder.path().join("tls"), &[]).expect("the certificate is made");
    let certificate_pem =
        std::fs::read_to_string(&made.certificate).expect("the certificate is read");
    let settings = Settings {
        listen: "127.0.0.1:0".parse().expect("a loopback address"),
        data_dir: folder.path().join("data"),
        ruleset: outside(CLASSIC),
        word_lists: vec![outside(SHIPPED_WORDS)],
        max_games: 10,
        tls: TlsSettings {
            certificate: made.certificate,
            private_key: made.private_key,
        },
        knock: None,
    };
    let running = vyrds_server::start(settings, None)
        .await
        .expect("the server starts");
    let address = format!("https://{}", running.address());
    Live {
        running,
        address,
        certificate_pem,
        folder,
    }
}

/// The next snapshot of each watcher, which must be the game after
/// `outcome`: both seats follow the move, whoever made it.
pub async fn both_see(watchers: &mut [(&Session, &mut Watch); 2], outcome: &MoveOutcome) {
    let after = outcome.snapshot();
    for (session, watch) in watchers.iter_mut() {
        let seen = in_time(watch.next())
            .await
            .expect("the watch goes on")
            .expect("the view is read");
        assert_eq!(seen.move_number, after.move_number);
        assert_eq!(seen.last_move, after.last_move);
        assert_eq!(seen.board, after.board);
        assert_eq!(seen.seats, after.seats);
        assert_eq!(seen.seat, session.seat());
        assert_eq!(session.snapshot(), seen);
    }
}

/// The most tiles a searched placement puts down.
const MOST_TILES: usize = 3;

/// Looks for a placement the seat can play now, by trying arrangements of
/// its rack through the session's own preview: on an empty board along the
/// centre row from the centre on, otherwise through or beside a tile on
/// the board. It gives the first placement the preview accepts, or `None`
/// once `budget` previews were refused. Blanks are left in the rack.
pub fn find_placement(session: &Session, budget: usize) -> Option<(Vec<Placement>, Preview)> {
    let snapshot = session.snapshot();
    if snapshot.phase != Phase::Active || snapshot.to_move != snapshot.seat {
        return None;
    }
    let letters: Vec<char> = snapshot
        .rack
        .iter()
        .filter_map(|tile| match tile {
            Tile::Letter(letter) => Some(*letter),
            Tile::Blank => None,
        })
        .collect();
    let taken: BTreeSet<Cell> = snapshot.board.iter().map(|tile| tile.cell).collect();
    let (rows, cols) = (snapshot.ruleset.rows(), snapshot.ruleset.cols());
    let free = |cell: &Cell| cell.row < rows && cell.col < cols && !taken.contains(cell);

    let mut lines: BTreeSet<Vec<Cell>> = BTreeSet::new();
    if taken.is_empty() {
        let centre = snapshot.ruleset.centre();
        for tiles in 2..=MOST_TILES + 1 {
            lines.insert(
                (0..tiles)
                    .map(|step| Cell::new(centre.row, centre.col + step))
                    .collect(),
            );
        }
    }
    for anchor in &taken {
        for across in [true, false] {
            let before: Vec<Cell> = (1..=MOST_TILES)
                .filter_map(|step| back(*anchor, across, step))
                .filter(|cell| free(cell))
                .collect();
            let after: Vec<Cell> = (1..=MOST_TILES)
                .map(|step| forth(*anchor, across, step))
                .filter(|cell| free(cell))
                .collect();
            for tiles in 1..=MOST_TILES {
                for leading in 0..=tiles {
                    let (Some(head), Some(tail)) =
                        (before.get(..leading), after.get(..tiles - leading))
                    else {
                        continue;
                    };
                    let mut line: Vec<Cell> = head.iter().chain(tail).copied().collect();
                    line.sort();
                    lines.insert(line);
                }
            }
        }
    }

    let mut left = budget;
    let mut by_length: Vec<Vec<Cell>> = lines.into_iter().collect();
    by_length.sort_by_key(|line| std::cmp::Reverse(line.len()));
    for line in by_length {
        let mut chosen = Vec::with_capacity(line.len());
        let mut used = vec![false; letters.len()];
        if let Some(found) = arrange(session, &line, &letters, &mut used, &mut chosen, &mut left) {
            return Some(found);
        }
        if left == 0 {
            return None;
        }
    }
    None
}

fn back(cell: Cell, across: bool, steps: usize) -> Option<Cell> {
    if across {
        Some(Cell::new(cell.row, cell.col.checked_sub(steps)?))
    } else {
        Some(Cell::new(cell.row.checked_sub(steps)?, cell.col))
    }
}

fn forth(cell: Cell, across: bool, steps: usize) -> Cell {
    if across {
        Cell::new(cell.row, cell.col + steps)
    } else {
        Cell::new(cell.row + steps, cell.col)
    }
}

/// Tries every way to put rack letters on the cells of a line, in order.
fn arrange(
    session: &Session,
    line: &[Cell],
    letters: &[char],
    used: &mut [bool],
    chosen: &mut Vec<Placement>,
    left: &mut usize,
) -> Option<(Vec<Placement>, Preview)> {
    let Some(cell) = line.get(chosen.len()) else {
        if *left == 0 {
            return None;
        }
        *left -= 1;
        return session
            .preview(chosen)
            .ok()
            .map(|preview| (chosen.clone(), preview));
    };
    for index in 0..letters.len() {
        if used[index] || *left == 0 {
            continue;
        }
        used[index] = true;
        chosen.push(Placement {
            cell: *cell,
            tile: PlacedTile::Letter(letters[index]),
        });
        let found = arrange(session, line, letters, used, chosen, left);
        chosen.pop();
        used[index] = false;
        if found.is_some() {
            return found;
        }
    }
    None
}
