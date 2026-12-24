# Vyrds

Vyrds is an English tile word game: a 15×15 board, a rack of seven, one shared bag, words that cross, bonus cells and two blanks.

This repository holds the game itself, with no tie to any app that shows it.

## Layout

| Path | What it is | State |
|---|---|---|
| `crates/rules` | The rulebook as a pure library (`vyrds-rules`): board, tiles, bag, placement, scoring, turns, game end | Built |
| `crates/cli` | The terminal game (`vyrds-cli`, program `vyrds`): a hot-seat game for two to four people | Built |
| `crates/lexicon` | The word list (`vyrds-lexicon`): one compact file, its identity, lookups, pinning, the word report record | Built |
| `crates/wordtool` | The word list build tool (`vyrds-wordtool`) | Built |
| `crates/server` | The game server and referee | Planned |
| `crates/client` | What an app uses to talk to the server | Planned |
| `crates/bridge` | Rust-to-Dart glue for the example app | Planned |
| `proto/vyrds/v1` | The wire contract | Planned |
| `flutter/vyrds_ui` | The game widget | Planned |
| `data` | Board layout, tile set and word list as data files | Built |
| `openspec` | Specs and changes | |

## Rules of the house

- A game is the fold of its seed and its moves, so any game replays exactly.
- The rules crate has no dependencies and does no I/O.
- The board layout, tile counts and tile points are data, not code.

## Play

A hot-seat game for two to four people at one terminal, started from the repository root:

```sh
cargo run -p vyrds-cli
cargo run -p vyrds-cli -- --players 3
```

Each person presses Enter to take their turn, then types one command:

| Command | What it does |
|---|---|
| `place F8 across HORN` | Puts tiles on the board. The word is typed whole, with the letters already on the board; `down` goes down a column. A letter typed in lower case is played from a blank |
| `exchange AE?` | Swaps tiles with the bag; `?` is a blank |
| `pass` | Gives up the turn |
| `resign` | Gives up the game: it ends for everyone, and the person who resigned cannot win it |
| `help` | Shows the commands |

Options: `--players <2|3|4>`, `--ruleset <path>`, `--words <path>`, `--seed <64 hex digits>`, `--help`. The seed and the word list's identity are printed when the game ends, so the game can be played again.

The default word list is the real one, `data/words/vyrds-words-1.vwl`: 194,148 English words of 2 to 15 letters, built from the Wordnik wordlist (MIT) and Vyrds's own additions. `--words` also takes a plain text file with one word per line. See [data/words/README.md](data/words/README.md).

## Build

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
```

## Licence

Apache-2.0. See [LICENSE](LICENSE).
