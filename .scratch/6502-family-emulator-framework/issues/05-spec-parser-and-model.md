# 05: Spec parser and variant model

**What to build:** A framework maintainer can parse the base CPU spec and variant overlays into a typed model, receive actionable diagnostics for invalid specs, and inspect a stable pretty-printed representation.

**Blocked by:** 04: Reviewed CPU-spec design.

**Status:** resolved

- [x] The parser implements the human-approved spec design for instructions, addressing modes, opcode tables, and variant overlays.
- [x] Parse errors identify the source file, line, and column.
- [x] The base spec parses into the typed model.
- [x] Pretty-printing or round-trip behavior is covered by tests.
- [x] Invalid syntax and invalid model combinations have clear tested diagnostics.
- [x] Spec authoring remains an internal, unstable maintainer workflow in v1.
