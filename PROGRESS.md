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
- Outstanding: the repository does not contain an NES-specific 2A03 SingleStepTests fixture, so that issue-08 acceptance criterion remains unverified.
