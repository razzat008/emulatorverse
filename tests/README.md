# Test data

Test datasets are fetched locally and are not committed by default. Before
fetching or using a dataset, review its upstream license and terms. Pin an
immutable upstream commit when reproducibility matters.

Fetch the test suites at their pinned revisions:

```sh
scripts/fetch-test-data.sh tom-harte-6502 https://github.com/SingleStepTests/ProcessorTests.git bb11756436da8fd16cce86aef63dc6725f48836f 6502/v1 nes6502/v1
scripts/fetch-test-data.sh klaus-functional https://github.com/Klaus2m5/6502_65C02_functional_tests.git 7954e2dbb49c469ea286070bf46cdd71aeb29e4b bin_files
scripts/prepare-klaus-interrupt-test.sh
cargo test -p emulatorverse-cpu6502-reference --features conformance
cargo test --release -p emulatorverse-cpu6502 --features conformance --test single_step_tests
```

For an existing sparse checkout containing only the 6502 tests, add the NES
fixtures with `git -C tests/data/tom-harte-6502 sparse-checkout add nes6502/v1`.

The Tom Harte repository does not declare a repository license; use the local
download for testing only and do not redistribute it. The Klaus test data is
GPL-3.0. Check upstream terms before redistributing or publishing test data.
The interrupt test preparation script uses the upstream AS65 assembler.

The fetch script accepts Git repositories and explicit branches, tags, or
commit identifiers; no test ROMs are implicitly downloaded by normal CI.
Optional sparse paths can be passed after the revision to fetch selected
directories from a larger repository.

## NES conformance

Review the [NES test collection](https://github.com/christopherpow/nes-test-roms)
and individual authors' terms before fetching. Keep the files local.
The following commands fetch the pinned fixtures and explicitly run the
two ignored integration tests:

```sh
scripts/fetch-test-data.sh nes https://github.com/christopherpow/nes-test-roms.git 95d8f621ae55cee0d09b91519a8989ae0e64753b other apu_test instr_test-v5 ppu_vbl_nmi
cargo test --release -p emulatorverse-machine-nes --test conformance -- --ignored --nocapture
```

`nestest` compares PC, registers, status, stack pointer, PPU position and
elapsed cycles for all 8,991 reference entries, starting at `$C000`.
`test_roms` checks the status signature in cartridge RAM for each of 16
instruction tests, 10 vblank/NMI tests, and 8 APU tests. The ordinary NES
integration tests build their own cartridges and require no downloads.
