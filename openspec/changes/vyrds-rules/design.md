## Context

The repository holds a Cargo workspace with one empty crate, `crates/rules`. Nothing is built yet. The plan fixes these constraints:

- The rules crate is pure: no network, clock, storage, crypto or file parsing, no dependencies, and no randomness other than a given seed.
- A player is an index. A game is the fold of its seed and its moves.
- The board layout, tile counts and tile points are data. The classic ones ship.
- Later the server referees with this crate, and the client previews a move with it. The server keeps the seed secret; a client never has it.
- The trademark wording rule in `CLAUDE.md` applies to every file.

Cells are named by column letter and row number, so the centre of the classic board is H8.

## Goals / Non-Goals

**Goals:**

- One rulebook that gives the same answer everywhere, from the same inputs.
- A game value that can be stored as a seed and a list of moves, and rebuilt exactly.
- A ruleset that can be swapped by changing one data file, with no code change.
- A game playable by people today, in a terminal.

**Non-Goals:**

- The real word list, the server, the wire contract, the client and the widget.
- Finding moves: no computer opponent, no hint, no "no play is possible" detection.
- A challenge rule, move clocks, resigning, ratings.
- A second, own layout file. The format allows it; drawing one is separate work.
- Hiding information between players. The rules crate holds the whole game; what a player may see is the server's concern.

## Decisions

### D1. The ruleset is one validated value

`Ruleset` is built from plain values: a grid of cells (letter multiplier, word multiplier), a list of letters (letter, count, points), a blank count, a rack size and an all-tiles bonus. Building it validates it once, so the game code never meets a bad ruleset.

- The rack size and the all-tiles bonus are data too. The owner's decision names layout, counts and points; these two numbers ride along because a different rack size is the commonest way other games in this family differ, and it costs one field each.
- The centre is computed, not marked. So the board must have an odd number of rows and of columns. Alternative: mark a start cell in the data. Rejected: one more thing to get wrong, and no layout in view needs it.
- The player limit (two to four) is a rule, not data.

### D2. The data file is JSON, and it is parsed outside the rules crate

`data/classic.json` is read by `crates/cli` with `serde_json` and turned into the plain values of D1.

- JSON because Dart reads it with no package, so the widget can use the same file later. Alternative: TOML. Rejected: it needs a third-party package on the Dart side.
- The parser lives in `crates/cli` for now. When the server needs it, it moves to its own crate with the same API, as the Rust standard says for a second user.
- The order of the letters in the file is part of the game: the bag is built in that order before it is shuffled.

### D3. Where the classic numbers come from

Read on 2026-12-24. `data/README.md` repeats this table for later readers.

| Number | Source | Verified |
|---|---|---|
| Tile counts and points; 100 tiles; 187 points in all | English Wikipedia, article on the classic game's letter distributions: <https://en.wikipedia.org/w/index.php?oldid=1391687470>. Second source: Quackle, `data/alphabets/english.quackle_alphabet` | Yes, the two agree on every letter |
| 15×15 board; 8 word×3, 17 word×2, 12 letter×3, 24 letter×2 cells and their positions | English Wikipedia, article on the classic game: <https://en.wikipedia.org/w/index.php?oldid=1392865066>. Second source: Macondo, `CrosswordGameBoard` in `board/layouts.go` | Yes, the two agree on every cell; the file was also checked for its counts and its symmetry |
| Rack of 7; bonus of 50 for placing seven tiles; a blank scores zero; a blank on a word multiplier still multiplies | The publisher's printed rules sheet (Hasbro, 2003, sheet no. 41638) | Yes |
| The five example turns used as scoring scenarios (14, 9, 25, 16, 16) | The same rules sheet, page 6 | Yes, and they agree with the layout above |
| Exchange needs at least 7 tiles in the bag | English Wikipedia, article on the classic game | One source only. The 2003 rules sheet does not state a minimum |
| The game also ends "when all possible plays have been made" | The 2003 rules sheet | Yes, but see D7: the engine does not detect it |

Only facts were taken. Quackle and Macondo are GPL-licensed; no code or file of theirs is copied, and the file format here is Vyrds's own.

### D4. The API is shaped for the server and the client

- `Game` is a plain value: it can be cloned and compared, and it holds no lexicon and no ruleset reference that would stop that. The lexicon is passed to each call that needs it.
- A move names its player: `apply(player, move, lexicon)`. A move from the wrong player is refused like any other illegal move. This lets the server pass a seat's move straight in.
- Scoring a placement is separate from playing it. `evaluate(board, ruleset, placement, lexicon)` needs no bag and no rack, so a client that knows only the board can preview a move. `apply` uses the same function, so a preview and a played move cannot differ.
- Replay is `apply` in a loop from a fresh game. There is no second code path.
- Modules by domain: `ruleset`, `board` (cells, placement, words formed), `scoring`, `bag` (generator, shuffle, draws), `game` (turns, moves, replay, end), `lexicon` (the trait). `Lexicon` is implemented for the standard sets of strings, which is all the test list needs.
- Errors are hand-written enums, one per domain, with the reason and the cell or word at fault. No `thiserror`, because of the no-dependency rule.

### D5. The bag generator — needs the owner's answer

The bag order comes from the seed by a fixed formula. The formula is frozen once games are stored: changing it later changes how every stored game replays. So it is worth choosing once. The seed is 32 bytes either way.

| | A. ChaCha20 keystream (proposed) | B. xoshiro256\*\* |
|---|---|---|
| What it is | The ChaCha20 block function from RFC 8439, written in the rules crate, about 60 lines, checked against the RFC's test values | A small well-known generator, about 15 lines |
| Can a player work out the rest of the bag from the tiles they have seen? | No | In theory yes: it is not built to resist that. Hard in practice, because a player sees letters, not numbers |
| Fits "no crypto in the rules crate"? | It bends it: cipher arithmetic, though no keys, no signing, nothing about identity | Yes |
| Cost to change later | — | Every stored game replays differently |

Proposed: **A**. The server's whole job is to keep the bag secret, and the bag is only as secret as this formula. B is the literal reading of the "no crypto" rule and is fine for the hot-seat game; it is the weaker choice once a server holds games for strangers.

Both use the same shuffle: the bag starts in ruleset order (each letter repeated by its count, then the blanks), then a Fisher–Yates shuffle with unbiased bounded draws (rejection sampling, never a plain remainder). An exchange returns tiles to the bag and reshuffles it with the same stream, so the stream position is part of the game state. The specs are written so that they hold for A and for B.

### D6. Exchange and pass

- An exchange needs at least a full rack's worth of tiles in the bag (7 in the classic ruleset).
- The mover draws the new tiles first, then the old ones go back and the bag is reshuffled. So a player never draws a tile they just returned. This order is in the 2003 rules sheet.
- An exchange of no tiles is refused; that is a pass.

### D7. Ending by passes: every player passes twice in a row

The rules sheet ends a stuck game "when all possible plays have been made". Detecting that needs a search over the whole word list, which is out of scope. The pass rule stands in for it:

- The game ends when the last `2 × players` turns were all passes.
- Only passes count. A placement or an exchange resets the count. Alternative: count exchanges too, as tournament play does with its six scoreless turns. Rejected: two players swapping bad racks early would end a friendly game by surprise.
- The count of two is Vyrds's own choice. One round risks an accidental end; three makes a stuck game drag in play by post.

### D8. Property tests without a test library

`vyrds-rules` has no dev-dependencies either, so that `cargo tree -p vyrds-rules` stays one line. Property tests are written by hand in `tests/`:

- A small seeded generator in `tests/support` produces rulesets, seeds and move sequences. Each property runs a fixed number of cases from fixed seeds and prints the failing seed.
- A lexicon that accepts every word makes legal moves easy to generate. The tiny word list covers the word-checking scenarios.
- Scoring is checked against a second, plain scorer in `tests/support` that works cell by cell.
- There is no shrinking. A failing seed is replayed by hand.

### D9. The terminal game

`crates/cli` is a library with a thin `main`. The library takes its input and output as generic handles, so tests drive a whole game from a script.

- The seed comes from `--seed` (hex) or from the operating system (`getrandom`). It is printed when the game ends, not before: the seed gives away the bag.
- `--ruleset` and `--words` choose other files; the defaults are `data/classic.json` and `data/test-words.txt`.
- The test word list is a few hundred common words written for this repository. It is not a real word list.

## Risks / Trade-offs

- **[The generator choice is permanent in practice]** → D5 is decided before any code; a golden test pins the bag order for a fixed seed.
- **[A hand-written generator has a bug]** → A is checked against the RFC 8439 test values; B against its reference values.
- **[The classic layout draws a complaint]** → accepted by the owner (O14). The layout is one data file. The 2003 rules sheet states that the publisher claims the board design and the tile designs as trademarks in the United States and Canada, which is worth knowing before a store release.
- **[The pass rule differs from other games]** → it is one constant in one function, covered by its own requirement.
- **[No shrinking in property tests]** → cases are small (short games on small boards), and the failing seed is printed.
- **[The Rust standard asks for `thiserror` and `tracing`]** → both are waived for `crates/rules` only, in `CLAUDE.md`.
- **[The tiny word list makes the terminal game hard to play well]** → accepted; the real list is the next change.

## Open Questions

1. **D5: generator A (ChaCha20, proposed) or B (xoshiro256\*\*)?** Task 4.1 waits for this.

Decided here unless the owner says no: the rack size and the bonus are data (D1); the data file is JSON (D2); only passes end a stuck game, two rounds of them (D7).
