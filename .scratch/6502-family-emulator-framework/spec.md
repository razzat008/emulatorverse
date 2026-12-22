Labels: ready-for-agent

## Problem Statement

Rust developers who want to build an emulator for a 6502-based console or
computer must currently implement the CPU and much of the cycle-sensitive
plumbing themselves. This makes it difficult to build accurate machines,
reuse CPU/device code across projects, and verify behavior against established
test suites.

## Solution

Build a Rust framework for the documented 6502 family. It provides a readable
reference CPU, an internal declarative CPU specification and offline
build-time code generator, reusable bus/device abstractions, and a public
machine API. The first real machine is an NES, built from the public API and
validated against established CPU and machine test ROMs/logs.

Users select supported CPU variants rather than authoring specs in v1. The
reference core remains public as a clarity-first alternative; the generated
core is the spec-driven implementation.

## User Stories

1. As a Rust emulator developer, I want a reusable 6502-family CPU framework,
   so that I can build a retro machine without implementing the CPU from
   scratch.
2. As a machine author, I want to select a supported CPU variant, so that the
   core models the target machine's CPU behavior.
3. As a library integrator, I want a stable public API for CPU and machine
   components, so that I can compose them with my own machine implementation.
4. As a learner, I want a readable reference CPU implementation, so that I can
   understand instruction execution and debug behavior.
5. As a framework maintainer, I want generated code to remain readable and
   traceable to its spec source, so that generated behavior can be reviewed and
   debugged.
6. As a machine author, I want every CPU memory access, including dummy
   accesses, to pass through the bus, so that devices can advance once per CPU
   cycle.
7. As a machine author, I want interrupt lines exposed through the bus, so
   that the CPU can respond to NMI and IRQ at the correct time.
8. As a machine author, I want a way to represent RDY/DMA stalls, so that
   devices can halt CPU progress when the hardware requires it.
9. As an emulator developer, I want the reference CPU to cover the documented
   instruction set, so that it can serve as a trustworthy implementation and
   comparison oracle.
10. As an emulator developer, I want the 6502 core to reproduce addressing,
    page-crossing, stack, branch, interrupt, and read-modify-write bus
    behavior, so that cycle-sensitive software behaves correctly.
11. As a 6502 machine author, I want the base 6502 variant to support decimal
    mode, so that machines using NMOS 6502 behavior can be represented.
12. As an NES developer, I want the 2A03 variant to disable decimal arithmetic,
    so that CPU behavior matches the NES processor.
13. As an Atari 2600 developer, I want the 6507 variant to model its 13-bit
    address bus and absent IRQ/NMI pins, so that address and interrupt
    behavior match the target CPU.
14. As a Commodore 64 developer, I want the 6510 variant and its integrated
    I/O behavior represented at the CPU/machine boundary, so that the C64 can
    be composed without hiding machine-specific devices in unrelated code.
15. As an emulator developer, I want undocumented opcodes kept in an optional
    table, so that software requiring them can opt in without conflating them
    with the documented instruction set.
16. As a framework maintainer, I want the CPU DSL to describe addressing
    modes, operations, opcode tables, and variant overlays separately, so that
    repeated instruction behavior is expressed consistently.
17. As a framework maintainer, I want page-crossing penalties and access
    categories represented by addressing modes and operation categories, so
    that cycle behavior is not duplicated across opcode definitions.
18. As a framework maintainer, I want spec parse errors to identify file,
    line, and column, so that invalid specifications can be fixed efficiently.
19. As a user of the CPU crates, I want code generation to run locally at
    build time from checked-in specs without network access, so that builds are
    reproducible and do not depend on an external generator service.
20. As a user of the published framework, I want the CPU spec format to remain
    an internal, unstable tool in v1, so that I can use supported variants
    without depending on DSL compatibility.
21. As a future custom-chip author, I want the spec and codegen components
    separated from the public CPU API, so that public spec authoring can be
    added later without redesigning the framework.
22. As a machine author, I want reusable RAM, ROM, and address-decoding
    building blocks, so that common device behavior does not need to be
    rewritten for every machine.
23. As a machine author, I want a scheduler and machine abstraction, so that
    the CPU and devices can advance together through the public API.
24. As a framework user, I want a small toy machine that runs a ROM and
    produces terminal text output, so that I can learn and validate the
    framework without implementing a full console.
25. As an NES developer, I want iNES cartridge loading and mapper 0 support,
    so that the framework can run basic NES software.
26. As an NES developer, I want common mapper support to be extensible, so
    that more cartridge configurations can be represented without changing
    the CPU core.
27. As an NES developer, I want scanline-accurate PPU behavior, basic APU,
    controller input, and OAM DMA integration, so that a simple mapper-0 game
    can boot and be played.
28. As an emulator user, I want a minimal display frontend example, so that I
    can see machine output without requiring the framework to include a full
    GUI.
29. As a contributor, I want test-data downloads handled by scripts rather
    than unlicensed vendored ROMs, so that validation is repeatable without
    making test-data licensing ambiguous.
30. As a framework maintainer, I want a second machine built using only the
    public API, so that API friction is discovered before the API is treated
    as complete.
31. As a framework user, I want a tutorial, API documentation, examples, and
    benchmark information, so that I can evaluate and adopt the framework.
32. As a Rust user, I want the framework released as documented crates with a
    published spec-format reference when appropriate, so that I can integrate
    and maintain it using standard Rust tooling.

## Implementation Decisions

- Keep the project scoped to the 6502 family for v1; non-6502 CPUs are not
  included.
- Implement a plain-Rust reference CPU first. Keep it intact and public as a
  readability-first alternative and as the oracle for differential testing.
- Generate the spec-driven CPU core at build time from local, checked-in
  specifications. Do not require network access or a runtime interpreter.
- Keep the CPU spec format, parser, and code generator separate from the
  public CPU API. The format is internal and unstable in v1; users select
  built-in variants.
- Keep addressing modes, operations, and opcode tables distinct in the
  internal spec. Support variant overlays and a separate optional
  undocumented-opcode table.
- Preserve one bus access per CPU cycle. All reads/writes, including dummy
  accesses, go through the bus. The exact interrupt-poll timing, RDY stall
  semantics, and open-bus representation must be resolved during reference
  core design before the bus contract is frozen.
- Assign CPU-silicon differences to the CPU variant and peripherals/external
  machine integration to the machine/device layer. The exact 6510 port
  boundary remains to be refined during API design.
- Use a machine/device abstraction with a scheduler and reusable RAM, ROM,
  and address decoding.
- Build a toy machine as an early public-API example, followed by the NES as
  the first real machine and v1's required real-machine target.
- Support NES cartridge loading, mapper 0 first, then selected common
  mappers; add PPU, APU, controller, and DMA behavior incrementally.
- Do not promise cycle-exact video/audio for every machine. Machine
  implementations own the level of device fidelity required by their target.
- Keep GUI functionality out of the framework; provide only a minimal
  frontend example for displaying output.
- Keep phase gates: do not begin a later phase until the prior phase's
  completion criteria are met, and do not mark criteria complete without
  running the specified tests.
- Record changes to the bus contract, spec grammar, or workspace boundaries
  in architecture decisions, including rationale and alternatives.
- Require source citations in comments for non-obvious hardware quirks.

## Testing Decisions

- The primary integration seam is the **public machine API**. Tests should
  assemble and run a machine through the same API available to users, then
  verify externally observable results such as CPU state, memory/device
  effects, output, and reference logs.
- A good test asserts externally observable behavior rather than private
  implementation structure. Prefer established conformance suites and
  machine-visible results; retain focused low-level tests where they are
  necessary to localize cycle and parser failures.
- Run Klaus Dormann functional and interrupt tests against the reference and
  generated CPU implementations.
- Run Tom Harte SingleStepTests for documented opcodes, including register,
  memory, and per-cycle bus activity.
- Run random instruction-stream differential tests comparing reference and
  generated CPU state and bus traces.
- Test the parser with valid base/overlay specs, round-trip or pretty-print
  behavior, and invalid inputs that verify file/line/column diagnostics.
- Snapshot representative generated Rust and verify generated output is
  rustfmt-clean.
- Validate variant behavior with the NES 2A03 SingleStepTests, targeted 6507
  address-wrapping tests, and targeted 6510 port tests.
- Validate the toy machine by running a ROM through its public API and
  checking terminal text output.
- Validate the NES with `nestest.nes` reference-log comparison, followed by
  applicable Blargg CPU/PPU/APU ROMs and a playable mapper-0 game.
- Test the second machine through the same public API and document friction
  in the API review.
- The repository currently has no established test implementations to reuse;
  the prior art for this spec is the test strategy and acceptance criteria
  recorded in the project plan.

## Out of Scope

- Z80, SM83, 68000, and other non-6502 CPU families before v1 ships.
- Runtime interpretation of CPU specs.
- Public or stable user-authored CPU specs in v1.
- Cycle-exact video/audio fidelity for every possible machine.
- A built-in GUI frontend.
- Mixing undocumented opcodes into the documented base opcode table.
- Vendoring test ROMs when licensing is unclear.
- Broad support for every NES mapper before the mapper-0 path and initial
  machine acceptance criteria are met.

## Further Notes

- The project phases and their explicit completion criteria remain the
  execution roadmap; this spec does not mark any phase complete.
- The v1 audience prioritizes library integrators, with learners as a
  secondary audience.
- The v1 machine promise is an NES built with the public framework API. The
  toy machine is an earlier example and integration check.
- The public generated CPU and public reference CPU should have clearly
  documented roles: spec-driven implementation versus readable baseline.
- The project name and license remain release-polish decisions; the planned
  crates.io/GitHub name check occurs before Phase 9.
