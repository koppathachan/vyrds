## Why

Every other part of Vyrds (the server that referees, the client that previews a move, the widget that draws the board) needs one rulebook that cannot disagree with itself. A rules engine with no network, no clock and no storage is the base to build first, and it is playable alone.

## What Changes

- Add the rules engine to `crates/rules` (package `vyrds-rules`): board, tiles, a bag drawn from a seed, placement, scoring, turns and game end.
- A game is the fold of its seed and its moves. Any game replays exactly, and an illegal move changes nothing.
- The ruleset is data. The board layout, tile counts, tile points, rack size and all-tiles bonus reach the rules crate as plain values. `data/classic.json` holds the classic ones.
- Words are checked through a `Lexicon` trait. This change ships a tiny test word list only; the real word list is a later change.
- Add a terminal hot-seat game as its own crate, `crates/cli`. It reads the data file and the test word list, so the rules crate stays free of parsing and of dependencies.
- Add guards: a CI step that fails if `vyrds-rules` gains any dependency, and a purity test that scans its sources.

Not in this change: the real word list, the wire contract, the server, the client, the Flutter widget, a computer opponent, move clocks, a challenge rule, resigning, a second layout file.

## Capabilities

### New Capabilities

- `board-and-placement`: the ruleset as data, where tiles may go, which words a move forms, and how they are checked.
- `scoring`: tile points, bonus cells, the all-tiles bonus, blanks, and scoring a move before it is played.
- `bag-and-racks`: the bag from a seed, the opening racks, draws, exchange and pass.
- `game-replay`: the game as a fold of seed and moves, turn order, refused moves, and the purity of the rules crate.
- `game-end`: how a game ends, how unplayed tiles change the scores, and who wins.
- `terminal-game`: a hot-seat game in the terminal that loads the ruleset and the word list from files.

### Modified Capabilities

None. This is the first change in the repository.

## Impact

- **Code:** new source and tests in `crates/rules`; a new crate `crates/cli`.
- **Data:** `data/classic.json` (in this change's first pull request) and `data/test-words.txt`.
- **Dependencies:** none for `vyrds-rules`, dev-dependencies included. `crates/cli` adds `serde`, `serde_json`, `thiserror`, `anyhow` and `getrandom`, declared once in the workspace.
- **CI:** one added step that checks `cargo tree -p vyrds-rules`.
- **Later layers:** the server and the client will use this crate's public API, so its shape (a game as a plain value, a placement that can be scored without a bag) is chosen with them in mind.
