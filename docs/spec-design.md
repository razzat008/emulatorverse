# CPU specification design

**Status: Approved by the human owner on 2026-12-17.** The spec format remains
an internal, unstable maintainer tool in v1; this design defines enough
structure for the parser and generator phases without making spec authoring a
public API.

## Goals

- Describe the documented 6502 instruction set and supported variants.
- Keep addressing modes, operations, and opcode tables separate.
- Express bus-cycle categories and page-cross penalties once, not once per
  opcode.
- Generate readable Rust with comments pointing to the originating spec
  file and line.
- Keep the grammar declarative and bounded. It is not a general-purpose
  programming language.
- Support variant overlays and a separate opt-in undocumented-opcode table.
- Generate at build time from local checked-in specs, without network access.

## Patterns from the reference core

The reference implementation exposes several reusable concepts:

1. **Address formation and bus timing belong together.** Zero-page indexed
   modes wrap at eight bits and perform an indexing dummy read. Indirect
   zero-page pointers wrap from `$FF` to `$00`. Absolute indexed reads add a
   cycle only on page crossing; indexed stores and read-modify-write
   operations have their own fixed dummy-cycle profiles.
2. **Operation categories determine access behavior.** Read operations
   consume one value; stores write a register; read-modify-write operations
   read, write the old value, then write the new value. Branches and
   control-flow instructions have distinct bus sequences.
3. **Flags are shared semantic helpers.** Operations declare which flags
   they update; common N/Z, compare, carry, and overflow behavior should not
   be duplicated across opcodes.
4. **Some behaviors are chip-specific.** Decimal arithmetic, interrupt
   polling, indirect-JMP wrapping, and address-bus masks cannot be inferred
   from a generic addressing mode alone. They need named built-in semantics
   or variant features.
5. **Special instructions are few and explicit.** BRK, JSR, RTS, RTI, and
   indirect JMP use named control-flow semantics rather than arbitrary
   embedded code.

## Proposed spec structure

A spec has three declaration groups:

1. **Mode declarations** define address formation and cycle profiles.
2. **Operation declarations** name built-in CPU semantics, access category,
   and affected flags.
3. **Opcode declarations** bind an opcode byte to an operation and a mode,
   with a base cycle count for validation/documentation.

The proposed grammar uses a small fixed vocabulary:

```text
mode <name> = <address-rule> {
    read: <read-cycle-profile>;
    write: <write-cycle-profile>;
    rmw: <read-modify-write-cycle-profile>;
}

op <name> : <category> {
    semantics: <built-in-semantics>;
    flags: [<flag>, ...];
}

opcode <byte> = <operation> <mode> cycles <count>;
```

Address rules are selected from a typed set: implied, immediate, zero page,
zero-page indexed by X or Y, absolute, absolute indexed by X or Y,
indexed-indirect, indirect-indexed, and indirect. Cycle profiles are also
selected from a typed set: standard access, page-cross read penalty,
always-dummy indexed access, read-modify-write, branch, and named
control-flow sequences.

The grammar does not permit arbitrary arithmetic or statements. Address
rules and cycle profiles refer to fixed 6502 concepts implemented by the
spec/codegen crates. This keeps the format reviewable and prevents it from
growing into an embedded programming language.

## Example declarations

The following examples illustrate five different instruction categories.
The syntax is a proposal; exact punctuation and profile names remain subject
to review.

### Read: LDA absolute,X

```text
mode abs_x_read = absolute_index(X) {
    read: page_cross_penalty;
    write: invalid;
    rmw: invalid;
}

op LDA : read {
    semantics: load_accumulator;
    flags: [N, Z];
}

opcode 0xBD = LDA abs_x_read cycles 4;
```

The mode supplies the effective address and the page-cross bus cycle. The
operation loads A and updates N/Z.

### Write: STA indirect,Y

```text
mode indirect_y = zero_page_pointer_index(Y) {
    read: page_cross_penalty;
    write: always_dummy;
    rmw: invalid;
}

op STA : write {
    semantics: store_accumulator;
    flags: [];
}

opcode 0x91 = STA indirect_y cycles 6;
```

### Read-modify-write: INC zero-page,X

```text
mode zp_x = zero_page_index(X) {
    read: standard;
    write: standard;
    rmw: indexing_dummy_then_old_and_new_write;
}

op INC : rmw {
    semantics: increment;
    flags: [N, Z];
}

opcode 0xF6 = INC zp_x cycles 6;
```

### Branch: BNE relative

```text
op BNE : branch {
    semantics: branch_if_zero_clear;
    flags: [];
}

opcode 0xD0 = BNE relative cycles 2;
```

The branch profile contributes the taken and page-cross cycles; the opcode
cycle count is the not-taken baseline.

### Control flow: JMP indirect

```text
mode indirect = pointer {
    read: nmos_indirect_jmp_sequence;
    write: invalid;
    rmw: invalid;
}

op JMP_IND : control {
    semantics: jump_indirect_nmos;
    flags: [];
}

opcode 0x6C = JMP_IND indirect cycles 5;
```

The named NMOS semantic preserves the indirect-JMP page-wrap behavior. Other
variants may select a different built-in behavior through an overlay.

## Variant overlays and undocumented opcodes

An overlay is applied to a base opcode table and contains only explicit
changes. The proposed operations are `add`, `replace`, `remove`, and
`set-feature`; unspecified entries inherit from the base.

```text
overlay 2a03 on 6502 {
    set-feature decimal = false;
}

overlay 6507 on 6502 {
    set-feature address_bits = 13;
    set-feature irq_pin = false;
    set-feature nmi_pin = false;
}

overlay 6510 on 6502 {
    set-feature external_port = machine_owned;
}
```

The CPU overlay describes silicon-level CPU behavior. Machine-owned port
devices and peripherals stay in the machine/device layer. The 6510 port
integration point remains an API detail to validate when the device and
machine phases begin.

Undocumented opcodes live in a separate optional table:

```text
table undocumented {
    opcode 0xA7 = LAX zero_page cycles 3;
}
```

Selecting a CPU variant does not implicitly enable this table.

## Typed model and generation

The parser should produce a typed model containing:

- the base opcode table;
- mode declarations with address rules and access-specific cycle profiles;
- operation declarations with a built-in semantic identifier, category, and
  flag set;
- variant overlays and feature values;
- the optional undocumented-opcode table; and
- source spans for declarations and references.

Invalid combinations are rejected during parsing/model validation. Examples
include a write opcode using an immediate mode, an RMW operation using an
unsupported mode, duplicate opcode bytes in one table, or an overlay
replacing an opcode that does not exist.

Code generation consumes the typed model and emits ordinary Rust functions
and match arms. Generated code should call small, named CPU helpers rather
than interpret spec data at runtime. Every generated opcode implementation
gets a comment containing the spec file and source line. The build remains
offline and the output is rustfmt-clean.

Rare semantics should use named generator-supported helpers. If a genuinely
exceptional instruction cannot be expressed with those helpers, a small Rust
snippet may be considered later, but it is not part of the initial grammar.

## Parser and generator test expectations

- Parse the base spec and each overlay into the typed model.
- Reject malformed syntax and invalid cross-references with file, line, and
  column diagnostics.
- Pretty-print or round-trip representative specs.
- Snapshot representative generated Rust and verify source-location comments
  and rustfmt output.
- Use the reference CPU and per-cycle bus traces as the behavioral oracle for
  generated instruction slices.

## Review questions

Please review whether:

1. the fixed vocabulary of address rules, cycle profiles, and built-in
   semantics is expressive enough without becoming a general-purpose
   language;
2. the separation between mode timing, operation semantics, and opcode
   declarations is clear;
3. variants should be described primarily through feature values and table
   overlays, or need another explicit mechanism; and
4. named built-in helpers are the right initial answer for rare control-flow
   and interrupt behavior instead of embedded Rust snippets.
