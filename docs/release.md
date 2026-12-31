# 0.1.0 release readiness

The six Rust libraries are prepared for a first release. The workspace
machines are runnable examples with `publish = false`. The original
project code and documentation use the [MIT license](../LICENSE). External
ROMs and processor datasets retain their upstream terms and stay outside
the archives.

## Names and dependencies

The GitHub API confirmed [razzat008/emulatorverse](https://github.com/razzat008/emulatorverse)
as the existing project repository. The crates.io sparse index returned
HTTP 404 for `emulatorverse` and each name below during the release check.
An absent entry does not reserve a name. There is no umbrella crate.

| Package | Role | Workspace dependencies |
| --- | --- | --- |
| `emulatorverse-core` | Public bus and machine interfaces | None |
| `emulatorverse-spec` | Internal parser and bundled 6502 source | None |
| `emulatorverse-codegen` | Internal Rust generator | spec |
| `emulatorverse-cpu6502-reference` | Readable baseline for comparisons | core |
| `emulatorverse-cpu6502` | Generated CPU for machine authors | core, codegen and spec at build time, reference for tests |
| `emulatorverse-devices` | Public memory and I/O helpers | core and generated CPU for tests |

Release in the order shown when publishing individually. The parser and
generator dependencies use exact versions because their model and generated
interfaces are internal. The [format reference](spec-format.md) documents
this version. The CPU build obtains the description from `SPEC_6502` in
the parser archive. `specs/6502.spec` is a compatibility link for existing
checkout paths.

## Verification

Use a clean checkout with stable Rust and SDL2 development libraries.
Prepare the [pinned test data](../tests/README.md) before enabling all
features and ignored tests. The release candidate was checked locally
with Rust and Cargo 1.101.0. The local packaging checks used `--allow-dirty`
to include pending changes. Omit that flag for release builds.

```sh
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-features --all-targets -- -D warnings
RUSTDOCFLAGS='-D warnings -D missing_docs' cargo doc --locked --workspace --no-deps --all-features
cargo run --locked -p emulatorverse-cpu6502 --example step
cargo run --locked -p emulatorverse-machine-toy --example counter
cargo test --locked --workspace --all-features --release -- --include-ignored
bash tests/test-fetch-test-data.sh
cargo bench --locked -p emulatorverse-cpu6502 --bench dispatch
cargo package --locked --workspace --exclude 'emulatorverse-machine-*'
cargo publish --dry-run --locked --workspace --exclude 'emulatorverse-machine-*'
```

Cargo verifies the packages together so the unpublished dependencies are
available during verification. Inspect `target/package/*.crate` for each
README, license, and intended source set. Confirm the parser includes
`6502.spec` and that no fixtures are included. Compare the benchmark with
the [recorded results](benchmarks.md) on comparable hardware.

## Publication boundary

The checks above stop before any upload. Before publishing, verify ownership
of the registry account, ensure the release commit and linked documentation
are available on GitHub, and review the package list and versions. Publishing
allocates names and versions on the public registry. Only an authorized
maintainer should run the final command without `--dry-run`. After upload,
verify each registry entry and docs.rs build against the release commit.
