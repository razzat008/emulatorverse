# 02: Reference CPU hard-case slice

**What to build:** An emulator developer can run a plain-Rust 6502 reference CPU through a bus, execute the initial hard-case instruction set, and observe every CPU memory access as a cycle.

**Blocked by:** 01: Workspace and validation foundation.

**Status:** resolved

- [x] The CPU exposes registers, flags, and a single-step execution entry point.
- [x] The slice covers LDA addressing modes, STA, ADC, INC read-modify-write, JSR/RTS, BNE including page crossing, PHA/PLA, indirect JMP page-wrap behavior, and BRK.
- [x] Reads and writes, including dummy cycles, pass through the bus.
- [x] Focused tests assert externally visible CPU state and ordered per-cycle bus activity for the covered instructions.
- [x] Interrupt polling, RDY stalls, and open-bus representation are resolved and recorded before the bus contract is treated as stable.
