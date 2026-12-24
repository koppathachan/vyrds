//! A second scorer, written cell by cell from the plain ruleset values. It
//! reads the board before and after a placement and shares no code with the
//! scorer under test.

use vyrds_rules::{Board, Cell, PlacedTile, RulesetSpec, Tile};

/// The score of the placement that turned `before` into `after`.
pub fn score(spec: &RulesetSpec, before: &Board, after: &Board) -> u32 {
    let rows = spec.board.len();
    let cols = spec.board[0].len();
    let mut total = 0;
    for row in 0..rows {
        let line: Vec<Cell> = (0..cols).map(|col| Cell { row, col }).collect();
        total += line_score(spec, before, after, &line);
    }
    for col in 0..cols {
        let line: Vec<Cell> = (0..rows).map(|row| Cell { row, col }).collect();
        total += line_score(spec, before, after, &line);
    }
    let placed = after.tiles().count() - before.tiles().count();
    if placed == spec.rack_size {
        total += spec.all_tiles_bonus;
    }
    total
}

/// The scores of every run of two or more tiles in one row or column that
/// holds at least one tile `before` lacks.
fn line_score(spec: &RulesetSpec, before: &Board, after: &Board, line: &[Cell]) -> u32 {
    let mut total = 0;
    let mut at = 0;
    while at < line.len() {
        if after.get(line[at]).is_none() {
            at += 1;
            continue;
        }
        let start = at;
        while at < line.len() && after.get(line[at]).is_some() {
            at += 1;
        }
        total += run_score(spec, before, after, &line[start..at]);
    }
    total
}

fn run_score(spec: &RulesetSpec, before: &Board, after: &Board, run: &[Cell]) -> u32 {
    let has_new_tile = run.iter().any(|cell| before.get(*cell).is_none());
    if run.len() < 2 || !has_new_tile {
        return 0;
    }
    let mut sum = 0;
    let mut word_multiplier = 1;
    for cell in run {
        let tile = after.get(*cell).expect("a run holds only tiles");
        let mut points = match tile {
            PlacedTile::Letter(letter) => {
                spec.letters
                    .iter()
                    .find(|entry| entry.letter == letter)
                    .expect("the letter is in the ruleset")
                    .points
            }
            PlacedTile::Blank(_) => 0,
        };
        if before.get(*cell).is_none() {
            let bonus = spec.board[cell.row][cell.col];
            points *= bonus.letter;
            word_multiplier *= bonus.word;
        }
        sum += points;
    }
    sum * word_multiplier
}

/// The points of the tiles left in a rack, from the plain ruleset values.
pub fn points_left(spec: &RulesetSpec, rack: &[Tile]) -> i32 {
    rack.iter()
        .map(|tile| match tile {
            Tile::Letter(letter) => {
                let entry = spec
                    .letters
                    .iter()
                    .find(|entry| entry.letter == *letter)
                    .expect("the letter is in the ruleset");
                i32::try_from(entry.points).expect("points fit a score")
            }
            Tile::Blank => 0,
        })
        .sum()
}
