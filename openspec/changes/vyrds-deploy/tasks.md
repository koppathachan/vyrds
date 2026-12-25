## 1. The deploy files

- [x] 1.1 Add `deploy/vyrds-server.service` with the user, the state and configuration directories, the start command, the restart rule and the sandbox of design decision D3
- [x] 1.2 Add `deploy/vyrds.sysusers.conf`
- [x] 1.3 Add `deploy/vyrds-server.toml.template` with the `@NAME@` placeholders
- [x] 1.4 Add `deploy/README.md`: what "its own service" means, the steps, the placeholders, upgrade, backup, what is not here

## 2. Tests

- [x] 2.1 Test `server-deploy/the-server-runs-as-its-own-service`: read the unit and the user declaration
- [x] 2.2 Test `server-deploy/the-settings-template-becomes-a-valid-settings-file`: fill the placeholders and read the result with the server's settings reader; read the unfilled template
- [x] 2.3 Test `server-deploy/the-deploy-files-hold-placeholders-only`: scan every file under `deploy/`; check the note explains each placeholder

## 3. Done

- [x] 3.1 `cargo fmt --all --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings` and `cargo test --workspace --locked` pass
- [x] 3.2 `openspec validate vyrds-deploy --strict` passes
- [x] 3.3 Update `README.md` with the `deploy/` folder
