# terminal-game Specification

## Purpose
The hot-seat terminal game: its files, its turn loop and its seed.
## Requirements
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

### Requirement: Players take turns at one terminal
The terminal game SHALL let two to four people play a whole game at one terminal: on each turn it shows the board, the scores, the number of tiles in the bag and the mover's rack, and takes one command to place tiles, to exchange tiles or to pass. A refused move MUST show its reason and leave the same person to move. One person's rack MUST NOT stay on the screen when the next person's turn begins.

#### Scenario: A placement is typed and scored
- **WHEN** the first person opens a game holding H, O, R, N by typing a command that places HORN across from F8
- **THEN** the board shows HORN on row 8, the first person's score shows 14, and the second person is asked to move

#### Scenario: A refused move is explained
- **WHEN** the first person types a placement that forms a word missing from the word list
- **THEN** the terminal shows which word was refused, and the first person is asked again

#### Scenario: A blank is typed with its letter
- **WHEN** the second person types a placement in which one letter is marked as a blank
- **THEN** that tile is played from the blank in the second person's rack and scores zero

#### Scenario: The rack is hidden between turns
- **WHEN** the first person's move is accepted
- **THEN** the screen is cleared and the terminal waits for the second person to press Enter before it shows their rack

#### Scenario: A whole game runs from a script
- **WHEN** a test feeds the terminal game a fixed seed, a small ruleset file, a small word list and a script of commands that ends with a person going out
- **THEN** the terminal game prints the final scores and the winner and ends with a passing exit status

### Requirement: The seed of a terminal game is chosen or random
The terminal game SHALL take its seed from the `--seed` option or, without it, from the operating system's random source. It MUST show the seed only after the game has ended, because the seed gives away the bag.

#### Scenario: A chosen seed repeats a game
- **WHEN** two terminal games are started with the same `--seed` and are given the same commands
- **THEN** both show the same racks, boards and scores throughout

#### Scenario: The seed is shown at the end
- **WHEN** a terminal game started without `--seed` ends
- **THEN** it prints the seed it used, so the game can be replayed

### Requirement: The terminal game names the word list it used
The terminal game SHALL print, when a game ends and beside the seed, the identity of the word list the game was judged by: its version and its hash for a compiled list. For a plain text list it SHALL say that the list has no version. A seed replays a game only with the same word list.

#### Scenario: A compiled list is named at the end
- **WHEN** a terminal game judged by a compiled list of version 1 ends
- **THEN** it prints the version 1 and the 64 hex digits of the list's hash

#### Scenario: A plain text list has no version
- **WHEN** a terminal game judged by a plain text list ends
- **THEN** it prints that the word list has no version

### Requirement: A person may resign at the terminal
The terminal game SHALL take the command `resign` from the person whose turn it is, end the game, and print the final scores and the winner as for any ended game, naming the person who resigned.

#### Scenario: A resignation ends a terminal game
- **WHEN** the first person types `resign` on their first turn in a two-person game
- **THEN** the terminal says that player 1 resigned, prints the final scores and names player 2 as the winner

