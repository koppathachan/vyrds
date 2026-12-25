# Word list

The English word list a Vyrds game is judged by, as sources and as one compiled file.

| File | What it is |
|---|---|
| `wordnik-wordlist-20210729.txt` | The base list: the Wordnik wordlist, less nine lines (see below) |
| `wordnik-LICENSE` | The licence of the base list (MIT, © 2020 Wordnik) |
| `additions.txt` | Words Vyrds adds. One per line; `#` starts a comment |
| `removals.txt` | Words Vyrds takes out. One per line; `#` starts a comment |
| `vyrds-words-1.vwl` | The compiled list, version 1: what a game loads |
| `vyrds-words-1.vwl.sha256` | Its SHA-256, in the format `shasum -a 256 -c` checks |

## The base list

- From <https://github.com/wordnik/wordlist>, file `wordlist-20210729.txt`, commit `7176c2dad9bfc3d43937f36487bbbd6330d98b32`, fetched on 2026-12-24.
- As published: 198,422 lines, SHA-256 `bfd1b4eb4ade1ba81e84c7e24248b9a1aecec9d9baa427453b367a83e30e0451`.
- The copy here: 198,413 lines, SHA-256 `ae8dcb8c0f2bf7c8009875a39512903e86a5e631a9e9ce510f93d30693950406`.
- **Nine lines are left out** under the wording rule in `CLAUDE.md`: the six words that contain the trademarked name the rule forbids, and the nickname the rule forbids with its two plurals. Nothing else differs from the published file. A test keeps those words out of every file here.
- The repository of the base list does not say how the list was made. Its licence is clear; its origin is not.

## The compiled list

Version 1 holds 194,148 words of 2 to 15 letters, in upper case: the base list without its 4,270 words that are shorter or longer, plus the five additions.

The file format is described in the design of the `vyrds-lexicon` change and read by `crates/lexicon`. A list's identity is its version and the SHA-256 of the whole file.

## Rebuild

From the repository root:

```sh
cargo run -p vyrds-wordtool -- build \
  --base data/words/wordnik-wordlist-20210729.txt \
  --additions data/words/additions.txt \
  --removals data/words/removals.txt \
  --version 1 \
  --out data/words/vyrds-words-1.vwl
```

The same sources and the same version give the same bytes. A test rebuilds the newest compiled file and compares every byte, so a source file cannot change without a rebuild.

## A new version

A list that games have pinned must never change. To change the words:

1. Edit `additions.txt` or `removals.txt`.
2. Build with the next version number and a new file name, `vyrds-words-2.vwl`.
3. Keep the old compiled file: stored games are judged by the list they started with.
4. Give the server both files. New games pin the newest.

The rebuild test then checks the newest file only.
