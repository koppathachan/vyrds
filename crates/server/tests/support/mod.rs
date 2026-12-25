#![allow(
    dead_code,
    clippy::unwrap_used,
    clippy::expect_used,
    reason = "shared test helpers"
)]

pub mod database;
pub mod desk;
pub mod knocks;
pub mod live;
pub mod world;

use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::time::Duration;

use ed25519_dalek::{Signer, SigningKey};
use prost::Message;
use tempfile::TempDir;
use vyrds_lexicon::{Library, WordList};
use vyrds_proto::signing::{Call, signed_bytes};
use vyrds_proto::v1;
use vyrds_rules::{
    Cell, CellBonus, Game, LetterSpec, Move, PlacedTile, Placement, Ruleset, RulesetSpec, Seed,
    Tile,
};
use vyrds_server::referee::StoredGame;

pub const CLASSIC: &str = "data/classic.json";

/// The compiled word list the repository ships.
pub const SHIPPED_WORDS: &str = "data/words/vyrds-words-1.vwl";

/// The files outside this crate that its tests read. A test reaches them
/// only through [`outside`], so this list cannot drift from what is read.
/// The example settings file names the same two files.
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
        "{path} is not a declared outside path of the vyrds-server tests"
    );
    repo_root().join(path)
}

/// The example settings file this crate ships.
pub fn example_settings() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("vyrds-server.example.toml")
}

pub fn classic() -> Ruleset {
    vyrds_ruleset_file::load(&outside(CLASSIC)).expect("the classic file loads")
}

/// The shipped word list, read once for the whole test program.
pub fn shipped_words() -> WordList {
    static LIST: OnceLock<WordList> = OnceLock::new();
    LIST.get_or_init(|| {
        let bytes = std::fs::read(outside(SHIPPED_WORDS)).expect("the shipped list is read");
        WordList::from_bytes(&bytes).expect("the shipped list is a word list")
    })
    .clone()
}

/// A fresh, empty folder for one test, under Cargo's folder for test files.
/// It is removed when the value is dropped.
pub fn work_folder() -> TempDir {
    tempfile::Builder::new()
        .prefix("vyrds-server-")
        .tempdir_in(env!("CARGO_TARGET_TMPDIR"))
        .expect("the work folder is made")
}

pub fn library(lists: impl IntoIterator<Item = WordList>) -> Library {
    let mut library = Library::new();
    for list in lists {
        library.add(list).expect("the library takes the list");
    }
    library
}

/// A small word list of one version.
pub fn words(version: u32, words: &[&str]) -> WordList {
    WordList::from_words(version, words).expect("the test words make a list")
}

/// A square board with no bonus cell and the given tile set: letter, count
/// and points.
pub fn small_ruleset(
    size: usize,
    tiles: &[(char, u32, u32)],
    blanks: u32,
    rack_size: usize,
) -> Ruleset {
    Ruleset::new(RulesetSpec {
        board: vec![vec![CellBonus { letter: 1, word: 1 }; size]; size],
        letters: tiles
            .iter()
            .map(|&(letter, count, points)| LetterSpec {
                letter,
                count,
                points,
            })
            .collect(),
        blanks,
        rack_size,
        all_tiles_bonus: 0,
    })
    .expect("the test ruleset is valid")
}

/// A 7×7 board, forty tiles that are all `A`, and racks of three: every
/// rack is `AAA` whatever the seed.
pub fn all_a_ruleset() -> Ruleset {
    small_ruleset(7, &[('A', 40, 1)], 0, 3)
}

/// The word list for [`all_a_ruleset`]: `AA` and `AAA` are words, `AAAA`
/// is not.
pub fn all_a_words() -> WordList {
    words(1, &["AA", "AAA"])
}

pub fn letter(row: usize, col: usize, letter: char) -> Placement {
    Placement {
        cell: Cell::new(row, col),
        tile: PlacedTile::Letter(letter),
    }
}

pub fn blank(row: usize, col: usize, stands_for: char) -> Placement {
    Placement {
        cell: Cell::new(row, col),
        tile: PlacedTile::Blank(stands_for),
    }
}

/// `count` tiles of `A` along the centre row, starting at column `col`.
pub fn a_row(ruleset: &Ruleset, col: usize, count: usize) -> Move {
    let row = ruleset.centre().row;
    Move::Place(
        (col..col + count)
            .map(|col| letter(row, col, 'A'))
            .collect(),
    )
}

/// A word along the centre row with its first letter on the centre cell,
/// played from letter tiles.
pub fn across_the_centre(ruleset: &Ruleset, word: &str) -> Move {
    let centre = ruleset.centre();
    Move::Place(
        word.chars()
            .enumerate()
            .map(|(index, character)| letter(centre.row, centre.col + index, character))
            .collect(),
    )
}

/// The longest word of the list that the letter tiles of a rack spell,
/// and of several the first in list order.
pub fn word_in_rack(list: &WordList, rack: &[Tile]) -> Option<String> {
    let spells = |word: &str| {
        let mut left: Vec<Tile> = rack.to_vec();
        word.chars().all(|character| {
            left.iter()
                .position(|tile| *tile == Tile::Letter(character))
                .map(|at| left.swap_remove(at))
                .is_some()
        })
    };
    let mut longest: Option<&str> = None;
    for word in list.words() {
        if word.len() <= rack.len()
            && longest.is_none_or(|held| word.len() > held.len())
            && spells(word)
        {
            longest = Some(word);
        }
    }
    longest.map(str::to_owned)
}

/// The first seed, counting up from all zeroes, whose game satisfies the
/// test. So a test that needs a certain deal finds the same one every run.
pub fn seed_where(ruleset: &Ruleset, players: usize, fits: impl Fn(&Game) -> bool) -> [u8; 32] {
    (0u16..2000)
        .map(|number| {
            let mut seed = [0u8; 32];
            seed[..2].copy_from_slice(&number.to_le_bytes());
            seed
        })
        .find(|seed| {
            let game =
                Game::new(ruleset.clone(), players, Seed(*seed)).expect("the test game starts");
            fits(&game)
        })
        .expect("a seed with the wanted deal exists")
}

/// The game a stored record gives when its seed and moves are replayed
/// with the rules crate alone, outside the server.
pub fn replay_outside(stored: &StoredGame, library: &Library) -> Game {
    let message = v1::Ruleset::decode(stored.ruleset.as_slice()).expect("a ruleset message");
    let ruleset = Ruleset::try_from(&message).expect("a playable ruleset");
    let words = library
        .get(&stored.record.word_list)
        .expect("the pinned list is held");
    let moves: Vec<(usize, Move)> = stored
        .record
        .moves
        .iter()
        .map(|stored| {
            let message = v1::Move::decode(stored.message.as_slice()).expect("a move message");
            (stored.seat, Move::try_from(&message).expect("a move"))
        })
        .collect();
    Game::replay(
        ruleset,
        stored.record.players,
        stored.record.seed,
        &moves,
        words,
    )
    .expect("the stored game replays")
}

pub fn wire_tiles(tiles: &[Tile]) -> Vec<v1::Tile> {
    tiles.iter().copied().map(v1::Tile::from).collect()
}

pub fn wire_move(mv: &Move) -> v1::Move {
    v1::Move::try_from(mv).expect("the move fits the wire")
}

/// One person at one seat: the key made for this game and the name bytes.
#[derive(Clone)]
pub struct Player {
    key: SigningKey,
    pub name: Vec<u8>,
}

impl Player {
    /// A player whose key comes from one number, so a test can name it.
    pub fn numbered(number: u8) -> Player {
        Player {
            key: SigningKey::from_bytes(&[number; 32]),
            name: vec![0xE0, number, 0x1D],
        }
    }

    /// A player with a key no other test and no other run has.
    pub fn fresh() -> Player {
        let mut secret = [0u8; 32];
        getrandom::fill(&mut secret).expect("the system gives random bytes");
        let mut name = vec![0u8; 12];
        getrandom::fill(&mut name).expect("the system gives random bytes");
        Player {
            key: SigningKey::from_bytes(&secret),
            name,
        }
    }

    pub fn named(mut self, name: &[u8]) -> Player {
        self.name = name.to_vec();
        self
    }

    pub fn public_key(&self) -> [u8; 32] {
        self.key.verifying_key().to_bytes()
    }

    /// The signature of this player's key over a call's signed bytes.
    pub fn signature(&self, call: Call, payload: &[u8]) -> Vec<u8> {
        self.key
            .sign(&signed_bytes(call, payload))
            .to_bytes()
            .to_vec()
    }

    /// A body as this player sends it for a call: encoded and signed.
    pub fn signed<B: Message>(&self, call: Call, body: &B) -> v1::SignedPayload {
        let payload = body.encode_to_vec();
        v1::SignedPayload {
            signature: self.signature(call, &payload),
            payload,
        }
    }

    pub fn join(&self, game_id: &[u8], join_secret: &[u8]) -> v1::SignedPayload {
        self.signed(
            Call::JoinGame,
            &v1::JoinGameBody {
                game_id: game_id.to_vec(),
                join_secret: join_secret.to_vec(),
                public_key: self.public_key().to_vec(),
                name: self.name.clone(),
            },
        )
    }

    pub fn make_move(
        &self,
        game_id: &[u8],
        seat: usize,
        move_number: usize,
        mv: &Move,
    ) -> v1::SignedPayload {
        self.move_message(game_id, seat, move_number, Some(wire_move(mv)))
    }

    /// A move as any message, well-formed or not.
    pub fn move_message(
        &self,
        game_id: &[u8],
        seat: usize,
        move_number: usize,
        message: Option<v1::Move>,
    ) -> v1::SignedPayload {
        self.signed(
            Call::MakeMove,
            &v1::MakeMoveBody {
                game_id: game_id.to_vec(),
                seat: number(seat),
                move_number: number(move_number),
                r#move: message,
            },
        )
    }

    pub fn sync(&self, game_id: &[u8], seat: usize) -> v1::SignedPayload {
        self.signed(
            Call::SyncGame,
            &v1::SyncGameBody {
                game_id: game_id.to_vec(),
                seat: number(seat),
            },
        )
    }

    pub fn watch(&self, game_id: &[u8], seat: usize) -> v1::SignedPayload {
        self.signed(
            Call::WatchGame,
            &v1::WatchGameBody {
                game_id: game_id.to_vec(),
                seat: number(seat),
            },
        )
    }

    pub fn knock_handle(&self, game_id: &[u8], seat: usize, handle: &[u8]) -> v1::SignedPayload {
        self.signed(
            Call::SetKnockHandle,
            &v1::SetKnockHandleBody {
                game_id: game_id.to_vec(),
                seat: number(seat),
                handle: handle.to_vec(),
            },
        )
    }
}

pub fn number(value: usize) -> u32 {
    u32::try_from(value).expect("a small number")
}

pub fn index(value: u32) -> usize {
    usize::try_from(value).expect("a small number")
}

/// The reason of a refusal, or `None` when the move was not refused.
pub fn reason(answer: &v1::MakeMoveResponse) -> Option<v1::MoveRefusalReason> {
    answer
        .refusal
        .as_ref()
        .map(|refusal| v1::MoveRefusalReason::try_from(refusal.reason).expect("a known reason"))
}

pub fn state(view: &v1::GameView) -> v1::GameState {
    v1::GameState::try_from(view.state).expect("a known state")
}

/// The same path with no `..` step left in it.
pub fn straightened(path: &Path) -> PathBuf {
    path.canonicalize().expect("the path leads to a file")
}

/// The bytes of the first PEM block of a text.
pub fn pem_bytes(pem: &str) -> Vec<u8> {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut bits = 0u32;
    let mut held = 0;
    let mut bytes = Vec::new();
    for symbol in pem
        .lines()
        .skip_while(|line| !line.starts_with("-----BEGIN"))
        .skip(1)
        .take_while(|line| !line.starts_with("-----END"))
        .flat_map(str::bytes)
        .filter(|symbol| *symbol != b'=')
    {
        let value = ALPHABET
            .iter()
            .position(|known| *known == symbol)
            .expect("a base64 symbol");
        bits = (bits << 6) | u32::try_from(value).expect("a small number");
        held += 6;
        if held >= 8 {
            held -= 8;
            bytes.push(u8::try_from((bits >> held) & 0xFF).expect("one byte"));
        }
    }
    bytes
}

/// True when `needle` is somewhere in `haystack`.
pub fn holds(haystack: &[u8], needle: &[u8]) -> bool {
    !needle.is_empty()
        && haystack
            .windows(needle.len())
            .any(|window| window == needle)
}
