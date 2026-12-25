## ADDED Requirements

### Requirement: A person may resign at the terminal
The terminal game SHALL take the command `resign` from the person whose turn it is, end the game, and print the final scores and the winner as for any ended game, naming the person who resigned.

#### Scenario: A resignation ends a terminal game
- **WHEN** the first person types `resign` on their first turn in a two-person game
- **THEN** the terminal says that player 1 resigned, prints the final scores and names player 2 as the winner
