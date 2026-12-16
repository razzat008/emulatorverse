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
- Phase 0 is not declared complete until the configured CI run is green.
