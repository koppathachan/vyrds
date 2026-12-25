## Why

The rules engine checks words through a `Lexicon` trait, and so far only a tiny test list stands behind it, so most good words are refused. The server that referees next needs a real English word list with a version it can pin a game to.

## What Changes

- Add the word list sources to `data/words/`: the Wordnik wordlist (MIT, 198,422 words as published; nine are left out under the wording rule in `CLAUDE.md`) with its licence text, a Vyrds additions file and a Vyrds removals file, all plain text.
- Add `crates/lexicon` (package `vyrds-lexicon`): it writes and reads one compact word list file, answers lookups through the rules crate's `Lexicon` trait, and gives every list an identity: a version number and the SHA-256 hash of the file.
- Add `crates/wordtool` (package `vyrds-wordtool`): the build tool that turns the three source files into the compiled file and its hash file.
- Ship the compiled list, `data/words/vyrds-words-1.vwl`, about 0.22 MB, with words of 2 to 15 letters only. A test rebuilds it from the sources and compares every byte.
- A game pins the list it started with: a `Library` holds several loaded lists, gives a new game the newest one and gives a stored game the one its pin names.
- Define the "report this word" record: one line of text. No interface and no server call in this change.
- The terminal game uses the real list by default and names the list it used when the game ends.

Not in this change: the server, the wire contract, any download of the list by a phone, any interface for reporting a word, and a filter for offensive words (the removals file ships empty; filling it is the owner's decision before a public release).

## Capabilities

### New Capabilities

- `word-list`: the sources, the build, the compiled file, its identity, lookups, and pinning a game to a list.
- `word-report`: the record a "report this word" action writes.

### Modified Capabilities

- `terminal-game`: the default word list becomes the compiled real list; `--words` takes a compiled list or a plain text list; the game names the list it used at the end.

## Impact

- **Code:** two new crates, `crates/lexicon` and `crates/wordtool`; the `word_list` and `launch` modules of `crates/cli` change.
- **Data:** a new folder `data/words/` with the base list (2.4 MB of text), its licence, the additions, the removals, the compiled list and its hash file.
- **Dependencies:** `brotli` and `sha2`, both pure Rust, declared once in the workspace. `vyrds-rules` still has none.
- **Build:** `brotli` is compiled with optimisation in development builds, so the test that rebuilds the list stays fast.
- **Layering:** `rules` ← `lexicon` ← `wordtool`, and `lexicon` ← `cli`. The lexicon crate does no I/O; reading files stays in the tool and the terminal game.
- **Later layers:** the server will load lists through `Library` and store each game's pin; the client will check a downloaded list against a pin.
