## 1. Sources

- [x] 1.1 Add `data/words/wordnik-wordlist-20210729.txt` as published, less the nine lines of design decision D12, and `data/words/wordnik-LICENSE`
- [x] 1.2 Add `data/words/additions.txt` (OK, ZEN, WIFI, EMOJI, VAX) and an empty `data/words/removals.txt`, each with a comment header
- [x] 1.3 Add `data/words/README.md`: what each file is, where the base list comes from, how to rebuild, how to publish a new version; update `data/README.md`

## 2. The lexicon crate

- [x] 2.1 Add `crates/lexicon` (package `vyrds-lexicon`) with `brotli`, `sha2` and `thiserror` declared in the workspace, and `opt-level = 3` for `brotli` in the development profile
- [x] 2.2 Add the `word_list` module: `WordList` in buckets by word length, built from checked words, with `contains`, `len`, `version`, an iterator over the words and the `Lexicon` implementation
- [x] 2.3 Add writing: the header and the Brotli-compressed, prefix-removed body, with fixed settings
- [x] 2.4 Add reading with every refusal of the damaged-file requirement as a typed error, and the 16 MB limit
- [x] 2.5 Add the `identity` module: `ListId`, the SHA-256 of the file, the text form and its reader
- [x] 2.6 Add the `library` module: `Library` with `add`, `newest` and `get`, and `WordList::from_bytes_pinned`
- [x] 2.7 Add the `report` module: `WordReport`, its line writer and its line reader with typed refusals
- [x] 2.8 Test `word-list/the-compiled-word-list-is-one-compact-file` (round trip over generated word sets, equal bytes) and `word-list/a-damaged-word-list-file-is-refused` (each refusal, every cut length)
- [x] 2.9 Test `word-list/a-word-list-has-an-identity`, `word-list/a-compiled-word-list-answers-lookups` and `word-list/a-game-pins-the-word-list-it-started-with`
- [x] 2.10 Test `word-report/a-word-report-is-one-line-of-text` and `word-report/a-word-report-names-no-person-and-no-game`
- [x] 2.11 Add the purity test: scan `crates/lexicon/src` for the file system, the network and the clock

## 3. The build tool

- [x] 3.1 Add `crates/wordtool` (package `vyrds-wordtool`): a library with a thin `main`
- [x] 3.2 Add the `sources` module: read the base, additions and removals texts into checked words by the rules of design decision D2, with typed errors that name the file, the line and the reason, and the count of dropped words
- [x] 3.3 Add the `build` command: `--base`, `--additions`, `--removals`, `--version`, `--out`; write the compiled file and its `.sha256` file; print the word count, the dropped count, the size and the identity
- [x] 3.4 Test `word-list/the-word-list-is-built-from-a-base-list-additions-and-removals` on small texts: every scenario and every refusal
- [x] 3.5 Build `data/words/vyrds-words-1.vwl` and `data/words/vyrds-words-1.vwl.sha256` from the shipped sources and commit them
- [x] 3.6 Test `word-list/the-shipped-word-list-follows-the-wording-rule`: scan the shipped sources and the words of the shipped list
- [x] 3.7 Test the shipped list: the rebuild equals the newest shipped file byte for byte, the hash file is true, the size is under 300,000 bytes, every built word is found, and a classic game accepts ZEN through it

## 4. The terminal game

- [x] 4.1 Make the `word_list` module load either kind of file, told apart by the magic, with errors that name the file and the problem
- [x] 4.2 Change the default to `data/words/vyrds-words-1.vwl` and update the usage text
- [x] 4.3 Print the word list's identity beside the seed when a game ends, or that a plain text list has no version
- [x] 4.4 Test the modified `terminal-game/the-terminal-game-loads-its-ruleset-and-word-list-from-files` scenarios and `terminal-game/the-terminal-game-names-the-word-list-it-used`

## 5. Done

- [x] 5.1 `cargo fmt --all --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings` and `cargo test --workspace --locked` pass
- [x] 5.2 `cargo tree -p vyrds-rules` lists `vyrds-rules` alone
- [x] 5.3 Play the opening turns of a terminal game with the real list by hand
- [x] 5.4 `openspec validate vyrds-lexicon --strict` passes
- [x] 5.5 Update `README.md` and `openspec/config.yaml`: `crates/lexicon` and `crates/wordtool` built, the play section names the real list
