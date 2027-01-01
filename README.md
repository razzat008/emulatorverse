<p align="center"><img src="./emulatorverse-logo.svg" alt="emulatorverse" width="640"></p>



https://github.com/user-attachments/assets/e5e6d5fe-1a5a-4690-b5f4-322c302585cb



**emulatorverse** is a Rust framework for building emulators of retro computers and consoles based on the 6502 family of processors. It generates a CPU core from a readable specification so you can focus on the hardware that makes each machine different.

**Current status:** The [toy machine](machines/toy/) boots a 6502 ROM and prints to the terminal. The [NES emulator](machines/nes/) runs NTSC iNES cartridges with mappers 0, 2, and 3. It includes an original game, *Meteor Scoop*.

The [Atari 2600 example](machines/atari2600/) uses a 6507 to draw a rocket one scanline at a time. The [API review](docs/api-review.md) explains how the three machines share CPU startup, address decoding, and scheduling.

## How it works

The [6502 specification](crates/spec/6502.spec) describes instructions, addressing modes, and timing. For example:

```text
opcode 0xA9 = LDA immediate cycles 2;
```

This tells the CPU that opcode `0xA9` loads the next byte into the accumulator and takes two clock cycles.

During a Cargo build, the [spec parser](crates/spec/) and [code generator](crates/codegen/) turn those declarations into Rust for the [CPU core](crates/cpu6502/). The CPU reads and writes through a [bus](crates/core/), where each machine can decide which addresses map to RAM, ROM, or hardware devices.

The [differential tests](crates/cpu6502/tests/differential.rs) run instructions on both the generated CPU and the [handwritten reference CPU](crates/cpu6502-reference/). They compare CPU state and the sequence of bus reads and writes. That catches mistakes even when both CPUs end up with the same register values.

## Try it locally

With [Rust and Cargo](https://rustup.rs/) installed, boot the bundled demo from the repository root:

```sh
cargo run -q -p emulatorverse-machine-toy
```

The ROM prints `Hello, Emulatorverse!` and halts. To run your own 256-byte image, append `-- path/to/demo.rom`. See the [toy machine guide](machines/toy/README.md) for the memory map and ROM format.

To play *Meteor Scoop*, install the SDL2 development libraries and run:

```sh
cargo run --release -p emulatorverse-machine-nes --features desktop --bin play
```

Use the arrow keys to catch falling meteors. For other cartridges, controls, and headless operation, see the [NES guide](machines/nes/README.md).

To render the Atari 2600 demo in your terminal:

```sh
cargo run -q -p emulatorverse-machine-atari2600
```

Run the workspace tests:

```sh
cargo test --workspace
```

The default tests need no external test data. For CPU and NES conformance tests, see the [test data guide](tests/README.md).

## Build your own machine

Start with [Add a new machine in an afternoon](docs/tutorial.md). The example connects a 6502 to RAM, ROM, and an output register. Its program counts to 10 in 147 emulated cycles:

```sh
cargo run -p emulatorverse-machine-toy --example counter
cargo doc --no-deps --open -p emulatorverse-core
```

Use `emulatorverse-core`, `emulatorverse-cpu6502`, and `emulatorverse-devices` for a new machine. The handwritten `emulatorverse-cpu6502-reference` is a baseline for testing. The parser and code generator are internal build tools.

## Further reading

- [Specification format](docs/spec-format.md) covers syntax, cycle profiles, and chip variants.
- [Benchmarks](docs/benchmarks.md) compare the generated and handwritten interpreters.
- [Release readiness](docs/release.md) lists the six library packages and verification steps.
- [Reference core](docs/reference-core.md) covers the handwritten implementation.
- [Project plan](PLAN.md) outlines the path from CPU emulation to complete machines.

## License

Original project code and documentation are available under the [MIT license](LICENSE). External test data has separate upstream terms.
