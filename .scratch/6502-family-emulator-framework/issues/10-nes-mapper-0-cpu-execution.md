# 10: NES mapper-0 CPU execution

**What to build:** An NES developer can load an iNES mapper-0 cartridge into a machine assembled through the public API and verify CPU execution against the established NES reference log.

**Blocked by:** 09: Device framework and toy machine.

**Status:** resolved

- [x] The NES machine loads and validates iNES cartridges.
- [x] Mapper 0 maps cartridge data into the NES machine correctly.
- [x] The NES machine connects the 2A03 CPU to the required memory and device behavior.
- [x] `nestest.nes` produces a matching reference log.
- [x] The machine can execute a test program far enough to expose CPU and memory-mapping results through the public machine API.
