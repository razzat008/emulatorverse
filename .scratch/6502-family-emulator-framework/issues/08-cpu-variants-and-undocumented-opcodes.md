# 08: CPU variants and optional undocumented opcodes

**What to build:** A machine author can select the supported 6502-family CPU variants and opt into undocumented opcodes without conflating them with the documented base instruction table.

**Blocked by:** 07: Complete generated documented CPU.

**Status:** ready-for-agent

- [ ] The 6502 supports decimal mode; the 2A03 disables it.
- [ ] The 6507 models a 13-bit address bus and the absence of IRQ/NMI pins.
- [ ] The 6510's CPU-specific behavior is represented at the CPU/machine boundary, with external machine integration kept in the machine/device layer.
- [ ] Variant differences are expressed through spec overlays rather than ad hoc generator edits where possible.
- [ ] Undocumented opcodes are available only through the separate opt-in table.
- [ ] The 2A03 NES SingleStepTests and targeted 6507 wrapping and 6510 port tests pass.
