#!/usr/bin/env bash
set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
test_data="$repo_root/tests/data/klaus-functional"
source_file="$test_data/6502_interrupt_test.a65"
assembler_archive="$test_data/as65_142.zip"

if [[ ! -f "$source_file" || ! -f "$assembler_archive" ]]; then
    printf 'fetch the pinned Klaus test repository before preparing its interrupt test\n' >&2
    exit 1
fi

temporary_directory="$(mktemp -d /tmp/opencode/klaus-as65.XXXXXX)"
trap 'rm -rf "$temporary_directory"' EXIT

python3 - "$assembler_archive" "$temporary_directory/as65" <<'PY'
import sys
import zipfile

with zipfile.ZipFile(sys.argv[1]) as archive:
    with archive.open("as65") as source, open(sys.argv[2], "wb") as destination:
        destination.write(source.read())
PY

chmod +x "$temporary_directory/as65"
cp "$source_file" "$temporary_directory/6502_interrupt_test.a65"
if ! (
    cd "$temporary_directory"
    ./as65 -l -m -s2 -w -h0 6502_interrupt_test.a65 >assembler.log 2>&1
); then
    cat "$temporary_directory/assembler.log" >&2
    exit 1
fi

cp "$temporary_directory/6502_interrupt_test.hex" "$test_data/6502_interrupt_test.hex"
