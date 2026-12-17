# 01: Workspace and validation foundation

**What to build:** A contributor can build and test the Rust workspace locally, and CI checks formatting, linting, and tests. Test data can be fetched repeatably without vendoring data of unclear licensing.

**Blocked by:** None (can start immediately).

**Status:** resolved

- [x] Workspace structure is established for the planned framework components and machine examples.
- [x] CI runs formatting, clippy with warnings denied, and tests.
- [x] `cargo test` succeeds from the workspace root, including when crates have no tests yet.
- [x] A script downloads test data into the designated ignored or submodule location.
- [x] Progress documentation records the completed foundation and the exact validation command/results.
