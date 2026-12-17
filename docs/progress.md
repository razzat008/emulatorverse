# Progress

## Phase 0: Scaffolding

- Workspace manifests and the planned crate/machine package skeletons are in place.
- CI is configured for formatting, clippy, workspace tests, and the test-data fetch-script regression test.
- Test data is fetched on demand at an explicit revision; downloads are ignored and upstream licensing must be checked.
- Local verification passed:
  - `cargo fmt --all -- --check`
  - `cargo clippy --workspace --all-targets -- -D warnings`
  - `cargo test --workspace` (all packages and doc tests passed; zero tests are currently defined)
  - `bash tests/test-fetch-test-data.sh` (local Git fixture fetch and duplicate-destination rejection passed)
- Hosted CI passed for the pushed workspace commit:
  - `gh run view 49987423435 --json conclusion,status,displayTitle` (`conclusion: success`)
- Phase 0 complete.

## Phase 1: Reference 6502 core

- The reference core now has the initial hard-case instruction slice and bus-trace tests.
- The bus contract is recorded in `docs/decisions.md`: reads repeat while RDY is low, writes proceed, open bus is bus-owned, and interrupt polling is specified at the penultimate instruction cycle.
- Local validation for the initial slice passed:
  - `cargo test -p emulatorverse-cpu6502-reference` (15 bus/state tests passed)
  - `cargo check -p emulatorverse-cpu6502-reference`
  - `cargo clippy -p emulatorverse-cpu6502-reference --all-targets -- -D warnings`
  - `cargo fmt --all -- --check`
- Phase 1 remains in progress; the full documented opcode set and Klaus Dormann and Tom Harte suites are still required.
