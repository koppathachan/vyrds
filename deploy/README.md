# Running the Vyrds server as a service

Files for running `vyrds-server` under systemd, as its own service with its own system user and its own data folder. They hold placeholders only: no address, port or host name of any deployment is in this repository, and none may be added. Nothing in this repository deploys the server: a person copies these files and fills them in by hand.

| File | Goes to | What it is |
|---|---|---|
| `vyrds-server.service` | `/etc/systemd/system/` | The service unit |
| `vyrds.sysusers.conf` | `/etc/sysusers.d/vyrds.conf` | The system user `vyrds` |
| `vyrds-server.toml.template` | `/etc/vyrds/vyrds-server.toml` | The settings, with `@PLACEHOLDERS@` to fill in |

## What "its own service" means

- **Its own user:** `vyrds`, with no login shell and no other rights.
- **Its own data:** `/var/lib/vyrds/vyrds.sqlite3`, created by the unit, readable by that user only.
- **Its own port:** set in the settings file.
- **Nothing shared:** it never opens another service's files, and no other service opens its database. The only link to another service is the knock for turn alerts, an outbound call to the address under `[knock]`.

## Steps

1. Build for the machine: `cargo build --release -p vyrds-server --target <target triple>`.
2. Copy the program to `/usr/local/bin/vyrds-server`.
3. Copy `data/classic.json` to `/usr/local/share/vyrds/` and every `data/words/vyrds-words-*.vwl` to `/usr/local/share/vyrds/words/`.
4. Install the user: copy `vyrds.sysusers.conf`, then `systemd-sysusers`.
5. Put the TLS certificate and key in `/etc/vyrds/tls/`, owned by `root:vyrds`, mode `0640` for the key.
6. Copy the settings template to `/etc/vyrds/vyrds-server.toml`, mode `0640`, owner `root:vyrds`, and replace every `@PLACEHOLDER@`.
7. Copy the unit, then `systemctl daemon-reload` and `systemctl enable --now vyrds-server`.
8. Check: `systemctl status vyrds-server` and `journalctl -u vyrds-server`.

The unit was written for systemd and checked by reading and by this repository's tests. It has not been started on a machine: step 8 is its first real check.

The server never logs names, racks, seeds or secrets: only identifiers, counts and sizes.

## Placeholders

| Placeholder | Meaning |
|---|---|
| `@LISTEN_ADDRESS@` | The address to listen on |
| `@LISTEN_PORT@` | The port to listen on |
| `@KNOCK_ADDRESS@` | The URL of the knock target, or remove the `[knock]` section |

## Upgrade, backup, move

- **Upgrade:** replace the program, add any new word list file beside the old ones, restart. Old word lists stay: a stored game is judged by the list it started with.
- **Backup:** the one file `/var/lib/vyrds/vyrds.sqlite3` (with its `-wal` file, or after a stop).
- **Move to another machine:** that file, the settings and the certificate.

## Not here

Where a deployment's real values live, how the server is reached from outside, and the receiving end of the knock are outside this repository.
