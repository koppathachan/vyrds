# server-config Specification

## Purpose
The server's settings file, its limits, its TLS files and the local certificate for play on one machine.
## Requirements
### Requirement: The server reads its settings from a file
The server SHALL read a TOML settings file named on its command line: the address to listen on, the data folder, the ruleset file, the word list files, the cap on stored games, the TLS certificate and key, and optionally the knock target. A relative path is read from the folder of the settings file. A missing file, a missing key, an unknown key or a value of the wrong kind MUST stop the server with a message that names the file and the key. The repository ships an example file that holds placeholders only.

#### Scenario: The example file is read
- **WHEN** the shipped example settings file is read
- **THEN** it gives a loopback address with port 0, the classic ruleset, the shipped word list and no knock target

#### Scenario: The example names no real place
- **WHEN** the example file is scanned
- **THEN** every address in it is a loopback address with port 0 or a host under `.invalid`

#### Scenario: A relative path follows the file
- **WHEN** a settings file in one folder names `words/list.vwl`
- **THEN** the word list is read from that folder's `words/list.vwl`

#### Scenario: An unknown key is refused
- **WHEN** a settings file holds the key `lisen`
- **THEN** reading fails with a message that names the file and `lisen`

#### Scenario: A missing key is refused
- **WHEN** a settings file has no `data_dir`
- **THEN** reading fails with a message that names the file and `data_dir`

### Requirement: The server speaks only TLS
The server SHALL serve gRPC over TLS with the certificate and key from its settings, and MUST NOT start without them. The `dev-cert` command SHALL write a self-signed certificate and key for local play, valid for `localhost`, the loopback addresses and any name given.

#### Scenario: A client that trusts the certificate connects
- **WHEN** a server is started with a certificate from `dev-cert` and a client trusts that certificate
- **THEN** the client's calls are served

#### Scenario: A plaintext client is not served
- **WHEN** a client connects to the server without TLS
- **THEN** its call fails

#### Scenario: No certificate, no server
- **WHEN** the settings name a certificate file that does not exist
- **THEN** the server ends with a message that names the file

### Requirement: The server keeps its data in its own folder
The server SHALL keep everything it stores in one SQLite file, `vyrds.sqlite3`, in the configured data folder, and SHALL create the folder's database on first start. It MUST refuse to open a database whose schema version is newer than its own.

#### Scenario: A first start makes the database
- **WHEN** a server is started on an empty data folder
- **THEN** `vyrds.sqlite3` exists there with the current schema version

#### Scenario: A newer database is refused
- **WHEN** a database's schema version is one more than the server's
- **THEN** opening it fails with both versions in the message

