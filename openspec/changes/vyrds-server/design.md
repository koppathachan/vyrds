## Context

The rules crate folds a seed and a list of moves into a game, and the lexicon crate gives it a word list with an identity. Nothing yet holds the hidden tiles for people on different phones. The plan fixes these points for the server:

- It is the referee (O6): it holds the seed, the bag and every rack, and checks every move.
- It has no account table (O17). The server must not get a lasting connection between a person's games or between players (O7): a new key per seat per game (O8), and names it cannot read.
- The stack is the one the chat app uses: gRPC with tonic over TLS, and SQLite.
- A turn alert is a knock on a random handle (O12); the receiving end is not in this repository.
- No address, port or host name of a deployment goes into the repository.

## Goals / Non-Goals

**Goals:**

- A game between two to four seats that is playable with a script client.
- A database from which every game replays exactly, and which holds nothing that says who a seat is.
- A wire contract the client crate and the chat server can build on without change.

**Non-Goals:**

- The client crate, key derivation from a root secret, name encryption. The server only sees their results: a public key and opaque bytes.
- The receiving end of the knock, and any push service.
- Deleting old games. Nothing is deleted in this change.
- Proving to players that the server dealt fairly (a commitment to the seed, revealed at the end). The contract leaves room for it.
- Watching a game without a seat, strangers, matchmaking, ratings, clocks.
- Hiding IP addresses or request times from the server's operator.

## Decisions

### D1. Crates and arrows

| Crate | Package | Holds |
|---|---|---|
| `crates/proto` | `vyrds-proto` | The generated code for `vyrds.v1`, the bytes a seat signs, and conversions between wire messages and the values of the rules and lexicon crates |
| `crates/ruleset-file` | `vyrds-ruleset-file` | The JSON ruleset reader, moved unchanged from `crates/cli` |
| `crates/server` | `vyrds-server` | The referee, the store, the knock, the service and the program |

Arrows: `rules` ← `lexicon` ← `proto` ← `server`, and `rules` ← `ruleset-file` ← `server` / `cli`. The proto crate may know the rules and the lexicon so that the server and, later, the client convert messages the same way.

Inside the server, by domain:

- `referee`: the decisions, with no I/O. It takes a stored game and a request and gives back what to store and what to answer. A purity test scans it.
- `store`: SQLite.
- `knock`: the knock target trait and the real target.
- `config`: the settings file.
- `service`: the tonic service, and the in-memory hub that wakes watchers.
- `dev_cert`: the self-signed certificate for local play.

### D2. One call for all four moves

`MakeMove` carries a `Move` that is a placement, an exchange, a pass or a resignation.

- One signed body, one refusal shape, one stored form: the bytes of the `Move` message are what the store keeps.
- Alternative: four calls. Rejected: four bodies and four signing names for the same checks.

### D3. A seat request is a signed payload

Each call made for a seat carries `SignedPayload { payload, signature }`. The payload is the bytes of that call's body message. The signature is Ed25519 over:

```
"vyrds.v1" 0x00 <call name> 0x00 <payload>
```

with the call names `JoinGame`, `MakeMove`, `SyncGame`, `WatchGame` and `SetKnockHandle`.

- The server checks the signature over the bytes it received, then reads the body from those same bytes. Nothing is re-encoded, so two encoders can never disagree about what was signed.
- The call name is signed, so a payload signed for one call is not accepted by another.
- A body names its game and its seat; the server checks the signature with that seat's stored key. `JoinGame` is checked with the key in its own body, which proves the joiner holds it.
- Verification is strict (`verify_strict`), and a key or a signature of the wrong length is refused before any lookup.
- **Freshness:** a move names the number of moves the game had, so an old move is stale and a repeated one is recognised (D7). A read carries no freshness value; replaying a read needs the TLS link to be broken first, and then gives nothing the link did not already give. Alternative: a signed time. Rejected: a phone with a wrong clock could not play.
- Alternative: sign in gRPC metadata. Rejected: the handler sees a decoded message, not the bytes that were signed.

### D4. No accounts, and nothing that says who a seat is

- The database has four tables: `rulesets`, `games`, `seats`, `moves`, and a `meta` table for the schema version. No table and no column holds a user, a device, an address or a name in clear.
- A game id is 16 random bytes. A join secret is 32 random bytes; the server stores only its SHA-256.
- A seat row holds the seat's public key, its name bytes (at most 256, opaque) and its knock handle (at most 128, opaque).
- **No time is stored.** No row has a timestamp, so the database cannot say which games began together. The referee needs no clock.
- The server logs identifiers, counts and sizes only: never a name, a handle, a rack, a seed or a secret.

### D5. Creating and joining

- `CreateGame(players)` needs no signature: there is no one to sign. It draws the game id, the join secret and the seed from the operating system, pins the newest word list and the server's ruleset, and returns the id and the secret.
- An open call can fill a disk, so the settings cap the number of stored games (`max_games`); past it `CreateGame` answers `RESOURCE_EXHAUSTED`.
- `JoinGame` takes the next free seat, in join order. Seat 0 moves first. Alternative: draw the order from the seed. Rejected: a joiner would not know their seat until the game started, and friends can agree who joins first.
- Joining again with the same key and the right secret returns the same seat, so a retry after a lost answer is safe.
- A game is `WAITING` until every seat is taken, then `ACTIVE`. The racks exist from the start, because they come from the seed; a seat is shown its rack only once the game is active.

### D6. The referee replays the game for every request

For each request the server reads the game's row, its seats and its moves, and folds the seed and the moves through the rules crate. It keeps no game in memory between requests.

- So the stored record is the game, by construction: what a restart would rebuild is what every answer is built from.
- A move is accepted like this: replay, apply the new move, and only then store it, all inside one database transaction. A refused move stores nothing.
- Cost: a game is at most a few hundred moves, and a replay takes well under a millisecond on the classic board. Alternative: a cache of live games. Rejected for now: a second source of truth, for a speed a turn-based game does not need.
- A stored game whose ruleset or word list the server no longer has cannot be judged; requests for it answer `FAILED_PRECONDITION`. Old compiled lists stay in the word list folder for this reason.

### D7. A move names the move number it follows

`MakeMoveBody.move_number` is the number of moves the game had when the seat made the move.

- If it equals the game's count, the move is judged.
- If it is one less, and the last stored move is this seat's and equal to the one sent, the answer is the current view with no refusal: the first answer was lost and this is the retry.
- Otherwise the move is refused as `STALE`, with the current view, so the client can catch up.

### D8. Refusals

- A move the rules refuse is not a transport error. `MakeMoveResponse` carries the unchanged view and a `MoveRefusal`: a reason from a fixed list that mirrors the rules crate's refusals, the word or the cell at fault, and the rules crate's English sentence.
- Everything else uses gRPC status codes:

| Status | When |
|---|---|
| `INVALID_ARGUMENT` | A body that cannot be read, an id, key, secret or signature of the wrong length, a player count outside two to four, a name or a handle that is too long |
| `NOT_FOUND` | No such game, no such seat, no such word list |
| `UNAUTHENTICATED` | A signature that does not verify |
| `PERMISSION_DENIED` | A wrong join secret |
| `FAILED_PRECONDITION` | Joining a full game; a game whose ruleset or word list is gone |
| `RESOURCE_EXHAUSTED` | The game cap is reached |

- An unknown game and a bad signature answer differently. A game id is 128 random bits, so telling a stranger that an id exists gives them nothing they can use.

### D9. What a seat sees

`GameView` is made for one seat: the state, every seat's name bytes and score, the board, the bag count, whose turn it is, the move number, the history, the result, the word list identity, the ruleset hash, and that seat's rack.

- Never in any view: another seat's rack, the bag's order, the seed, any knock handle, any public key, the join secret.
- An exchange is shown to the other seats as a count. The seat that made it sees its new rack.
- The ruleset itself travels in the answers to `JoinGame` and `SyncGame` only; a move's answer and the watch stream carry the view alone.
- Racks stay hidden after the game ends. The final scores already count them.

### D10. Following a game

`WatchGame` is a server stream: the current view first, then a new view after every change to the game (a seat joined, a move was accepted). The stream ends after the view of an ended game.

- An in-memory hub holds one broadcast channel per game with a watcher. After a change is stored the service signals the game's channel; each watcher's task reloads the game and sends that seat's view.
- A watcher that falls behind skips to the newest view; views are whole, so nothing is lost.
- The hub holds no game state. After a restart a client connects again.

### D11. Resigning is a move in the rules crate

`Move::Resign` is accepted from any player while the game is running, whoever's turn it is. It ends the game for everyone.

- Final scores are counted as for an ending by passes: each player loses the points left in their rack.
- The player who resigned is never a winner. The winner is the best of the others, by the usual tie rule.
- `GameResult` gains `resigned: Option<usize>`; `Outcome` gains `Resigned`.
- It lives in the rules crate so that a resigned game is still the fold of its seed and its moves, with no second place that ends games.
- Alternative for three and four players: the others play on. Rejected for now: it needs rules for the leaver's tiles and for the turn order, and a friendly game can be started again.

### D12. The knock

- `SetKnockHandle` stores, replaces or (with empty bytes) clears a seat's handle.
- The server knocks when a turn begins for a seat that has a handle and is not the seat that just moved: after a move that leaves the game active, and when the last seat joins. It does not knock when a game ends.
- The knock happens after the move is stored and never changes the answer to the mover: it runs as its own task, and a failure is logged with the game's move number and nothing else. It is not retried.
- `KnockTarget` is a small trait: `knock(handle)`. The real target, `GrpcKnock`, calls `vyrds.v1.KnockService/Knock` at the configured address with the handle as the only field. Tests use a recording double from `tests/support`.
- With no `[knock]` section in the settings there is no target and nothing is sent.
- The request holds the handle and nothing else: no game, no seat, no count, no token. Who may knock is for the receiving end to decide; both run on one machine in the planned deployment.

### D13. Settings

A TOML file, named on the command line: `vyrds-server serve --config <path>`.

| Key | Meaning |
|---|---|
| `listen` | The address and port to listen on |
| `data_dir` | The folder for `vyrds.sqlite3` |
| `ruleset` | The ruleset file for new games |
| `word_lists` | The compiled word list files; new games pin the newest |
| `max_games` | The cap on stored games (default 100,000) |
| `[tls] certificate`, `[tls] private_key` | PEM files |
| `[knock] address`, `[knock] ca_certificate` | The knock target and, optionally, the certificate to trust for it |

- Relative paths are read from the folder of the settings file.
- An unknown key is refused, so a typing mistake cannot silently disable a setting.
- The example file, `crates/server/vyrds-server.example.toml`, holds placeholders only: a loopback address with port 0, and a host under the reserved `.invalid` name. A test reads it.

### D14. TLS always

The server has no plaintext mode. `serve` fails to start without a certificate and a key.

- For local play and for tests, `vyrds-server dev-cert --out <folder>` writes a self-signed certificate and key (names: `localhost`, `127.0.0.1`, `::1`, and `10.0.2.2` for an Android emulator, plus any `--name`). A client trusts that certificate file and nothing else.
- TLS is rustls with the `ring` provider, through tonic's `tls-ring` feature: it builds for phones without a C toolchain for a crypto library.

### D15. Storage

- `rusqlite` with bundled SQLite, one connection behind a mutex, used from blocking tasks. WAL mode, foreign keys on.
- A ruleset is stored once, as the bytes of its `Ruleset` message, under the SHA-256 of those bytes. A game points at its ruleset by that hash and holds its word list's identity as text.
- The schema version is in `meta`; opening a database with a newer version fails.

### D16. The generated code is committed

`crates/proto/src/generated/vyrds.v1.rs` is made by `tonic-prost-build` and committed.

- A test regenerates it into a temporary folder with a vendored `protoc` and compares; run with `VYRDS_UPDATE_GENERATED=1` it rewrites the committed file. So no build script, and no `protoc` needed to build the workspace.
- The file is pulled in with `include!`, which keeps `cargo fmt` away from it.
- `buf lint` runs in CI with the `STANDARD` rules. No remote plugin is used, so no file leaves the machine.

### D17. Tests

- Every rule variant is a fast test with no listener: the referee's decisions directly, the store on a temporary file, the service's methods called as plain functions.
- Three tests start a real server in a temporary folder, one per full-path flow: two seats play a whole game over TLS while one of them watches; a server is stopped and started and a game goes on exactly where it was; the real knock target reaches a listening `KnockService`.

### D18. Decided while building

- **Rust 1.89:** the workspace's `rust-version` goes from 1.88 to 1.89, which `rusqlite` 0.44 needs.
- **A knock over `https://` with no `ca_certificate`** trusts the public web authorities; with one, only that certificate. An `http://` address is taken for a target on the same machine.
- **A seat inside the player count that nobody has taken yet** answers `NOT_FOUND`, like a seat outside it.
- **A waiting game** refuses a move as `NOT_STARTED` before it looks at the move number.
- **A stored game that cannot be read** answers `INTERNAL` with a fixed message.
- **Game ids are not logged.** A log line carries a time, and the database stores none; a logged id would bring the time back.
- **The tables are `WITHOUT ROWID`,** so they do not keep the order their rows were written in.

## Risks / Trade-offs

- **[A read can be replayed by someone who broke TLS]** → accepted (D3); such a reader already sees the answers.
- **[Anyone who reaches the server can open games]** → capped by `max_games`; a rate limit belongs to the front of the deployment.
- **[Replay on every request]** → measured as cheap; a cache can be added behind the same store API.
- **[Resigning ends a four-player game for all]** → accepted (D11), one rule in one function.
- **[The knock is not retried]** → a lost knock means a late alert, not a lost turn; the player sees the game on next open.
- **[The seed is trusted to the operator]** → it is the referee's job (O6); a fairness proof is left possible, not built.
- **[`ring` and bundled SQLite are C code]** → both build with the standard toolchains for the targets in view.

## Open Questions

None that block. For the owner to confirm later, from the plan's list: whether a knock handle should rotate and how a dead one is cleaned up.

Decided here unless the owner says no: one `MakeMove` call (D2); seats in join order (D5); no time stored (D4); a resignation ends the game for every seat (D11); racks stay hidden after the end (D9); no plaintext mode (D14); a game cap in place of a rate limit (D5).
