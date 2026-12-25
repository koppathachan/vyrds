## MODIFIED Requirements

### Requirement: The client's core does no I/O
The key, invite, name and request modules of the client MUST do no I/O: no network, no file, no clock. Random bytes are given to them. The table is the crate `vyrds-table`, which the client uses for every snapshot and preview and re-exports as `vyrds_client::table`; the client MUST hold no copy of it.

#### Scenario: The core sources are clean
- **WHEN** the sources of those modules are scanned
- **THEN** none names the network, the file system, the clock, tokio or tonic

#### Scenario: The client holds no table sources
- **WHEN** the sources of `vyrds-client` are listed
- **THEN** there is no `table` folder among them
