# Test data

Test datasets are fetched locally and are not committed by default. Before
fetching or using a dataset, review its upstream license and terms. Pin an
immutable upstream commit when reproducibility matters.

Fetch the test suites at their pinned revisions:

```sh
scripts/fetch-test-data.sh tom-harte-6502 https://github.com/SingleStepTests/ProcessorTests.git bb11756436da8fd16cce86aef63dc6725f48836f 6502/v1
scripts/fetch-test-data.sh klaus-functional https://github.com/Klaus2m5/6502_65C02_functional_tests.git 7954e2dbb49c469ea286070bf46cdd71aeb29e4b bin_files
scripts/prepare-klaus-interrupt-test.sh
cargo test -p emulatorverse-cpu6502-reference --features conformance
```

The Tom Harte repository does not declare a repository license; use the local
download for testing only and do not redistribute it. The Klaus test data is
GPL-3.0. Check upstream terms before redistributing or publishing test data.
The interrupt test preparation script uses the upstream AS65 assembler.

The fetch script accepts Git repositories and explicit branches, tags, or
commit identifiers; no test ROMs are implicitly downloaded by normal CI.
Optional sparse paths can be passed after the revision to fetch selected
directories from a larger repository.
