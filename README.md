<p align="center"><img src="./emulatorverse-logo.svg" alt="emulatorverse" width="640"></p>

**emulatorverse** is a Rust framework for building emulators of retro computers and consoles based on the 6502 family of processors. It generates a CPU core from a readable specification so you can focus on the hardware that makes each machine different.

**Current status:** The generated CPU core and a handwritten reference core are working. The [toy machine](machines/toy/) and [NES](machines/nes/) are placeholders. You can't run games yet.

## How it works

The [6502 specification](specs/6502.spec) describes instructions, addressing modes, and timing. For example:

```text
opcode 0xA9 = LDA immediate cycles 2;
```

This tells the CPU that opcode `0xA9` loads the next byte into the accumulator and takes two clock cycles.

During a Cargo build, the [spec parser](crates/spec/) and [code generator](crates/codegen/) turn those declarations into Rust for the [CPU core](crates/cpu6502/). The CPU reads and writes through a [bus](crates/core/), where each machine can decide which addresses map to RAM, ROM, or hardware devices.

The [differential tests](crates/cpu6502/tests/differential.rs) run instructions on both the generated CPU and the [handwritten reference CPU](crates/cpu6502-reference/). They compare CPU state and the sequence of bus reads and writes. That catches mistakes even when both CPUs end up with the same register values.

## Try it locally

With [Rust and Cargo](https://rustup.rs/) installed, run this from the repository root to generate the CPU core and test the workspace:

```sh
cargo test --workspace
```

The default tests need no external test data. For additional CPU conformance tests, see the [test data guide](tests/README.md).

## Further reading

- [Specification design](docs/spec-design.md) explains how the CPU description language works.
- [Reference core](docs/reference-core.md) covers the handwritten implementation.
- [Project plan](PLAN.md) outlines the path from CPU emulation to complete machines.
