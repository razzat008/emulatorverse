# 14: Common mappers and playable NES acceptance

**What to build:** An NES user can run a recognizable mapper-0 game with working display, audio, and controller input, while the machine supports the initially selected common cartridge mappers.

**Blocked by:** 11: NES PPU rendering and display example; 12: NES controller input and OAM DMA; 13: Basic NES APU behavior.

**Status:** ready-for-agent

- [ ] A small set of common mappers beyond mapper 0 is supported and covered by targeted tests.
- [ ] A mapper-0 game boots and is playable through the public machine API and minimal frontend.
- [ ] Applicable CPU, PPU, and APU test ROMs pass.
- [ ] Test data remains downloaded by script and is not vendored where licensing is unclear.
