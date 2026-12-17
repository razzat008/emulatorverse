#!/usr/bin/env bash
set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
temporary_directory="$(mktemp -d)"
trap 'rm -rf "$temporary_directory"' EXIT

source_repository="$temporary_directory/source"
destination_root="$temporary_directory/data"
mkdir -p "$source_repository/suite/v1" "$source_repository/unrelated"
git -C "$source_repository" init --quiet
git -C "$source_repository" config user.name "Emulatorverse Test"
git -C "$source_repository" config user.email "test@example.invalid"
printf 'fixture payload\n' > "$source_repository/suite/v1/payload.txt"
printf 'unselected data\n' > "$source_repository/unrelated/payload.txt"
git -C "$source_repository" add suite/v1/payload.txt unrelated/payload.txt
git -C "$source_repository" commit --quiet -m "fixture"
revision="$(git -C "$source_repository" rev-parse HEAD)"

TEST_DATA_DIR="$destination_root" \
    "$repo_root/scripts/fetch-test-data.sh" fixture "$source_repository" "$revision" suite/v1

actual_payload="$(cat "$destination_root/fixture/suite/v1/payload.txt")"
if [[ "$actual_payload" != "fixture payload" ]]; then
    printf 'unexpected fetched payload: %s\n' "$actual_payload" >&2
    exit 1
fi
if [[ -e "$destination_root/fixture/unrelated/payload.txt" ]]; then
    printf 'sparse fetch included an unrelated path\n' >&2
    exit 1
fi

if TEST_DATA_DIR="$destination_root" \
    "$repo_root/scripts/fetch-test-data.sh" fixture "$source_repository" "$revision" suite/v1 \
    2>"$temporary_directory/duplicate-error"; then
    printf 'fetch should fail when the destination already exists\n' >&2
    exit 1
fi

if ! grep -q 'destination already exists' "$temporary_directory/duplicate-error"; then
    printf 'duplicate fetch failed for an unexpected reason\n' >&2
    cat "$temporary_directory/duplicate-error" >&2
    exit 1
fi
