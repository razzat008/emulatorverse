# 6502 dispatch benchmark

Run from the repository root:

```sh
cargo bench --locked -p emulatorverse-cpu6502 --bench dispatch
```

The [benchmark](../crates/cpu6502/benches/dispatch.rs) compares both MOS
6502 interpreters on the same flat 64 KiB bus. One loop executes `INX`,
`STX $10`, `LDA $10`, `EOR #$55`, and `JMP $0000`. Each sample starts
with fresh CPU state and zero-filled memory. Only the execution loop is
timed. Afterward the benchmark checks the cycle total and final RAM byte.

Each interpreter warms up for 100,000 loops. Nine timed samples alternate
which interpreter goes first. Each sample is 1,000,000 loops, or 5,000,000
instructions and 13,000,000 emulated bus cycles. Rates use the median time.

## Local measurement

Linux x86-64, Intel Core i7-8565U, Rust 1.101.0 (`4fe83d837`), Cargo's
optimized bench profile. The host was not isolated or frequency-locked.

| Interpreter | Median | Min–max | Million instructions/s | Million cycles/s |
| --- | ---: | ---: | ---: | ---: |
| Generated | 86.856 ms | 86.136–99.447 ms | 57.57 | 149.67 |
| Handwritten reference | 31.696 ms | 30.351–35.888 ms | 157.75 | 410.15 |

The reference interpreter completed this workload about 2.74 times as fast.
The measurement includes address calculation, memory traffic and flag
updates. It does not isolate any one cause of the difference. This small
loop omits page crossings, interrupts, device scheduling, video and audio;
the figures cannot predict frame rates or general game performance.
