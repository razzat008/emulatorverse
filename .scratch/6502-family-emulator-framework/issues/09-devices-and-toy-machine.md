# 09: Device framework and toy machine

**What to build:** A framework user can compose the public CPU with reusable memory and address-decoding devices, run a small machine through its scheduler, and see text output from a ROM.

**Blocked by:** 08: CPU variants and optional undocumented opcodes.

**Status:** resolved

- [x] Reusable RAM, ROM, and address-decoding behavior is available through the public API.
- [x] A machine abstraction and scheduler advance CPU and devices together.
- [x] The toy machine is assembled using only public framework APIs.
- [x] Running a ROM image produces the expected terminal text output.
- [x] Integration tests verify observable machine output and device effects.
