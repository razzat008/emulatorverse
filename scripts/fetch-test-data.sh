#!/usr/bin/env bash
set -euo pipefail

usage() {
    cat <<'USAGE'
Usage: fetch-test-data.sh <name> <git-url> <revision> [sparse-path ...]

Fetch a test-data repository at an explicit branch, tag, or commit into
tests/data/<name>. Set TEST_DATA_DIR to use another destination (for example,
in tests). Optional sparse paths limit downloaded files to selected
directories.

Prefer an immutable commit revision for reproducible test data. Check the
upstream license and terms before fetching or using any dataset.
USAGE
}

if [[ $# -lt 3 ]]; then
    usage >&2
    exit 2
fi

name="$1"
repository_url="$2"
revision="$3"
sparse_paths=("${@:4}")

if [[ ! "$name" =~ ^[A-Za-z0-9][A-Za-z0-9._-]*$ ]]; then
    printf 'invalid dataset name: %s\n' "$name" >&2
    exit 2
fi

if ! command -v git >/dev/null 2>&1; then
    printf 'git is required to fetch test data\n' >&2
    exit 1
fi

script_directory="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
repo_root="$(cd "$script_directory/.." && pwd)"
data_directory="${TEST_DATA_DIR:-$repo_root/tests/data}"
destination="$data_directory/$name"

mkdir -p "$data_directory"
if [[ -e "$destination" ]]; then
    printf 'destination already exists: %s\n' "$destination" >&2
    exit 1
fi

temporary_directory="$(mktemp -d "$data_directory/.${name}.XXXXXX")"
cleanup() {
    rm -rf "$temporary_directory"
}
trap cleanup EXIT

git -C "$temporary_directory" init --quiet
git -C "$temporary_directory" remote add origin "$repository_url"
if ((${#sparse_paths[@]} > 0)); then
    git -C "$temporary_directory" fetch --quiet --filter=blob:none --depth 1 origin "$revision"
    git -C "$temporary_directory" sparse-checkout init --cone
    git -C "$temporary_directory" sparse-checkout set -- "${sparse_paths[@]}"
else
    git -C "$temporary_directory" fetch --quiet --depth 1 origin "$revision"
fi
git -C "$temporary_directory" checkout --quiet --detach FETCH_HEAD
mv "$temporary_directory" "$destination"
trap - EXIT
