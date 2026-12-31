# Progress

## Issue 08: CPU variants and optional undocumented opcodes

- Existing implementation supports the MOS 6502, Ricoh 2A03, MOS 6507, and MOS 6510 variant features through spec overlays.
- Undocumented opcodes remain in a separate table and require runtime opt-in.
- Added and strengthened a regression test confirming that a 6507 ignores IRQ pin events; it executes two NOPs while IRQ remains asserted and does not jump to the IRQ vector.
- Existing tests cover 6502/2A03 decimal behavior, 6507 address wrapping and NMI behavior, undocumented-opcode opt-in, and the 6510 machine-bus port.
- Commits:
  - `9427c85` test 6507 ignores IRQ pin events
  - `2581795` strengthen 6507 IRQ regression assertion
- Validation:
  - `cargo test --workspace --all-features` passed before the final test-only assertion strengthening.
  - `cargo test -p emulatorverse-cpu6502 --test variants mos_6507_does_not_accept_irq_pin_events` passed after the final change.
- The generated 6502 and Ricoh 2A03 both passed the documented-opcode SingleStepTests using the pinned `6502/v1` and `nes6502/v1` fixtures. See [test data](tests/README.md) for setup.

## Issue 09: Devices and toy machine

- `Machine` schedules one device tick per CPU bus access. `Ram`, `Rom`, and `AddressRange` provide reusable memory mapping and mirroring.
- `cargo run -q -p emulatorverse-machine-toy` boots the demo ROM and prints `Hello, Emulatorverse!`.
- Four integration tests cover stdout, loading external ROMs, reset vectors, invalid image size, cycle timing, RAM mirrors, ROM protection, and halting.
- See the [toy machine guide](machines/toy/README.md) for the memory map and image format.

## Issues 10–14: NES

- Implemented NTSC iNES mappers 0, 2, and 3, the 2A03 bus, scanline video, controller ports, OAM DMA, and basic audio.
- Matched 8,991 `nestest` states and passed 16 instruction, 10 vblank/NMI, and 8 APU ROMs. [Test setup](tests/README.md).
- The [NES guide](machines/nes/README.md) covers the SDL2 player, the original mapper-0 game *Meteor Scoop*, the headless API, and hardware limitations.

## Issue 15: Second machine and public API review

- The [Atari 2600 example](machines/atari2600/README.md) runs the original *Launch Beacon* cartridge. Tests check its rocket image, trigger input, 19,912-cycle frames, WSYNC stalls, RIOT behavior, and missing-sync timeout.
- The [API review](docs/api-review.md) records three implemented changes: variant-aware reset vectors, ignored address lines, and bounded execution to a device condition.
- All 75 tests passed with `cargo test --workspace --all-features --release -- --include-ignored`, including the unchanged CPU and NES conformance checks.

## Issue 16: Documentation and release readiness

- Added the [machine tutorial](docs/tutorial.md), [format reference](docs/spec-format.md), two executable examples, crate READMEs and public API docs. Strict rustdoc passed across the workspace.
- Recorded [CPU benchmarks](docs/benchmarks.md), checked GitHub and crates.io names, and selected MIT for the project's original work.
- Packaged six libraries and verified their archives and Cargo publication dry run. The [release checklist](docs/release.md) covers versions, dependency order, and the publication boundary. No packages were uploaded.
- The full release suite passed 79 tests, including four documentation examples. Formatting and all-target, all-feature Clippy checks passed.
