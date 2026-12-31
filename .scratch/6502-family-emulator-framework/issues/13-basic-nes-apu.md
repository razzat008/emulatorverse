# 13: Basic NES APU behavior

**What to build:** An NES machine produces basic APU behavior that can be exercised by software and verified with established APU tests.

**Blocked by:** 10: NES mapper-0 CPU execution.

**Status:** resolved

- [x] The APU advances through the machine scheduler and responds to required CPU-visible register interactions.
- [x] Basic audio output behavior is observable through the machine API or test harness.
- [x] Applicable Blargg APU test ROMs reach their expected outcomes.
- [x] Tests focus on externally observable APU behavior rather than internal implementation details.
