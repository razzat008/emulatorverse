# emulatorverse-cpu6502

A build-time generated interpreter for MOS 6502, 6507, 6510 and Ricoh 2A03
processors. Each CPU read and write is observable through `emulatorverse_core::Bus`.
Undocumented instructions are opt-in. The machine supplies chip-specific I/O.

```rust
use emulatorverse_core::Bus;
use emulatorverse_cpu6502::GeneratedCpu;
struct Program;
impl Bus for Program {
    fn read(&mut self, address: u16) -> u8 { [0xa9, 42][address as usize] }
    fn write(&mut self, _: u16, _: u8) { unreachable!() }
}
let mut cpu = GeneratedCpu::new();
let step = cpu.step(&mut Program).unwrap();
assert_eq!((cpu.a, cpu.pc, step.cycles), (42, 2, 2));
```

For a complete machine, see the [tutorial](https://github.com/razzat008/emulatorverse/blob/master/docs/tutorial.md).
The `conformance` feature is for repository tests with external fixtures only.

License: MIT.
