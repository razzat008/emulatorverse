# CPU specification format (0.1.0)

The [bundled source](../crates/spec/6502.spec) is the input to the 6502
build. The [parser](../crates/spec/src/lib.rs) embeds it as `SPEC_6502`.
The generator emits Rust dispatch methods and feature lookups at build
time. The format and parser model are internal to this release.

## A complete small specification

```text
mode immediate = immediate {
    read: standard;
    write: invalid;
    rmw: invalid;
}
op LDA : read {
    semantics: load_accumulator;
    flags: [N, Z];
}
opcode 0xA9 = LDA immediate cycles 2;
```

`parse(source_name, text)` returns a `CpuSpec` or a `SpecError` with a
source label, one-based line and column, and diagnostic. `parse_file(path)`
reads text from disk. `pretty_print` serializes the model; it does not
preserve comments or whitespace.

## Syntax

Whitespace separates tokens. `#` starts a comment through end of line.
Words begin with an ASCII letter, digit or underscore; subsequent characters
can also include `-`. Keywords and names are case-sensitive. A byte is
hexadecimal with a `0x` or `0X` prefix and must fit in eight bits. Cycle
counts are decimal integers from 1 through 255.

```text
spec       := (mode | op | opcode | table | overlay)*
mode       := "mode" name "=" address "{" fields "}"
fields     := "read" ":" profile ";" "write" ":" profile ";" "rmw" ":" profile ";"
op         := "op" name ":" category "{" "semantics" ":" name ";"
              "flags" ":" "[" [name ("," name)*] "]" ";" "}"
opcode     := "opcode" byte "=" operation_name mode_name "cycles" count ";"
table      := "table" "undocumented" "{" opcode* "}"
overlay    := "overlay" name "on" base "{" change* "}"
change     := ("add" | "replace") opcode | "remove" "opcode" byte ";"
            | "set-feature" name "=" value ";"
```

The grammar shows canonical field order. The parser collects fields by
name. Use `[]` for an operation with no changed flags.

## Address calculations and profiles

Plain address rules: `implied`, `accumulator`, `immediate`, `zero_page`,
`absolute`, `indexed_indirect`, `indirect_indexed`, `relative`, `pointer`,
and `indirect`. Indexed forms take `X` or `Y` in parentheses:
`zero_page_index(X)`, `absolute_index(Y)`, `zero_page_pointer_index(Y)`.
Use the combinations from the bundled spec for executable code. The
generator supports a subset of the parser's possible combinations.

Each addressing mode declares three cycle profiles. `invalid` forbids the
access. An opcode selects a profile through the operation's category:

| Category | Mode field | Built-in usable profiles |
| --- | --- | --- |
| `read` | `read` | `standard`, `page_cross_penalty` |
| `write` | `write` | `standard`, `page_cross_penalty`, `always_dummy` |
| `rmw` | `rmw` | `standard`, `read_modify_write`, `indexing_dummy_then_old_and_new_write`, `absolute_indexed_dummy_then_old_and_new_write` |
| `branch` | `read` | `branch` with `relative` addressing |
| `control` | `read` | `standard` |

Non-branch categories also accept named profiles, such as
`nmos_indirect_jmp_sequence` in the base spec. A new name alone cannot
implement a new bus sequence. The generator maps known `semantics` names
to CPU helpers. The `flags` list and `cycles` count describe the instruction;
actual cycles come from the CPU's bus accesses, including conditional reads.

## Optional opcodes and variants

An opcode outside a table belongs to the documented set. The
`undocumented` table is compiled separately. Enable it explicitly with
`GeneratedCpu::with_variant_and_undocumented(variant, true)`.

```text
overlay 2a03 on 6502 {
    set-feature decimal = false;
}
```

Overlays inherit feature values from their parent. The root profile is
`6502`. The current core uses `decimal`, `address_bits`, `irq_pin` and
`nmi_pin`; the 6510's `external_port` is implemented by the machine.
The parser validates `add`, `replace`, and `remove` against the inherited
opcode set. A byte can change only once per overlay. The current generator
emits variant **features** and shared opcode dispatch; per-variant opcode
edits are validated but do not alter execution.

## Checking a change

Run `cargo test -p emulatorverse-spec -p emulatorverse-codegen` to check
diagnostics, round trips and generated dispatch. Review any changes to
the [snapshot](../crates/codegen/tests/snapshots/bootstrap.rs), including
its source line comments. Run `cargo test --workspace` and the
[conformance suites](../tests/README.md) before releasing instruction changes.
