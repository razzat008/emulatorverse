# emulatorverse-core

Implement `Bus` for a machine's memory map and `Clocked` for its device
timing. Pair the map with a `Processor` using `Machine::new`. `step` runs
one instruction or pending interrupt; `run_until` checks a stop condition
at instruction boundaries. The scheduler calls `tick` after every access,
including repeated reads while RDY is low.

The [machine tutorial](https://github.com/razzat008/emulatorverse/blob/master/docs/tutorial.md)
uses a 6502 and a memory-mapped counter. This crate has no dependencies.

License: MIT.
