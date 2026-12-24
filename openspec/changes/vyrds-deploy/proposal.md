## Why

The server runs from a checkout today. To run on a machine that also runs other services it needs to be its own service: its own system user, its own data folder, started and restarted by the system. The files for that belong beside the server, and must not carry any detail of a real deployment.

## What Changes

- Add `deploy/vyrds-server.service`: a systemd unit that runs `vyrds-server serve` as the user `vyrds`, with a private state folder and a locked-down sandbox.
- Add `deploy/vyrds.sysusers.conf`: the system user.
- Add `deploy/vyrds-server.toml.template`: the settings file with placeholders for the address, the port and the knock target.
- Add `deploy/README.md`: a short deploy note.
- Add tests that keep the files honest: the template becomes a valid settings file once its placeholders are filled, and no file under `deploy/` names an address, a port or a host.

Nothing is deployed by this change. Not in it: scripts that copy files to a machine, real addresses, the relay in front of the server, the receiving end of the knock, packaging.

## Capabilities

### New Capabilities

- `server-deploy`: the service unit, the system user, the settings template, the deploy note, and the rule that they hold placeholders only.

### Modified Capabilities

None.

## Impact

- **Files:** a new folder `deploy/`.
- **Code:** one new test file in `crates/server/tests/`; no source change.
- **Dependencies:** none.
- **Operations:** nothing runs anywhere until a person follows the note.
