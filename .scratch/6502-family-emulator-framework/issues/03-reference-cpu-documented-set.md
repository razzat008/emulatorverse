# 03: Complete documented reference CPU

**What to build:** A machine author can use the reference CPU for the documented 6502 instruction set, including accurate cycle-visible behavior, and maintainers can rely on it as the generated core's oracle.

**Blocked by:** 02: Reference CPU hard-case slice.

**Status:** resolved

- [x] The documented instruction set executes with correct addressing, flags, branches, stack behavior, interrupts, and bus activity.
- [x] Klaus Dormann functional and interrupt tests reach their expected success conditions.
- [x] Tom Harte SingleStepTests pass for documented opcodes, including per-cycle bus activity.
- [x] Non-obvious hardware quirks cite an authoritative source in comments.
- [x] Reference-core behavior is documented clearly enough to guide the later spec design.
