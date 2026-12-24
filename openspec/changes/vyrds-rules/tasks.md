## 1. Ruleset as data

- [x] 1.1 Add the `ruleset` module: cells with a letter and a word multiplier, letters with count and points, blanks, rack size, all-tiles bonus, and the validation that refuses an unplayable ruleset with a typed reason
- [x] 1.2 Add `tests/support` with the classic ruleset as plain values, a small test ruleset builder, a lexicon from a word slice and a lexicon that accepts every word
- [x] 1.3 Test `board-and-placement/the-board-and-tile-set-are-given-as-data`: the classic values, a different ruleset, and each refusal

## 2. Board and placement

- [x] 2.1 Add the `lexicon` module: the `Lexicon` trait and its implementations for the standard sets of strings
- [x] 2.2 Add the `board` module: cells by coordinate, tiles on the board, blanks with their letter
- [x] 2.3 Add placement checking: one line, empty cells on the board, no gap, the centre and two tiles on an empty board, side-by-side contact otherwise
- [x] 2.4 Add word finding: the run along the line and the crossing run at each new tile, with a lexicon lookup for each
- [x] 2.5 Test `board-and-placement/the-first-move-covers-the-centre`, `a-move-is-one-line-and-connects-to-existing-tiles`, `every-word-formed-is-checked` and `a-blank-stands-for-one-letter`

## 3. Scoring

- [x] 3.1 Add the `scoring` module: tile points, letter and word multipliers on newly covered cells only, the all-tiles bonus, zero for blanks
- [x] 3.2 Add `evaluate`: the words and the score of a proposed placement from a board alone, or the reason it is refused
- [x] 3.3 Test `scoring/tile-points`, `bonus-cells-count-once`, `all-tiles-bonus` and `blanks-score-zero` with the publisher's five example turns (14, 9, 25, 16, 16) and the other scenarios
- [x] 3.4 Test `scoring/a-placement-can-be-scored-without-being-played`

## 4. Bag and racks

- [x] 4.1 Add the seeded generator of design decision D5: the ChaCha20 block function keyed by the seed, read as 32-bit words, with the RFC 8439 block test values as a test
- [x] 4.2 Add the `bag` module: the bag in ruleset order, the unbiased shuffle, draws from the front, the reshuffle after an exchange
- [x] 4.3 Record the bag order of the all-zero seed with the classic ruleset as a golden test
- [x] 4.4 Test `bag-and-racks/the-bag-comes-from-a-seed` and `draws-are-deterministic`

## 5. Game, turns and replay

- [x] 5.1 Add the `game` module: start for two to four players with full racks, the player to move, scores, and `apply(player, move, lexicon)` for placement, exchange and pass
- [x] 5.2 Make every refusal leave the game untouched: check everything first, change state last
- [x] 5.3 Add `replay`: `apply` in a loop from a fresh game, failing with the position and reason of a bad move
- [x] 5.4 Test `bag-and-racks/a-game-starts-with-full-racks`, `tiles-played-come-from-the-movers-rack` and `exchange-and-pass`
- [x] 5.5 Test `game-replay/a-game-is-the-fold-of-its-seed-and-moves`, `an-illegal-move-changes-nothing` and `players-move-in-turn`

## 6. Game end

- [x] 6.1 Add ending by going out and ending by two rounds of passes
- [x] 6.2 Add the final scores, the winner and the tie rule
- [x] 6.3 Test `game-end/empty-bag-and-an-empty-rack`, `all-players-pass`, `unplayed-tiles-are-subtracted` and `the-result-names-the-winner`

## 7. Property tests

- [x] 7.1 Add a seeded case generator and a legal-move generator to `tests/support`, with the failing seed printed on a failure
- [x] 7.2 Property: every prefix of a generated game replays to an equal game
- [x] 7.3 Property: refused moves inserted into a generated game leave no trace
- [x] 7.4 Property: tiles on the board, in the racks and in the bag are always exactly the ruleset's tiles
- [x] 7.5 Property: the score of every placement equals the score from the plain reference scorer in `tests/support`, and the previewed score equals the played score
- [x] 7.6 Property: a finished generated game's final scores follow the unplayed-tiles rule

## 8. Guards

- [x] 8.1 Add the purity test for `game-replay/the-rules-crate-takes-nothing-from-outside`: scan `crates/rules/src` for the forbidden modules
- [x] 8.2 Add the CI step that fails when `cargo tree -p vyrds-rules` lists more than one line

## 9. Terminal game

- [x] 9.1 Add `crates/cli` with its workspace dependencies: `serde`, `serde_json`, `thiserror`, `anyhow`, `getrandom`
- [x] 9.2 Add the ruleset file reader (JSON to plain values) and the word list reader, with typed errors that name the file and the problem
- [x] 9.3 Add `data/test-words.txt`, a few hundred common words written for this repository
- [x] 9.4 Add the turn loop over generic input and output: show board, scores, bag count and rack; parse place, exchange and pass; show a refusal and ask again; hide the rack between turns
- [x] 9.5 Add `main`: `--seed`, `--ruleset`, `--words`, `--players`; the seed from the operating system by default, printed at the end
- [x] 9.6 Test `terminal-game/the-terminal-game-loads-its-ruleset-and-word-list-from-files`, including the shipped `data/classic.json`
- [x] 9.7 Test `terminal-game/players-take-turns-at-one-terminal` with a scripted whole game on a small fixture ruleset, and `the-seed-of-a-terminal-game-is-chosen-or-random`

## 10. Done

- [x] 10.1 `cargo fmt --all --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings` and `cargo test --workspace --locked` pass
- [x] 10.2 `cargo tree -p vyrds-rules` lists `vyrds-rules` alone
- [x] 10.3 Play one whole hot-seat game by hand in the terminal with `data/classic.json`
- [x] 10.4 `openspec validate vyrds-rules --strict` passes
- [x] 10.5 Update the README table: `crates/rules` and `crates/cli` built
