## Context

`vyrds-server serve --config <path>` reads a TOML settings file, serves TLS, and keeps one SQLite file in its data folder. The plan (O19) hosts it on the machine that runs the chat server, as a separate service: its own program, system user, data folder, port and service unit. The two services meet only at the knock. No address or port of the deployment goes into the repository.

## Goals / Non-Goals

**Goals:**

- Files a person can copy to a Linux machine with systemd and have the server run as its own service.
- A service that can read and write only what it needs.
- Files that cannot leak a deployment's details, checked by a test.

**Non-Goals:**

- Deploying. No script here contacts a machine.
- The relay or proxy in front of the server, certificates from a public authority, firewall rules.
- Packages (`.deb`), containers, other init systems.
- Deleting old games, log shipping, metrics.

## Decisions

### D1. systemd, with the state folder made by the unit

`StateDirectory=vyrds` gives `/var/lib/vyrds`, owned by the service user, mode `0700`. `ConfigurationDirectory=vyrds` names `/etc/vyrds`. The unit starts `/usr/local/bin/vyrds-server serve --config /etc/vyrds/vyrds-server.toml`.

- `Restart=on-failure` with a five-second pause.
- It starts after the network is up, because it binds an address from its settings.

### D2. Its own user, declared for `systemd-sysusers`

`vyrds.sysusers.conf` declares the system user `vyrds` with no login shell and `/var/lib/vyrds` as its home.

- Alternative: `DynamicUser=yes`. Rejected: the user id could change between starts on older systemd versions when the state folder is moved, and a fixed user is easier to reason about for backups and for the key file's group.

### D3. The sandbox

The unit drops every capability and denies new privileges; the file system is read-only except the state folder (`ProtectSystem=strict`); home folders, devices, kernel settings and other processes are hidden; only IPv4 and IPv6 sockets are allowed; the system call filter is the service set without the privileged and resource groups; memory cannot be both writable and executable.

- The server needs none of what is denied: it reads its settings, its certificate, the ruleset and the word lists, writes its database, listens on one port and makes one kind of outbound call.
- The port is expected to be above 1023, so no capability is needed to bind it.

### D4. The settings template uses `@NAME@` placeholders

`@LISTEN_ADDRESS@`, `@LISTEN_PORT@`, `@KNOCK_ADDRESS@`. Every other value is a fixed path under `/etc/vyrds`, `/var/lib/vyrds` or `/usr/local/share/vyrds`.

- A placeholder in `@` signs is not valid where an address is expected, so a template that was not filled in stops the server at start with the key named, instead of running with a wrong value.
- A test fills the placeholders with loopback values, reads the result with the server's own settings reader, and checks that the template sets every key the server requires, the cap on games and the knock target.

### D5. Placeholders only, checked

A test scans every file under `deploy/` and fails on an IPv4 or IPv6 address, a port number after a colon, or a host name with a dot, outside a short allowed list (the project's own repository link in the unit's documentation line).

### D6. What is not verified here

`systemd-analyze verify` needs a Linux machine with systemd. The unit is checked by the tests above and by reading; the note says so.

## Risks / Trade-offs

- **[The unit was never started on a real systemd]** → the note lists `systemctl status` and the journal as the first check; the sandbox uses long-established directives only.
- **[A strict sandbox blocks something the server needs later]** → each directive is one line to relax.
- **[Fixed paths do not suit every machine]** → they are plain text in two files.

## Open Questions

Where a deployment's real values and scripts live (plan, open question 1a) is the owner's to decide; nothing here depends on it.
