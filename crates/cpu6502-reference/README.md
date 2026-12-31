# emulatorverse-cpu6502-reference

Handwritten NMOS 6502 interpreter used as a comparison for the generated
core. Create `Cpu6502::new()`, set `pc` to the program entry point and call
`step` with a mutable `emulatorverse_core::Bus`. Compare the resulting
registers, cycle count and recorded memory accesses with the generated CPU.

The `conformance` feature enables tests that need external data from the
[repository fixture guide](https://github.com/razzat008/emulatorverse/blob/master/tests/README.md).

License: MIT.
