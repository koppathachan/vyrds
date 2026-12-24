# Test plan

## Where tests live

- Only in `<crate>/tests/`. Each file is an integration-test binary that sees the crate as an external user does (like a Go `_test` package).
- NEVER `#[cfg(test)]`, `mod tests` or `#[test]` in `src/`.
- Tests use only `pub` items. Needing a private item means the public API is missing something or the test is testing implementation.
- Binary crates expose logic through `src/lib.rs` so tests can drive it; `main.rs` only wires.

## Test pyramid

| Layer | What it proves | Speed | How many |
|---|---|---|---|
| Core test | One rule variant: a refusal, a limit, a kind, a timer | ms, no server, no I/O | One per variant |
| Flow test | A full path: devices converging, ordering, restart, TLS | seconds, starts a server | Exactly one per flow |

- When a flow test fails on a rule, add the core test for that rule; don't add another flow test.
- Slow flow tests dominate wall time. On small CI runners, serialise tests that start an in-process server with a shared semaphore of 1 in `tests/support/` instead of letting them starve each other.

## Sans-I/O cores

Decision logic lives in pure modules that take inputs and return decisions: no clock, no network, no store. They are `pub` modules of their crate, documented as internal API (e.g. `client::engine::step`, `server::membership::decision`), so `tests/` can drive them without `#[cfg(test)]`. The I/O shell around them stays thin and is covered by flow tests.

Each core gets a purity test:

```rust
// tests/membership_purity.rs
const FORBIDDEN: [&str; 5] = ["tokio", "std::net", "crate::store", "SystemTime::now", "Instant::now"];

#[test]
fn membership_decision_does_no_io() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/membership/decision");
    for entry in std::fs::read_dir(&dir).expect("read core dir") {
        let path = entry.expect("dir entry").path();
        let src = std::fs::read_to_string(&path).expect("read source");
        for banned in FORBIDDEN {
            assert!(!src.contains(banned), "{} uses {banned}", path.display());
        }
    }
}
```

Time and randomness enter a core as arguments (`now: u64`, a seeded RNG), never by calling the clock.

## Naming

- One file per capability: `tests/<capability>.rs`, snake_case, named after the behaviour it covers (`blob_upload.rs`, `invite_expiry.rs`, `graceful_stop.rs`), not after a source file.
- Test functions state the behaviour: `rejects_frame_longer_than_limit`, `expired_invite_is_refused`.

## Shared helpers

```
tests/
  support/
    mod.rs        helpers: temp dirs, fixtures, test servers, builders
  blob_upload.rs
```

```rust
// tests/blob_upload.rs
mod support;

use engine::blobs::{BlobError, BlobStore};

#[test]
fn rejects_blob_over_limit() {
    let dir = support::temp_dir();
    let store = BlobStore::open(dir.path()).expect("open store");
    let err = store.put(&[0; support::LIMIT + 1]).unwrap_err();
    assert!(matches!(err, BlobError::TooLarge { .. }));
}
```

- `tests/support/mod.rs` (directory form) so Cargo does not compile it as its own test binary.
- Start `support/mod.rs` with `#![allow(dead_code, clippy::unwrap_used, clippy::expect_used, reason = "shared test helpers")]`: clippy's test allowances cover only `#[test]` functions, not helpers, and each test binary uses a subset of them.
- Fixtures go in `tests/fixtures/`, read via `env!("CARGO_MANIFEST_DIR")`.

## Rules

- `.unwrap()`/`.expect()` allowed in `#[test]` functions (`clippy.toml`) and in `tests/support/` (module attribute above); prefer `expect("context")`.
- Each test creates its own temp dirs (`tempfile`), ports (bind `127.0.0.1:0`) and data. No shared mutable state between tests; no ordering assumptions.
- NEVER touch real servers, real config, or user data.
- Async tests: `#[tokio::test]`; add `flavor = "multi_thread"` only when the code under test needs it.
- Slow or environment-bound tests: `#[ignore = "reason"]`, run explicitly with `cargo test -- --ignored`.
- Every new `pub` function or behaviour gets at least one test in the matching capability file.
- Test untrusted-input paths with malformed, truncated and oversized input; they must return errors, never panic.
