# 07: Complete generated documented CPU

**What to build:** A user can select the spec-driven generated CPU for the documented instruction set and receive the same externally observable behavior as the reference CPU.

**Blocked by:** 06: Generated CPU bootstrap slice.

**Status:** resolved

- [x] Code generation covers the complete documented instruction set and supported addressing modes.
- [x] The generated CPU passes the Klaus Dormann functional and interrupt tests.
- [x] The generated CPU passes the documented-opcode Tom Harte SingleStepTests, including bus traces.
- [x] Differential tests show matching state and bus activity against the reference core.
- [x] Generated Rust is rustfmt-clean and remains readable with spec-origin comments.
