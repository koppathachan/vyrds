# server-deploy Specification

## Purpose
The files for running the server as its own systemd service, with placeholders only.
## Requirements
### Requirement: The server runs as its own service
The repository SHALL ship a systemd unit that runs `vyrds-server serve` with a settings file from `/etc/vyrds`, as the system user `vyrds`, with `/var/lib/vyrds` as its private state folder, and a declaration of that user for `systemd-sysusers`. The unit MUST NOT run as root, MUST deny new privileges, MUST keep the file system read-only outside its state folder, and MUST restart the server when it fails.

#### Scenario: The unit names its own user and folder
- **WHEN** `deploy/vyrds-server.service` is read
- **THEN** it sets the user and the group `vyrds`, the state directory `vyrds`, and starts `vyrds-server serve --config /etc/vyrds/vyrds-server.toml`

#### Scenario: The unit is locked down
- **WHEN** the unit is read
- **THEN** it sets `NoNewPrivileges=true`, `ProtectSystem=strict`, `ProtectHome=true`, `PrivateTmp=true`, an empty capability set and `Restart=on-failure`

#### Scenario: The user is declared
- **WHEN** `deploy/vyrds.sysusers.conf` is read
- **THEN** it declares the user `vyrds` with no login shell

### Requirement: The settings template becomes a valid settings file
The repository SHALL ship a settings template whose only values to fill in are placeholders written between `@` signs. With its placeholders filled, the template MUST be read by the server's settings reader without error, and MUST set every key the server requires. A template that was not filled in MUST NOT be accepted.

#### Scenario: A filled template is read
- **WHEN** the placeholders of `deploy/vyrds-server.toml.template` are replaced with a loopback address, a port and a knock address, and the result is read as settings
- **THEN** reading succeeds, with the data folder `/var/lib/vyrds`, a certificate and a key under `/etc/vyrds/tls`, and a knock target

#### Scenario: An unfilled template is refused
- **WHEN** the template is read as settings with its placeholders in place
- **THEN** reading fails and names the `listen` key

### Requirement: The deploy files hold placeholders only
No file under `deploy/` SHALL name an address, a port or a host of any deployment. The deploy note MUST say what each placeholder means and MUST say that nothing in the repository deploys the server.

#### Scenario: No address is in the files
- **WHEN** every file under `deploy/` is scanned
- **THEN** none holds an IPv4 or IPv6 address, a port number, or a host name other than the repository's own link

#### Scenario: Every placeholder is explained
- **WHEN** the placeholders of the template are listed
- **THEN** the deploy note explains each one

