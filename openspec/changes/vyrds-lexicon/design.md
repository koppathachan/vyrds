## Context

`crates/rules` asks a `Lexicon` whether a word, written in the upper-case letters of the tile set, is allowed. Only `data/test-words.txt`, a few hundred words, stands behind it. The plan fixes these points:

- The base list is the Wordnik wordlist: `wordnik/wordlist` on GitHub, MIT, file `wordlist-20210729.txt`, 198,422 words. Vyrds keeps its own additions and removals.
- The compiled list is about a quarter of a megabyte, has a version and a content hash, and holds only words that fit a 15-wide board.
- A game pins the list version it started with.
- "Report this word" gets a record format now and an interface later.
- The lexicon layer knows the word list and nothing else. `rules` stays free of dependencies.

Measured on the published base list on 2026-12-24: 198,422 lines, every one a lower-case word of the letters a to z in double quotes, no duplicate. 194,152 words have 2 to 15 letters, 1,698,678 letters in all. The list lacks OK, ZEN, WIFI, EMOJI and VAX.

## Goals / Non-Goals

**Goals:**

- A real word list behind the `Lexicon` trait, small enough to send to a phone.
- One file format, written and read by one crate, that gives the same bytes from the same sources on every machine.
- An identity for every list that a game can be pinned to and a download can be checked against.
- A terminal game that accepts real words.

**Non-Goals:**

- Sending the list anywhere, or reporting a word from any interface.
- Deciding which offensive words to leave out. The removals file exists and ships empty.
- Finding words: no anagram search, no prefix search, no hint.
- Other languages. The format holds the letters A to Z only.

## Decisions

### D1. The sources are three plain text files in `data/words/`

| File | What it is |
|---|---|
| `wordnik-wordlist-20210729.txt` | The base list as published (upstream commit `7176c2d`, SHA-256 `bfd1b4eb…0451`), less nine lines (D12) |
| `wordnik-LICENSE` | The MIT licence text from the same repository |
| `additions.txt` | Words Vyrds adds, one per line |
| `removals.txt` | Words Vyrds takes out, one per line |

- The base file is not edited beyond D12. Every Vyrds choice is a line in one of the two other files, so a new base list drops in.
- Additions start with the five words the plan names as missing: OK, ZEN, WIFI, EMOJI, VAX.
- Removals start empty. A filter for offensive words is to be decided before a public release.
- In the two Vyrds files a line that starts with `#` is a comment and an empty line is skipped.

### D2. How a source line becomes a word

- A base line is trimmed and loses one pair of double quotes. A line of the Vyrds files is trimmed.
- The word is upper-cased. It must then be made of the letters A to Z only; anything else stops the build with the file and the line number.
- A base word of fewer than 2 or more than 15 letters is dropped and counted. No play can form a longer word on a 15-wide board, and the rules never ask about a single letter.
- The Vyrds files are held to stricter rules, so they cannot rot: an addition of the wrong length, an addition the base list already has, a removal that is in neither the base list nor the additions, a word that is in both Vyrds files, and a repeated line each stop the build.
- The result is `base + additions − removals`, sorted, without duplicates.

### D3. The compiled file

One file, `vyrds-words-<version>.vwl`:

| Bytes | Field |
|---|---|
| 8 | The magic `VYRDSWL` and a zero byte |
| 1 | The format number, 1 |
| 4 | The list version, little-endian |
| 4 | The word count, little-endian |
| rest | The body: a Brotli stream |

The body, once decompressed, is the sorted words with shared prefixes removed: for each word one byte holding how many leading letters it shares with the word before it (0 to 14), then its remaining letters as the bytes `A` to `Z`. A prefix byte is always below 32 and a letter never is, so the stream needs no separators.

A reader refuses, with a typed reason and without a panic: a wrong magic, an unknown format number, a header or a body that is cut short, a body that does not decompress, a byte that is neither a prefix count nor a letter, a prefix longer than the word before it, a word shorter than 2 or longer than 15 letters, words out of order or repeated, a word count that differs from the header, and a body that decompresses to more than 16 MB.

- Alternative: a word graph (DAWG) that needs no decompression. Rejected: about 1 MB for this list, four times the target, and no caller needs prefix search.
- Alternative: no version in the header, only in the file name. Rejected: a renamed file could then claim another version.

### D4. Brotli, written and read in pure Rust

Measured on the 194,152 words, prefixes removed (615,156 bytes): xz at its highest setting gives 217,552 bytes and zstd at its highest 221,389. Brotli at its highest setting lands in the same range; the build test holds the shipped file under 300,000 bytes.

- The `brotli` crate compresses and decompresses in pure Rust. So the phone build needs no C compiler for it, and the same locked crate version gives the same bytes on every machine, which the rebuild test depends on.
- Alternative: xz, as the plan measured. Rejected: the pure-Rust xz crates either only decompress or do not compress well, and the C library would have to be built for iOS and Android.
- The settings are fixed in the lexicon crate: quality 11, window 22. Changing them, or the locked `brotli` version, changes the bytes of a rebuilt file and so its hash; the rebuild test catches it, and the answer is a new list version.

### D5. A list's identity is its version and the SHA-256 of its file

`ListId { version, hash }`. The hash is over every byte of the compiled file, header included, and is computed when the file is loaded.

- The text form is `<version>:<64 lower-case hex digits>`. It is what a server stores with a game and sends to a client.
- A hash file sits beside each compiled file, `vyrds-words-<version>.vwl.sha256`, in the format `shasum -a 256 -c` checks.
- The hash is of the file, not of the words, so a phone can check a download before it opens it.
- The version is a plain counter chosen by the person who builds a list. Two lists with the same version and different hashes are different lists; the hash decides.

### D6. In memory: one block of letters per word length

Loading puts the words into 14 buckets, one per length from 2 to 15. A bucket is one run of bytes holding its words back to back in sorted order, so a lookup is a binary search over fixed-width records.

- About 1.7 MB for the whole list, with no table of offsets and no per-word allocation.
- A lookup refuses at once a word of another length or with any byte outside `A` to `Z`. Lower-case is not folded: the rules crate asks in the letters of the tile set.
- Alternative: a `HashSet<String>`. Rejected: several times the memory, for a speed nothing here needs.

### D7. One crate knows the format in both directions

`vyrds-lexicon` both writes (`WordList::to_bytes`) and reads (`WordList::from_bytes`) the file. `vyrds-wordtool` is a thin program around it: it reads the three source files, applies D2 and writes the compiled file and its hash file.

- So a round-trip property (`from_bytes(to_bytes(list)) == list`) is tested in one crate, and the tool cannot drift from the reader.
- The lexicon crate does no I/O: it takes and returns bytes. A purity test scans its sources.
- Cost: the lexicon crate carries the Brotli compressor. A program that only reads never calls it.
- The tool lives in its own crate, not in the terminal game, because the server will depend on neither.

### D8. Pinning: a `Library` of loaded lists

`Library` holds any number of loaded lists.

- `newest()` gives the list with the highest version: what a new game starts with.
- `get(&ListId)` gives exactly the pinned list, or nothing. A game is never judged by a list other than the one it pinned.
- Adding a list whose version is already held with another hash is refused; adding the same list twice changes nothing.
- `WordList::from_bytes_pinned(bytes, &ListId)` is the check for a download: it refuses bytes whose identity differs from the pin.

Old compiled files stay in `data/words/` when a new version is built, so stored games keep replaying.

### D9. The shipped file is committed, and a test rebuilds it

`data/words/vyrds-words-1.vwl` and its hash file are in the repository, so the terminal game and later the server run from a fresh checkout with no build step.

- A test in `crates/wordtool` rebuilds the newest compiled file from the sources and compares every byte, and checks the hash file. A change to a source file without a rebuild fails it.
- `brotli` is compiled with `opt-level = 3` in the development profile, so that test takes seconds.

### D10. The report record is one line of text

`1<TAB>add<TAB>ZEN<TAB>1`: the record format number, what is asked (`add` a missing word or `remove` a listed one), the word in upper case, and the version of the list the word was judged by.

- Nothing else: no game, no seat, no key, no name, no time and no free text. A report must not connect a word to a person or to a game.
- One record per line, so a file of reports is appended to and read with any text tool.
- The word has 2 to 15 letters A to Z, the same limit as the list.
- Alternative: JSON lines. Rejected: it needs a parser dependency in the lexicon crate and adds nothing for four fixed fields.

### D11. The terminal game takes either kind of word list

`--words` names a compiled list or a plain text list. The file is a compiled list when it starts with the magic; otherwise it is read as text, one word per line, as before.

- The default becomes `data/words/vyrds-words-1.vwl`.
- At the end, beside the seed, the game prints the list's identity, or says that a plain text list has none. A seed replays a game only with the same list.
- The plain text reader stays because the tests and the small fixture games use it.

### D12. The wording rule reaches into the word list

`CLAUDE.md` forbids two strings in every file of the repository, data files included: the trademarked name of the classic game, and its nickname for playing a whole rack. Both are also ordinary English words, and the published base list holds them: six words contain the name, and the nickname is there with its two plurals.

- The copy of the base list in the repository leaves those nine lines out. It is otherwise byte for byte the published file: 198,413 lines of 198,422.
- So the nine words are not in the shipped list and cannot be played.
- A test scans the shipped sources and the shipped list for both strings, which it puts together from halves, as `CLAUDE.md` describes them.
- Alternative: keep the published file whole and store it compressed, so the strings are not readable. Rejected: it follows the letter of the rule and not its purpose.
- Alternative: keep the file whole and list the nine words in `removals.txt`. Rejected: both files would then hold the strings.
- Putting the words back needs the owner to change the wording rule first.

## Risks / Trade-offs

- **[The origin of the Wordnik list is unclear]** → the licence is clear (MIT); the plan accepts this. The base file is kept unedited so it can be swapped.
- **[The list has offensive words]** → not filtered in this change; the removals file is the place, and the decision is the owner's before a public release.
- **[A `brotli` upgrade changes the compiled bytes]** → the rebuild test fails; the version in `Cargo.lock` is kept, or a new list version is built.
- **[2.4 MB of text in the repository]** → accepted: it is the source the compiled file is checked against.
- **[The default path of the terminal game names version 1]** → one constant to change when a new list ships.

## Open Questions

None.

Decided here unless the owner says no: nine words are left out of the base list under the wording rule (D12); Brotli, not xz (D4); the first additions are OK, ZEN, WIFI, EMOJI and VAX (D1); a report holds no time and no free text (D10).
