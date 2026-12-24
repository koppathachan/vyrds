//! Generated games for the property tests: a seeded case generator and a
//! player that makes legal moves. There is no shrinking; a failure names the
//! case seed, and `Case::new(seed)` builds that case again.

use std::panic::{AssertUnwindSafe, catch_unwind};

use vyrds_rules::{
    Cell, CellBonus, Game, LetterSpec, Move, Outcome, PlacedTile, Placement, Ruleset, RulesetSpec,
    Seed, Tile, evaluate,
};

use super::{AnyWord, classic_spec};

const MOVE_LIMIT: usize = 500;
const PLACEMENT_TRIES: usize = 12;
const RESIGNS_EVERY: u64 = 7;
const LATEST_RESIGNATION: usize = 16;

/// A small generator of its own (splitmix64), so the cases do not lean on
/// the generator under test.
pub struct CaseRng(u64);

impl CaseRng {
    pub fn new(seed: u64) -> CaseRng {
        CaseRng(seed)
    }

    pub fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut mixed = self.0;
        mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        mixed ^ (mixed >> 31)
    }

    /// A number below `bound`. The slight unevenness does not matter here.
    pub fn below(&mut self, bound: usize) -> usize {
        usize::try_from(self.next() % u64::try_from(bound).expect("a small bound"))
            .expect("a small number")
    }

    pub fn chance(&mut self, percent: usize) -> bool {
        self.below(100) < percent
    }

    pub fn shuffle<T>(&mut self, items: &mut [T]) {
        for i in (1..items.len()).rev() {
            items.swap(i, self.below(i + 1));
        }
    }
}

/// One generated game setup.
pub struct Case {
    pub number: u64,
    pub spec: RulesetSpec,
    pub ruleset: Ruleset,
    pub players: usize,
    pub seed: Seed,
    /// How often, in percent, the player passes or exchanges by choice.
    pub pass_percent: usize,
    pub exchange_percent: usize,
    /// The planned resignation, if the game lasts that long.
    pub resignation: Option<Resignation>,
}

/// A player who resigns once the game has a number of accepted moves,
/// whoever's turn it then is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Resignation {
    pub after_moves: usize,
    pub player: usize,
}

impl Case {
    /// Every sixth case uses the classic ruleset; the others a small random
    /// one. Every third case passes often, so games also end by passes, and
    /// every seventh has a player who resigns early, in turn or out of it.
    pub fn new(number: u64) -> Case {
        let mut rng = CaseRng::new(number);
        let players = 2 + rng.below(3);
        let spec = if number.is_multiple_of(6) {
            classic_spec()
        } else {
            random_spec(&mut rng, players)
        };
        let mut seed = [0u8; 32];
        for chunk in seed.chunks_mut(8) {
            chunk.copy_from_slice(&rng.next().to_le_bytes());
        }
        Case {
            number,
            ruleset: Ruleset::new(spec.clone()).expect("the generated ruleset is valid"),
            spec,
            players,
            seed: Seed(seed),
            pass_percent: if number % 3 == 2 { 70 } else { 2 },
            exchange_percent: 6,
            resignation: planned_resignation(number, players),
        }
    }

    pub fn start(&self) -> Game {
        Game::new(self.ruleset.clone(), self.players, self.seed).expect("the game starts")
    }

    /// The generator the moves of this case are drawn from.
    pub fn move_rng(&self) -> CaseRng {
        CaseRng::new(self.number ^ 0x5eed_5eed_5eed_5eed)
    }
}

/// The resignation of a case, drawn from a generator of its own so that it
/// moves no other value of the case.
fn planned_resignation(number: u64, players: usize) -> Option<Resignation> {
    if number % RESIGNS_EVERY != 3 {
        return None;
    }
    let mut rng = CaseRng::new(number ^ 0x0be5_1640_0be5_1640);
    Some(Resignation {
        after_moves: rng.below(LATEST_RESIGNATION),
        player: rng.below(players),
    })
}

/// A board of 5 to 11 cells a side with random bonus cells, 3 to 8 letters,
/// 0 to 2 blanks and a rack of 2 to 7, with enough tiles for every rack and
/// up to 10 more.
fn random_spec(rng: &mut CaseRng, players: usize) -> RulesetSpec {
    let size = [5, 7, 9, 11][rng.below(4)];
    let board = (0..size)
        .map(|_| {
            (0..size)
                .map(|_| {
                    if rng.chance(70) {
                        CellBonus { letter: 1, word: 1 }
                    } else {
                        CellBonus {
                            letter: 1 + u32::try_from(rng.below(3)).expect("a small number"),
                            word: 1 + u32::try_from(rng.below(3)).expect("a small number"),
                        }
                    }
                })
                .collect()
        })
        .collect();
    let mut alphabet: Vec<char> = ('A'..='Z').collect();
    rng.shuffle(&mut alphabet);
    let mut letters: Vec<LetterSpec> = alphabet
        .into_iter()
        .take(3 + rng.below(6))
        .map(|letter| LetterSpec {
            letter,
            count: 1 + u32::try_from(rng.below(4)).expect("a small number"),
            points: u32::try_from(rng.below(11)).expect("a small number"),
        })
        .collect();
    let blanks = u32::try_from(rng.below(3)).expect("a small number");
    let rack_size = 2 + rng.below(6);
    let wanted = players * rack_size + rng.below(11);
    let mut tiles = blanks + letters.iter().map(|letter| letter.count).sum::<u32>();
    while usize::try_from(tiles).expect("a small number") < wanted {
        let lucky = rng.below(letters.len());
        letters[lucky].count += 1;
        tiles += 1;
    }
    RulesetSpec {
        board,
        letters,
        blanks,
        rack_size,
        all_tiles_bonus: u32::try_from(rng.below(51)).expect("a small number"),
    }
}

/// A legal move for the player to move: mostly a placement from the real
/// rack that `evaluate` accepts when every word is allowed; now and then an
/// exchange or a pass by choice; a pass when no placement was found.
pub fn next_move(game: &Game, case: &Case, rng: &mut CaseRng) -> Move {
    let player = game.to_move();
    let rack = game.rack(player).expect("the player to move exists");
    if rng.chance(case.pass_percent) {
        return Move::Pass;
    }
    if rng.chance(case.exchange_percent) && game.bag().len() >= game.ruleset().rack_size() {
        let mut tiles = rack.to_vec();
        rng.shuffle(&mut tiles);
        tiles.truncate(1 + rng.below(tiles.len()));
        return Move::Exchange(tiles);
    }
    for _ in 0..PLACEMENT_TRIES {
        if let Some(placements) = random_placement(game, rack, rng)
            && evaluate(game.board(), game.ruleset(), &placements, &AnyWord).is_ok()
        {
            return Move::Place(placements);
        }
    }
    Move::Pass
}

/// Tiles of the rack laid along a random row or column over the empty cells
/// around an anchor: the centre on an empty board, otherwise an empty cell
/// next to a tile. Cells that hold a tile are skipped, so the line has no gap.
fn random_placement(game: &Game, rack: &[Tile], rng: &mut CaseRng) -> Option<Vec<Placement>> {
    let board = game.board();
    let ruleset = game.ruleset();
    let mut tiles = rack.to_vec();
    rng.shuffle(&mut tiles);
    let least = if board.is_empty() {
        2.min(tiles.len())
    } else {
        1
    };
    let count = if rng.chance(25) {
        tiles.len()
    } else {
        least + rng.below(tiles.len() - least + 1)
    };
    let across = rng.chance(50);
    let anchor = if board.is_empty() {
        ruleset.centre()
    } else {
        let anchors = anchors(game);
        if anchors.is_empty() {
            return None;
        }
        anchors[rng.below(anchors.len())]
    };
    let step = |cell: Cell, forward: bool| -> Option<Cell> {
        let moved = match (across, forward) {
            (true, true) => Cell::new(cell.row, cell.col + 1),
            (true, false) => Cell::new(cell.row, cell.col.checked_sub(1)?),
            (false, true) => Cell::new(cell.row + 1, cell.col),
            (false, false) => Cell::new(cell.row.checked_sub(1)?, cell.col),
        };
        board.contains(moved).then_some(moved)
    };

    let mut start = anchor;
    let mut before_anchor = rng.below(count);
    while before_anchor > 0 {
        start = step(start, false)?;
        if board.get(start).is_none() {
            before_anchor -= 1;
        }
    }
    let letters = ruleset.letters();
    let mut placements = Vec::new();
    let mut cell = start;
    for tile in tiles.into_iter().take(count) {
        while board.get(cell).is_some() {
            cell = step(cell, true)?;
        }
        let tile = match tile {
            Tile::Letter(letter) => PlacedTile::Letter(letter),
            Tile::Blank => PlacedTile::Blank(letters[rng.below(letters.len())].letter),
        };
        placements.push(Placement { cell, tile });
        if placements.len() < count {
            cell = step(cell, true)?;
        }
    }
    Some(placements)
}

/// The empty cells side by side with a tile.
fn anchors(game: &Game) -> Vec<Cell> {
    let board = game.board();
    let mut cells: Vec<Cell> = board
        .tiles()
        .flat_map(|placement| neighbours(placement.cell))
        .filter(|cell| board.contains(*cell) && board.get(*cell).is_none())
        .collect();
    cells.sort_unstable();
    cells.dedup();
    cells
}

pub fn neighbours(cell: Cell) -> Vec<Cell> {
    let mut cells = vec![
        Cell::new(cell.row + 1, cell.col),
        Cell::new(cell.row, cell.col + 1),
    ];
    if let Some(row) = cell.row.checked_sub(1) {
        cells.push(Cell::new(row, cell.col));
    }
    if let Some(col) = cell.col.checked_sub(1) {
        cells.push(Cell::new(cell.row, col));
    }
    cells
}

/// One accepted move of a generated game.
pub struct Step<'a> {
    pub player: usize,
    pub mv: &'a Move,
    pub outcome: &'a Outcome,
    /// The game as it was before the move.
    pub before: &'a Game,
    /// The game as it is after the move.
    pub after: &'a Game,
    /// Every accepted move so far, this one included.
    pub moves: &'a [(usize, Move)],
}

/// A generated game played to its end, or to the move limit.
pub struct Played {
    pub game: Game,
    pub moves: Vec<(usize, Move)>,
}

/// Plays the case's game with generated legal moves and the case's planned
/// resignation, calling `after_each` once for every accepted move.
pub fn play_out(case: &Case, mut after_each: impl FnMut(&Step)) -> Played {
    let mut game = case.start();
    let mut rng = case.move_rng();
    let mut moves = Vec::new();
    while game.result().is_none() && moves.len() < MOVE_LIMIT {
        let resigning = case
            .resignation
            .filter(|planned| planned.after_moves == moves.len());
        let (player, mv) = match resigning {
            Some(planned) => (planned.player, Move::Resign),
            None => (game.to_move(), next_move(&game, case, &mut rng)),
        };
        let before = game.clone();
        let outcome = game
            .apply(player, &mv, &AnyWord)
            .unwrap_or_else(|error| panic!("the generated move {mv:?} is refused: {error}"));
        moves.push((player, mv));
        let (_, mv) = moves.last().expect("a move was just stored");
        after_each(&Step {
            player,
            mv,
            outcome: &outcome,
            before: &before,
            after: &game,
            moves: &moves,
        });
    }
    Played { game, moves }
}

/// How the generated games of one property ended.
#[derive(Default)]
pub struct Endings {
    pub went_out: usize,
    pub all_passed: usize,
    pub resigned: usize,
    pub unfinished: usize,
}

impl Endings {
    pub fn count(&mut self, game: &Game) {
        match game.result() {
            Some(result) if result.went_out.is_some() => self.went_out += 1,
            Some(result) if result.resigned.is_some() => self.resigned += 1,
            Some(_) => self.all_passed += 1,
            None => self.unfinished += 1,
        }
    }

    /// Fails unless every ending was seen and most games finished, so a
    /// property cannot pass on games that never got anywhere.
    pub fn assert_all_seen(&self) {
        let games = self.went_out + self.all_passed + self.resigned + self.unfinished;
        assert!(self.went_out > 0, "no generated game ended by going out");
        assert!(self.all_passed > 0, "no generated game ended by passes");
        assert!(
            self.resigned > 0,
            "no generated game ended by a resignation"
        );
        assert!(
            self.went_out * 5 >= games,
            "only {} of {games} generated games ended by going out",
            self.went_out
        );
        assert!(
            self.unfinished * 10 <= games,
            "{} of {games} generated games did not finish",
            self.unfinished
        );
    }
}

/// Runs `check` for the cases numbered below `count`. A failure is raised
/// again with the case seed in the panic message.
pub fn for_each_case(count: u64, mut check: impl FnMut(&Case)) {
    for number in 0..count {
        let case = Case::new(number);
        if let Err(cause) = catch_unwind(AssertUnwindSafe(|| check(&case))) {
            let reason = cause
                .downcast_ref::<String>()
                .cloned()
                .or_else(|| cause.downcast_ref::<&str>().map(|text| (*text).to_owned()))
                .unwrap_or_else(|| "no message".to_owned());
            panic!("the property fails for case seed {number}: {reason}");
        }
    }
}
