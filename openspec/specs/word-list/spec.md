# word-list Specification

## Purpose
The compiled word list: its file format, its identity, lookups, pinning a game to a list, and the tool that builds it.
## Requirements
### Requirement: The word list is built from a base list, additions and removals
The build tool SHALL make a word list from three plain text files: a base list, a Vyrds additions file and a Vyrds removals file. The result is the base words, plus the additions, minus the removals, in upper case, sorted, each word once. Only words of 2 to 15 letters, made of the letters A to Z, are kept: a longer or shorter base word is dropped and counted. A line that is not one word of letters MUST stop the build with a message that names the file and the line. The Vyrds files are checked strictly: an addition that the base list already has, an addition of fewer than 2 or more than 15 letters, a removal that is in neither the base list nor the additions, a word in both Vyrds files, and a repeated line MUST each stop the build with the file, the line and the reason.

#### Scenario: The shipped sources build the shipped list
- **WHEN** the build tool reads `data/words/wordnik-wordlist-20210729.txt`, `data/words/additions.txt` and `data/words/removals.txt`
- **THEN** it makes a list that has QI, ZA, EMAIL and SELFIE from the base list and OK, ZEN and EMOJI from the additions, and no word longer than 15 letters

#### Scenario: Quotes and case are removed
- **WHEN** a base file holds the lines `"aa"` and `"Zebra"`
- **THEN** the list holds AA and ZEBRA

#### Scenario: A word that cannot be played is dropped
- **WHEN** a base file holds a one-letter word and a sixteen-letter word
- **THEN** neither is in the list, and the build reports two dropped words

#### Scenario: A removal takes a word out
- **WHEN** the base file holds CAT and DOG and the removals file holds `dog`
- **THEN** the list holds CAT and not DOG

#### Scenario: Comments and empty lines are skipped
- **WHEN** an additions file holds a line that starts with `#`, an empty line and the line `zen`
- **THEN** the only addition is ZEN

#### Scenario: A line that is not a word stops the build
- **WHEN** the third line of a base file is `"can't"`
- **THEN** the build fails with a message that names the file and line 3

#### Scenario: An addition the base list already has is refused
- **WHEN** the base file holds CAT and the additions file holds `cat`
- **THEN** the build fails and names the additions file, the line and the word

#### Scenario: A removal of an unknown word is refused
- **WHEN** the removals file holds a word that is in neither the base file nor the additions file
- **THEN** the build fails and names the removals file, the line and the word

### Requirement: The compiled word list is one compact file
A word list SHALL be stored as one file that starts with a magic, a format number, the list version and the word count, followed by the sorted words with shared prefixes removed, compressed. Writing the same words with the same version MUST give the same bytes every time. The shipped list, `data/words/vyrds-words-1.vwl`, MUST be the exact output of the build tool on the shipped sources and MUST be smaller than 300,000 bytes.

#### Scenario: Writing then reading gives the same list
- **WHEN** any set of words of 2 to 15 letters is written to bytes and those bytes are read back
- **THEN** the list read has the same version and exactly the same words

#### Scenario: The same sources give the same bytes
- **WHEN** the build runs twice on the same three source files with the same version
- **THEN** the two compiled files are equal byte for byte

#### Scenario: The shipped file matches its sources
- **WHEN** the build runs on the shipped sources with the version of the newest shipped file
- **THEN** its output equals that shipped file byte for byte

#### Scenario: The shipped file is small
- **WHEN** the size of `data/words/vyrds-words-1.vwl` is read
- **THEN** it is below 300,000 bytes

### Requirement: A damaged word list file is refused
Reading a compiled word list SHALL fail with a reason, and MUST NOT panic, for any bytes that are not a well-formed list: a wrong magic, an unknown format number, a file that is cut short, a body that does not decompress or decompresses to more than 16 MB, a byte that is neither a prefix count nor a letter, a prefix longer than the word before it, a word of fewer than 2 or more than 15 letters, words out of order or repeated, and a word count that differs from the header.

#### Scenario: A text file is not a compiled list
- **WHEN** the bytes of a plain text word list are read as a compiled list
- **THEN** reading fails with the reason that the magic is wrong

#### Scenario: A newer format is refused
- **WHEN** a compiled list whose format number is 2 is read
- **THEN** reading fails with the reason that format 2 is not supported

#### Scenario: A cut file never panics
- **WHEN** a compiled list is cut at every possible length and each piece is read
- **THEN** every read fails with a reason and none panics

#### Scenario: Words out of order are refused
- **WHEN** a file is read whose body holds DOG before CAT
- **THEN** reading fails with the reason that the words are out of order

#### Scenario: A wrong word count is refused
- **WHEN** a file is read whose header says 3 words and whose body holds 2
- **THEN** reading fails with both counts in the reason

### Requirement: A word list has an identity
Every compiled word list SHALL have an identity made of its version number and the SHA-256 hash of all the bytes of its file. The identity has a text form, the version, a colon and 64 lower-case hex digits, that reads back to the same identity. A hash file in the format that `shasum -a 256 -c` checks SHALL sit beside each shipped list.

#### Scenario: The identity comes from the file
- **WHEN** a compiled list of version 3 is read
- **THEN** its identity has version 3 and the SHA-256 of the bytes read

#### Scenario: One changed word changes the identity
- **WHEN** two lists with the same version differ in one word
- **THEN** their identities differ

#### Scenario: The text form reads back
- **WHEN** an identity is written as text and that text is read
- **THEN** the identity read equals the first one

#### Scenario: A malformed identity text is refused
- **WHEN** a text with no colon, with a version that is not a number, or with a hash that is not 64 hex digits is read as an identity
- **THEN** reading fails with a reason

#### Scenario: The shipped hash file is true
- **WHEN** the SHA-256 of `data/words/vyrds-words-1.vwl` is computed
- **THEN** it equals the hash in `data/words/vyrds-words-1.vwl.sha256`

### Requirement: A compiled word list answers lookups
A loaded word list SHALL implement the rules crate's `Lexicon` trait: it answers whether a word, written in the upper-case letters A to Z, is in the list. A word in lower case, a word with any other character, an empty word and a word longer than 15 letters are not in the list. The lexicon crate MUST do no I/O: it takes bytes and gives bytes.

#### Scenario: Listed and unlisted words
- **WHEN** a list built from CAT, CATS and DOG is asked about CAT, CATS, DOG, CA, CATSS and COT
- **THEN** it has the first three and not the last three

#### Scenario: Lower case is not found
- **WHEN** a list that has CAT is asked about `cat`
- **THEN** the answer is no

#### Scenario: The rules accept a move through the real list
- **WHEN** a classic game is judged with the shipped list and the first player places ZEN across the centre
- **THEN** the move is accepted

#### Scenario: Every word of the shipped list is found
- **WHEN** each word the build makes from the shipped sources is looked up in the shipped list
- **THEN** every one is found, and the list's word count equals their number

#### Scenario: The lexicon crate reads no file
- **WHEN** the sources of the lexicon crate are scanned
- **THEN** none names the file system, the network or the clock

### Requirement: A game pins the word list it started with
A library of loaded word lists SHALL give a new game the list with the highest version, and SHALL give a stored game exactly the list its pin names, or nothing. A pin is a list identity. A game MUST NOT be judged by a list other than the one it pinned. Loading bytes against a pin MUST fail when the identity of the bytes differs from the pin. A library MUST refuse a second list with the version of a list it holds and another hash.

#### Scenario: A new game gets the newest list
- **WHEN** a library holds lists of versions 1 and 2
- **THEN** the newest list is version 2

#### Scenario: An old game keeps its list
- **WHEN** a game pinned version 1, in which ZEN is a word, and version 2, in which ZEN is not, is added to the library
- **THEN** the list found by the game's pin still has ZEN

#### Scenario: An unknown pin finds nothing
- **WHEN** a library is asked for a pin whose hash matches none of its lists
- **THEN** it gives no list

#### Scenario: A download is checked against the pin
- **WHEN** bytes of a list are loaded against a pin with the same version and another hash
- **THEN** loading fails with both identities in the reason

#### Scenario: Two lists cannot share a version
- **WHEN** a library that holds version 1 is given another list of version 1 with different words
- **THEN** the second list is refused and the first is still the one held

### Requirement: The shipped word list follows the wording rule
The shipped source files and the shipped word list MUST NOT hold a word that contains the trademarked name that the wording rule in `CLAUDE.md` forbids, nor the five-letter nickname that the rule forbids, nor that nickname's plurals.

#### Scenario: The shipped sources leave the words out
- **WHEN** every line of the three shipped source files is scanned
- **THEN** none contains the forbidden name and none is the forbidden nickname or one of its plurals

#### Scenario: The shipped list leaves the words out
- **WHEN** every word of the shipped list is scanned
- **THEN** none contains the forbidden name and none is the forbidden nickname or one of its plurals

