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

- The reference core implements all documented NMOS 6502 opcodes, addressing modes, flags, read-modify-write cycles, interrupt entry/return, and bus-visible dummy cycles.
- The bus contract is recorded in `docs/decisions.md`: reads repeat while RDY is low, writes proceed, open bus is bus-owned, and interrupt lines are sampled at the documented instruction boundary.
- Test data is fetched at pinned revisions into ignored local storage; the Tom Harte repository has no declared license and is not redistributed.
- Validation passed:
  - `cargo test -p emulatorverse-cpu6502-reference --features conformance` (20 focused bus/state tests, Klaus functional and interrupt traps, and all 151 documented-opcode SingleStepTests passed)
  - `cargo test --workspace --all-features`
  - `cargo clippy --workspace --all-targets --all-features -- -D warnings`
  - `cargo fmt --all -- --check`
  - `bash tests/test-fetch-test-data.sh`
- `docs/reference-core.md` records the behavior patterns observed in the reference implementation for the next spec-design phase.
- Phase 1 complete.

## Phase 2: CPU-spec design

- `docs/spec-design.md` was reviewed and approved by the human owner on 2026-12-17.
- The accepted grammar boundary and alternatives are recorded in `docs/decisions.md`.
- Phase 2 complete.

## Phase 3: Spec parser and data model

- `crates/spec` parses the approved declaration grammar into typed address, cycle-profile, operation, opcode, undocumented-table, and overlay models.
- The checked-in `specs/6502.spec` base file parses, including the supported variant feature overlays.
- Parser diagnostics include source path, line, and column. Validation rejects duplicate declarations/opcodes, unknown references, invalid access/profile combinations, invalid branches, and unsupported overlay operations. Overlay changes resolve against the declared parent variant, including inherited additions and removals.
- Canonical pretty-print round-trips are covered by tests.
- Validation passed:
  - `cargo test --workspace --all-features` (31 tests passed, including 8 spec-parser/model tests)
  - `cargo clippy -p emulatorverse-spec --all-targets -- -D warnings`
  - `cargo fmt --all -- --check`
- Phase 3 complete.

## Phase 4: Generated documented CPU

- `emulatorverse-cpu6502` uses its build script to parse checked-in `specs/6502.spec` and generate a local Rust dispatch through `emulatorverse-codegen`; no network or runtime generator is used.
- The spec declares all 151 documented NMOS 6502 opcodes, and generated dispatch covers their read, write, read-modify-write, branch, stack, and control-flow behavior across the supported addressing modes.
- Generated arms carry source-spec locations. Snapshot tests cover generated output; differential tests compare registers, status, memory, cycles, and ordered bus traces against the reference CPU, including indexed/page-crossing, branch boundary, indirect-pointer-wrap, and seeded instruction cases.
- The generated CPU passes both Klaus Dormann functional/interrupt programs and all documented-opcode Tom Harte SingleStepTests, including bus traces.
- Validation passed:
  - `cargo test --workspace --all-features`
  - `cargo clippy --workspace --all-targets --all-features -- -D warnings`
  - `cargo fmt --all -- --check`
- Phase 4 complete.
