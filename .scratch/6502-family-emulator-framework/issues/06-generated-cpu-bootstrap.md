# 06: Generated CPU bootstrap slice

**What to build:** A user building the generated CPU gets a locally generated implementation of the initial instruction slice, and maintainers can verify that it behaves like the reference CPU.

**Blocked by:** 05: Spec parser and variant model.

**Status:** resolved

- [x] Build-time code generation consumes checked-in specs without network access or an external runtime generator.
- [x] The generated slice includes representative read, write, read-modify-write, branch, stack, and indirect-jump behavior.
- [x] Generated functions include source-spec location comments and are readable and debuggable.
- [x] Differential tests compare reference and generated CPU state and ordered bus traces for deterministic and random instruction streams.
- [x] Representative generated output is snapshot-tested and rustfmt-clean.
