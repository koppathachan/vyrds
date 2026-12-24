# Data

Everything a game needs that is a number, not a rule.

| File | What it is |
|---|---|
| `classic.json` | The classic ruleset: a 15×15 board, 100 tiles, a rack of 7, an all-tiles bonus of 50 |
| `test-words.txt` | A tiny word list for tests: common words written for this repository, one per line, upper case. Not a real word list |
| `words/` | The real word list: its sources, its licence and the compiled file. See [words/README.md](words/README.md) |

## Ruleset file format (`"format": 1`)

| Field | Meaning |
|---|---|
| `name` | A label for the ruleset |
| `rack_size` | Tiles a full rack holds |
| `all_tiles_bonus` | Points added when one move places a full rack |
| `board.legend` | Each cell symbol with its letter multiplier and word multiplier |
| `board.rows` | The board, top row first, one symbol per cell |
| `tiles.blanks` | Number of blank tiles; a blank scores zero |
| `tiles.letters` | Each letter with its tile count and its points |

In `classic.json`: `.` is a plain cell, `l` and `L` multiply the letter by 2 and 3, `w` and `W` multiply the word by 2 and 3. Columns are named A to O from the left and rows 1 to 15 from the top, so the centre is H8.

The order of `tiles.letters` matters: together with the seed it decides the order of the bag. Reordering it changes every game.

## Where the classic numbers come from

Read on 2026-12-24. Every number in `classic.json` was found in at least two of these.

| What | Source |
|---|---|
| Tile counts and points, 100 tiles, 187 points in all | English Wikipedia, the article on the classic game's letter distributions, English section: <https://en.wikipedia.org/w/index.php?oldid=1391687470> |
| Tile counts and points (second source) | Quackle, `data/alphabets/english.quackle_alphabet`, branch `master`: <https://github.com/quackle/quackle> |
| Bonus cell positions; 8 word×3, 17 word×2, 12 letter×3, 24 letter×2 | English Wikipedia, the article on the classic game, board section: <https://en.wikipedia.org/w/index.php?oldid=1392865066> |
| Bonus cell positions (second source) | Macondo, `CrosswordGameBoard` in `board/layouts.go`, legend in `board/board.go`, branch `master`: <https://github.com/domino14/macondo> |
| Rack of 7, bonus of 50 for placing seven tiles | The publisher's printed rules sheet for the classic game (Hasbro, 2003, sheet no. 41638) |

Only facts were taken from these sources. The file format and the symbols are Vyrds's own.
