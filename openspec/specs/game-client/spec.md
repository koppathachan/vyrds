# game-client Specification

## Purpose
What an app plays with: invites, names encrypted between players, the preview of a move, and one seat's session with the server.
## Requirements
### Requirement: A seat key comes from the root secret and the game id
The client SHALL work out a seat's Ed25519 key from a 32-byte root secret and the game id with HKDF-SHA256, using the root secret as the key, no salt, and the info `vyrds seat key v1` followed by the game id. The same inputs MUST always give the same key. The root secret MUST NOT appear in any request.

#### Scenario: The formula is fixed
- **WHEN** the seat key is worked out for a fixed root secret and a fixed game id
- **THEN** its public key equals the value recorded in the test

#### Scenario: Another game gives another key
- **WHEN** seat keys are worked out from one root secret for two game ids
- **THEN** the two public keys differ

#### Scenario: Another root secret gives another key
- **WHEN** seat keys are worked out for one game id from two root secrets
- **THEN** the two public keys differ

#### Scenario: The root secret stays on the device
- **WHEN** every request a client sends during a whole game is searched for the root secret
- **THEN** it is not found

### Requirement: An invite carries the game id, the join secret and a name key
An invite SHALL hold the 16-byte game id, the 32-byte join secret and a 32-byte name key, and be written as `vyrds1.` followed by those 80 bytes in URL-safe base64 without padding. Reading the text MUST give back the same invite. A text with another prefix, with bytes that are not base64 or with another length MUST be refused with a reason. The name key is made by the client and MUST NOT be sent to the server.

#### Scenario: An invite reads back
- **WHEN** an invite is written as text and the text is read
- **THEN** the invite read equals the first one

#### Scenario: A malformed invite is refused
- **WHEN** a text without the prefix, a text with a character outside base64 and a text that decodes to 79 bytes are read
- **THEN** each is refused with its own reason

#### Scenario: The name key stays with the players
- **WHEN** every request of a whole game is searched for the name key
- **THEN** it is not found

### Requirement: Names are encrypted between the players
The client SHALL encrypt a player's name under the invite's name key with XChaCha20-Poly1305, a random nonce and the game id as associated data, after padding it to one fixed size, so that every encrypted name has the same length. A name longer than 48 bytes of UTF-8 MUST be refused. Another holder of the invite decrypts the name. Bytes that do not decrypt MUST give an unknown name, not an error.

#### Scenario: Another player reads the name
- **WHEN** one client encrypts the name Asha for a game and another client with the same invite decrypts the bytes
- **THEN** it reads Asha

#### Scenario: Every name has the same size
- **WHEN** the names A and a 48-byte name are encrypted
- **THEN** both results are 89 bytes

#### Scenario: The same name encrypts differently each time
- **WHEN** one name is encrypted twice under one key
- **THEN** the two results differ

#### Scenario: A name from another game is unknown
- **WHEN** bytes encrypted for one game id are decrypted for another, or with another key, or after one byte was changed
- **THEN** the name is unknown each time

#### Scenario: A long name is refused
- **WHEN** a name of 49 bytes is encrypted
- **THEN** it is refused

### Requirement: The client signs every seat request
The client SHALL build each seat request as the bytes of its body and a signature by the seat key over the bytes the wire contract defines, and SHALL sign a join with the key the join names.

#### Scenario: The server accepts the client's requests
- **WHEN** a client joins, syncs, moves, watches and sets a knock handle against a server
- **THEN** every request is accepted

#### Scenario: A request verifies under the seat's public key
- **WHEN** a move request is built for a seat
- **THEN** its signature verifies under that seat's public key over the wire contract's bytes for `MakeMove`

### Requirement: A move is previewed before it is sent
The client SHALL keep the board, the ruleset and the rack of the last view, and preview a placement with the rules crate: it gives the words and the score, or the refusal. With the game's pinned word list the words are checked; without it every word is taken as allowed and the preview MUST say that the words were not checked. A placement whose preview is refused MUST NOT be sent, and the refusal is returned in the shape of a server refusal. A placement that uses a tile the rack lacks is refused the same way.

#### Scenario: A preview scores like the server
- **WHEN** a placement is previewed and then played
- **THEN** the previewed score equals the score in the server's answer

#### Scenario: A bad word is caught before sending
- **WHEN** a client that holds the pinned word list places tiles that form a word the list lacks
- **THEN** the result is a refusal that names the word, and no request was sent

#### Scenario: Without the list the words are not checked
- **WHEN** a client without the word list previews a placement of letters that form no listed word
- **THEN** the preview gives a score and says the words were not checked

#### Scenario: A tile the rack lacks is caught
- **WHEN** a placement uses a letter that is not in the rack
- **THEN** the result is a refusal for a tile not in the rack, and no request was sent

### Requirement: A fetched word list is checked against the game's pin
The client SHALL load a word list it fetched only when the bytes have exactly the identity the game's view pins.

#### Scenario: The pinned list is accepted
- **WHEN** the client fetches the list its view names from the server
- **THEN** the list loads and previews check words with it

#### Scenario: Other bytes are refused
- **WHEN** the bytes returned have another hash than the pin
- **THEN** loading fails and the client goes on without a list

### Requirement: Two clients finish a game against a server
Two clients with different root secrets SHALL be able to open a game, join it through an invite, read each other's names, follow each other's moves and play the game to its end, over TLS, trusting only the certificate they were given.

#### Scenario: A whole game through the client
- **WHEN** a server is started in a temporary folder, one client opens a two-seat game and joins it, a second joins with the invite text, and they play until the game ends
- **THEN** each reads the other's name, each watcher sees the other's moves, and both end with the same final scores

### Requirement: The client's core does no I/O
The key, invite, name, table and request modules of the client MUST do no I/O: no network, no file, no clock. Random bytes are given to them.

#### Scenario: The core sources are clean
- **WHEN** the sources of those modules are scanned
- **THEN** none names the network, the file system, the clock, tokio or tonic

