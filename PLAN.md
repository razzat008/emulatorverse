# PLAN.md: 6502-Family Emulator Framework

> Project name: `emulatorverse` (check availability on crates.io and GitHub before Phase 9)

## 1. Goal

A Rust framework for building emulators of old 6502-based machines.

- **Input:** a declarative CPU spec (a small DSL) describing instructions, addressing modes and chip variants.
- **Output:** readable, generated Rust CPU core, produced via `build.rs` (same workflow as LALRPOP).
- **Plus:** a device/bus framework so users can assemble a whole machine (RAM, mappers, video, audio) around the generated CPU.

Target audience: developers who want to emulate a retro console or computer without writing the CPU from scratch.

### Non-goals (for now)

- Z80, SM83 (Game Boy), 68000 or any non-6502 family. Revisit after v1.
- Cycle-exact video/audio for every machine. The framework provides the hooks; machines implement the chips.
- A GUI frontend. Use a minimal `minifb`/`pixels`/SDL example only to display output.
- Runtime interpretation of the spec. We generate code.

## 2. Guiding principles

1. **Reference core first, generator second.** Never design the spec format on paper alone. Write the Rust we want directly (the reference core), then make the generator reproduce it.
2. **Generated code must be readable.** It should be formatted, commented with the originating spec line, and debuggable.
3. **One bus call = one CPU cycle.** Every `read`/`write`, including dummy cycles, goes through the bus so the machine can tick other devices.
4. **Tests decide correctness.** No instruction is "done" until it passes the cycle-accurate test suites.
5. **Small, verifiable steps.** Each phase has an explicit done-criterion.

## 3. Variants to support

| Chip | Used in | Difference from base NMOS 6502 |
|------|---------|--------------------------------|
| 6502 | Apple II, many others | Base (with decimal mode) |
| 2A03 | NES | Decimal mode disabled, built-in APU/DMA |
| 6507 | Atari 2600 | 13-bit address bus, no IRQ/NMI pins |
| 6510 | Commodore 64 | On-chip I/O port at `$00/$01` |

Illegal/undocumented opcodes are a **separate, opt-in table** (needed for NES and C64 software). Do not mix them into the base table.

## 4. Architecture

### 4.1 Workspace layout

```
/
├── PLAN.md
├── Cargo.toml                 # workspace
├── crates/
│   ├── core/                  # Bus trait, Device trait, scheduler, shared types
│   ├── spec/                  # spec DSL parser + data model (LALRPOP or hand-rolled)
│   ├── codegen/               # spec -> Rust source
│   ├── cpu6502-reference/     # Phase 1 reference core: plain Rust, no codegen (oracle for differential testing)
│   ├── cpu6502/               # generated core, uses build.rs
│   └── devices/               # reusable chips: RAM, ROM, mapper helpers, timers
├── specs/
│   ├── 6502.base.spec
│   ├── 2a03.spec              # overrides
│   ├── 6507.spec
│   └── 6510.spec
├── machines/
│   ├── toy/                   # made-up machine: RAM + text output port
│   ├── nes/
│   └── (second machine, chosen in Phase 6)
├── tests/
│   ├── data/                  # downloaded test suites (gitignored or submoduled)
│   └── harness/
└── docs/
```

### 4.2 Bus interface (draft)

```rust
pub trait Bus {
    /// One call = one CPU cycle. Machine advances other devices here.
    fn read(&mut self, addr: u16) -> u8;
    fn write(&mut self, addr: u16, val: u8);

    /// Interrupt lines, polled by the CPU at the correct cycle.
    fn nmi_pending(&mut self) -> bool { false }
    fn irq_asserted(&self) -> bool { false }

    /// DMA/RDY stall support (e.g. NES OAM DMA, C64 bad lines).
    fn rdy(&self) -> bool { true }
}
```

Open design points (resolve in Phase 1): interrupt polling timing (the "penultimate cycle" quirk), DMA stalls halting only on read cycles, and how `Bus` exposes open-bus behaviour.

### 4.3 Spec format (direction, not final)

Separate **addressing modes**, **operations** and **opcode table**:

```
mode zp_x {
    let base = fetch8();
    dummy_read(base);
    addr = (base + X) & 0xFF;
}

op ADC (read) {
    let m = value;
    // decimal handling gated by variant feature `decimal`
    ...
    flags { N, V, Z, C }
}

opcode 0x75 = ADC zp_x cycles 4;
```

Requirements the format must satisfy:

- Read / write / read-modify-write categories with correct dummy cycles.
- Page-crossing penalties expressed once per mode.
- Variant files that override, remove or add entries (`2a03` removes decimal; `6507` narrows the address mask).
- Illegal opcodes as an optional table.
- Each generated function carries a comment pointing to the spec file and line.

**Do not freeze this format until Phase 2 is complete.**

## 5. Phases

Each phase ends with a commit tagged `phase-N` and a short note in `docs/progress.md`.

### Phase 0: Scaffolding

- Create the workspace, CI (fmt, clippy, test), and `docs/progress.md`.
- Add a script to fetch test data into `tests/data/`.
- **Done when:** `cargo test` runs (even with zero tests) and CI is green.

### Phase 1: Reference 6502 core (written directly in Rust)

- Implement `Bus` and a `Cpu6502` struct (registers, flags, `step()`).
- Start with ~12 instructions covering the hard cases: `LDA` (several modes), `STA`, `ADC`, `INC` (RMW), `JSR`/`RTS`, `BNE` (branch + page cross), `PHA`/`PLA`, `JMP (ind)` (with its page-wrap bug), `BRK`.
- Then complete the documented instruction set.
- **Done when:**
  - Klaus Dormann's functional test reaches its success trap.
  - Tom Harte's SingleStepTests pass for the documented opcodes, including per-cycle bus activity.

### Phase 2: Find the patterns

- Review Phase 1 code and list what repeats (modes × operations, flag helpers, page-cross logic).
- Write `docs/spec-design.md`: the DSL grammar, the data model, and examples for 5 instructions of different categories.
- **Done when:** the design doc is reviewed and I (the human) approve it.

### Phase 3: Spec parser and data model

- Implement `crates/spec`: parse `.spec` files into a typed model, with good error messages (file, line, column).
- Support variant overlays.
- **Done when:** the base spec parses and a round-trip/pretty-print test passes. Invalid specs produce clear errors, covered by tests.

### Phase 4: Code generator

- `crates/codegen` emits Rust from the model; `crates/cpu6502/build.rs` invokes it.
- Generate a small subset first (the Phase 1 slice), diff against the reference core, then expand.
- Add differential testing: random instruction streams run on both cores must produce identical bus traces.
- **Done when:** the generated core passes the same Klaus Dormann and SingleStepTests suites as the reference core, and the generated code is `rustfmt`-clean.

### Phase 5: Variants

- Add `2a03`, `6507` and `6510` as spec overlays only (no Rust edits to the generator beyond what's genuinely needed).
- Add the optional illegal-opcode table.
- **Done when:** the variant-specific tests pass (SingleStepTests `nes6502` set for 2A03; targeted tests for 6507 address wrapping and 6510 port).

### Phase 6: Devices and the toy machine

- Build `crates/devices` (RAM, ROM, address-decoding helper) and a `Machine` abstraction with a scheduler.
- `machines/toy`: RAM, ROM, a text output port, runs a small assembled program.
- **Done when:** the toy machine runs from a ROM image and prints to the terminal, using only the public API.

### Phase 7: First real machine (NES)

- Cartridge loading (iNES), mapper 0, then a few common mappers.
- PPU (start with scanline-accurate), basic APU, controller input, OAM DMA via `rdy`.
- Window output via a minimal frontend example.
- **Done when:** `nestest.nes` matches the reference log, and a simple mapper-0 game boots and is playable.

### Phase 8: Second machine and API review

- Choose a second machine (candidates: Atari 2600 for timing stress, C64 or Apple II for different hardware).
- Build it using only the public API and record every point of friction.
- **Done when:** the second machine runs something recognisable and `docs/api-review.md` lists the changes needed, which are then made.

### Phase 9: Polish and release

- Documentation, a tutorial ("add a new machine in an afternoon"), `cargo doc`, examples, benchmark numbers.
- Publish crates and a spec-format reference.

## 6. Testing strategy

| Suite | Purpose | Phase |
|-------|---------|-------|
| Klaus Dormann functional/interrupt tests | Documented instruction correctness | 1, 4 |
| Tom Harte SingleStepTests (6502 / nes6502) | Registers, memory and per-cycle bus activity | 1, 4, 5 |
| Differential tests (reference vs generated) | Catch generator regressions | 4 |
| `nestest` with log comparison | NES CPU incl. illegal opcodes | 7 |
| Blargg CPU/PPU/APU test ROMs | NES hardware behaviour | 7 |
| Spec parser unit tests + snapshot tests of generated code | Generator stability | 3, 4 |

Test data is downloaded by script, never vendored into the repo if licensing is unclear.

## 7. Working agreement for AI agents

Read this before every session.

1. **Work on one phase at a time.** Do not start a phase until the previous one's done-criterion is met.
2. **Never mark something done without running the tests.** Paste the command and the result summary in `docs/progress.md`.
3. **Do not weaken or skip a test to make it pass.** If a test looks wrong, stop and ask.
4. **Do not change the Bus trait, the spec grammar or the workspace layout without a note in `docs/decisions.md`** (what, why, alternatives considered).
5. **Prefer simple, readable Rust.** No clever macros in the CPU core; generated code must be easy to step through.
6. **Don't invent hardware behaviour.** Cite a source (datasheet, nesdev wiki, visual6502, test ROM) in a comment for any non-obvious quirk.
7. **Small commits** with descriptive messages, one concern each.
8. **When unsure, ask** instead of guessing. List the open question and the options in `docs/decisions.md`.
9. **Keep the reference core intact** after Phase 4. It's the oracle for differential testing.
10. Run `cargo fmt`, `cargo clippy -- -D warnings`, and `cargo test` before declaring any task complete.

## 8. Risks and open questions

- **Interrupt timing:** the 6502 polls interrupts on a specific cycle; getting this wrong breaks demanding games. Decide the representation in Phase 1.
- **Spec expressiveness:** if the DSL grows into a full programming language, stop and reconsider (e.g. allow Rust snippets for rare instructions).
- **Illegal opcodes:** some are unstable and machine-dependent; decide which to include and how to flag them.
- **Performance:** per-cycle bus calls cost something; benchmark in Phase 4 before optimising.
- **Scope creep:** a "universal" emulator is unbounded. This plan stays at the 6502 family until v1 ships.
- **Naming and licence:** pick a project name and licence (MIT/Apache-2.0 is typical for Rust crates) before Phase 9.

## 9. Reference material

- Klaus Dormann's 6502 functional tests (GitHub)
- SingleStepTests / ProcessorTests by Tom Harte (GitHub)
- nesdev wiki (NES hardware, `nestest`, Blargg's test ROMs)
- visual6502.org (transistor-level behaviour)
- LALRPOP book (build.rs integration pattern)
- Ghidra SLEIGH and the Sail language (prior art for ISA description languages)
