# 11: NES PPU rendering and display example

**What to build:** An emulator user can run an NES machine and see visible output from a mapper-0 program using scanline-accurate PPU behavior and the minimal display example.

**Blocked by:** 10: NES mapper-0 CPU execution.

**Status:** resolved

- [x] PPU behavior advances with the machine scheduler at scanline accuracy.
- [x] PPU memory/register interactions required for mapper-0 rendering work through the machine bus.
- [x] A mapper-0 test program produces the expected visible output.
- [x] The minimal frontend example displays machine output without becoming a framework GUI dependency.
- [x] Tests verify externally observable frame or rendering results.
