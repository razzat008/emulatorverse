# 04: Reviewed CPU-spec design

**What to build:** Framework maintainers have a human-approved design for describing the instruction set based on patterns observed in the completed reference CPU, without committing prematurely to a DSL before the implementation informs it.

**Blocked by:** 03: Complete documented reference CPU.

**Status:** resolved

- [x] The design identifies repeated addressing-mode, operation, flag, page-crossing, and bus-cycle behavior.
- [x] The design document defines the grammar, typed data model, variant overlays, and optional undocumented-opcode table.
- [x] Examples cover at least five instructions across read, write, and read-modify-write categories.
- [x] The design explains how generated code points back to its originating spec location.
- [x] The human owner reviews and approves the design before parser implementation begins.
