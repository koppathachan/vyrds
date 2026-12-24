# Vyrds

Vyrds is an English tile word game: a 15×15 board, a rack of seven, one shared bag, words that cross, bonus cells and two blanks.

This repository holds the game itself, with no tie to any app that shows it.

## Layout

| Path | What it is | State |
|---|---|---|
| `crates/rules` | The rulebook as a pure library (`vyrds-rules`): board, tiles, bag, placement, scoring, turns, game end | In progress |
| `crates/lexicon` | The word list reader | Planned |
| `crates/server` | The game server and referee | Planned |
| `crates/client` | What an app uses to talk to the server | Planned |
| `crates/bridge` | Rust-to-Dart glue for the example app | Planned |
| `proto/vyrds/v1` | The wire contract | Planned |
| `flutter/vyrds_ui` | The game widget | Planned |
| `data` | Board layout, tile set and word list as data files | In progress |
| `openspec` | Specs and changes | |

## Rules of the house

- A game is the fold of its seed and its moves, so any game replays exactly.
- The rules crate has no dependencies and does no I/O.
- The board layout, tile counts and tile points are data, not code.

## Build

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
```

## Licence

Apache-2.0. See [LICENSE](LICENSE).
