# word-report Specification

## Purpose
The record a player sends to report a word: one line with no person, game or time.
## Requirements
### Requirement: A word report is one line of text
A report of a word SHALL be one line of four fields separated by single tab characters: the record format number `1`, the request (`add` for a word the list lacks, `remove` for a word the list has), the word in upper case, and the version of the word list the word was judged by. The word MUST have 2 to 15 letters A to Z. Writing a report and reading the line back MUST give the same report. A line that does not have exactly this shape MUST be refused with a reason.

#### Scenario: A report is written
- **WHEN** a report asks to add ZEN, judged by list version 1
- **THEN** its line is `1`, `add`, `ZEN` and `1` with one tab between each

#### Scenario: A line reads back
- **WHEN** a report is written to a line and that line is read
- **THEN** the report read equals the first one

#### Scenario: A malformed line is refused
- **WHEN** a line with three fields, a line with an unknown record format number, a line with a request other than `add` or `remove`, a line with a lower-case word and a line with a version that is not a number are read
- **THEN** each is refused with its own reason

### Requirement: A word report names no person and no game
A word report MUST hold nothing beyond its four fields: no game, no seat, no key, no name, no time and no free text.

#### Scenario: A fifth field is refused
- **WHEN** a line with a fifth field after the list version is read
- **THEN** it is refused

#### Scenario: A word that could carry other text is refused
- **WHEN** a line whose word field has a space, a digit or more than 15 letters is read
- **THEN** it is refused

