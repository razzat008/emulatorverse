# 12: NES controller input and OAM DMA

**What to build:** An NES program can read controller input and transfer sprite data through OAM DMA while the CPU stalls according to the machine's bus timing.

**Blocked by:** 10: NES mapper-0 CPU execution.

**Status:** ready-for-agent

- [ ] Controller input is exposed through the NES machine and read with the expected serial behavior.
- [ ] OAM DMA transfers the expected data to PPU-visible sprite memory.
- [ ] DMA stalls CPU progress according to the resolved RDY/bus contract.
- [ ] Tests assert externally visible input and transfer results, including relevant cycle behavior.
