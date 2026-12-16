# Test data

Test datasets are fetched locally and are not committed by default. Before
fetching or using a dataset, review its upstream license and terms. Pin an
immutable upstream commit when reproducibility matters.

Use `scripts/fetch-test-data.sh <name> <git-url> <revision>` to fetch a
dataset into `tests/data/<name>`. The script accepts Git repositories and
explicit branches, tags, or commit identifiers; no test ROMs are implicitly
downloaded by CI.
