# example-app Specification

## Purpose
A small iOS and Android app that plays a real game against a local server through the bridge, to prove the widget and the client together.
## Requirements
### Requirement: The bridge holds glue only
`crates/bridge` SHALL expose the client crate to Dart with `flutter_rust_bridge` 2.12.0 and MUST hold no game logic: each of its functions passes values to `vyrds-client` and back. It is the only crate in which `unsafe` code is allowed. The generated bindings, Rust and Dart, SHALL be committed.

#### Scenario: The bridge pins its generator
- **WHEN** the bridge's manifest and the example app's `pubspec.yaml` are read
- **THEN** both name `flutter_rust_bridge` at exactly 2.12.0

#### Scenario: The bindings are in the repository
- **WHEN** the repository is checked out fresh
- **THEN** `flutter analyze` passes for the example app with no generation step

#### Scenario: Only the bridge allows unsafe code
- **WHEN** the lint tables of the workspace's crates are read
- **THEN** every crate but `vyrds-bridge` forbids `unsafe` code

### Requirement: The example app implements GameBackend through the bridge
The example app SHALL give the game screen of `vyrds_ui` a `GameBackend` that is backed by one seat of the client crate through the bridge, and map the bridge's values to the widget's models. It MUST hold no code of any other app.

#### Scenario: A bridge snapshot becomes a widget snapshot
- **WHEN** a snapshot from the bridge with a board tile, a rack, two seats and a result is mapped
- **THEN** the widget's snapshot holds the same tile, rack, seats and result

### Requirement: The example app plays a real game against a local server
The example app SHALL take the server's address and its certificate as settings, with nothing built in, let a person open a game and copy its invite, join a game from an invite, and switch between two profiles with separate root secrets, so that two players can finish a game on one device against a server on the same machine.

#### Scenario: Two players finish a game on a simulator
- **WHEN** the example app runs on a simulator against a local server, the first profile opens a game and joins it, the second profile joins with the invite, a word is placed by drag and drop, and the players go on until the game ends
- **THEN** the app shows the final scores and the winner

#### Scenario: No address is built in
- **WHEN** the app is started with no settings
- **THEN** it asks for the server's address and certificate before anything else

