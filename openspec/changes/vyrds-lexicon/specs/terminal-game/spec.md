## MODIFIED Requirements

### Requirement: The terminal game loads its ruleset and word list from files
The terminal game SHALL read the ruleset from a JSON data file and the word list from a file, and pass both to the rules crate as plain values. The word list file is either a compiled word list or a text file with one word per line; the terminal game tells them apart by the magic at the start of a compiled list. By default it reads `data/classic.json` and `data/words/vyrds-words-1.vwl`. A file that is missing or malformed MUST end the program with a message that names the file and the problem, without a panic.

#### Scenario: The shipped classic file loads
- **WHEN** the terminal game loads `data/classic.json`
- **THEN** it gets a ruleset with a 15 by 15 board, 8 cells with a word multiplier of 3, 17 with a word multiplier of 2, 12 with a letter multiplier of 3, 24 with a letter multiplier of 2, and 100 tiles worth 187 points

#### Scenario: Another ruleset file is chosen
- **WHEN** a person starts the terminal game with `--ruleset` naming a file with a 7 by 7 board
- **THEN** the game is played on that board

#### Scenario: A malformed file is reported
- **WHEN** a person starts the terminal game with a ruleset file that uses a cell symbol missing from its legend
- **THEN** the program ends with a message naming the file and the symbol, and with a failing exit status

#### Scenario: The default word list is the real one
- **WHEN** a terminal game is started with no `--words` option and the first person places a word that is in the shipped list and not in the tiny test list
- **THEN** the move is accepted

#### Scenario: A plain text word list still loads
- **WHEN** a person starts the terminal game with `--words` naming a text file with one word per line
- **THEN** the game is judged by those words

#### Scenario: A damaged compiled list is reported
- **WHEN** a person starts the terminal game with `--words` naming a compiled word list that is cut short
- **THEN** the program ends with a message naming the file and the problem, and with a failing exit status

## ADDED Requirements

### Requirement: The terminal game names the word list it used
The terminal game SHALL print, when a game ends and beside the seed, the identity of the word list the game was judged by: its version and its hash for a compiled list. For a plain text list it SHALL say that the list has no version. A seed replays a game only with the same word list.

#### Scenario: A compiled list is named at the end
- **WHEN** a terminal game judged by a compiled list of version 1 ends
- **THEN** it prints the version 1 and the 64 hex digits of the list's hash

#### Scenario: A plain text list has no version
- **WHEN** a terminal game judged by a plain text list ends
- **THEN** it prints that the word list has no version
