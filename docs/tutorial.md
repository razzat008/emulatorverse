# Add a new machine in an afternoon

Build a 6502 computer with 2 KiB of RAM, a 256-byte ROM and one output
register. The ROM increments a byte and sends each new value to the register.
The host stops the machine when it sees 10. You can follow the complete
[counter example](../machines/toy/examples/counter.rs) in an editor.

From the repository root, with stable Rust installed, run:

```sh
cargo run -p emulatorverse-machine-toy --example counter
```

Expected output:

```text
output=10 cycles=147
```

## 1. Choose the address map

| CPU addresses | Device | Behavior |
| --- | --- | --- |
| `$0000–$1FFF` | RAM | 2 KiB repeated four times, including zero page and stack |
| `$4000` | Output port | Each write replaces the previous value |
| `$FF00–$FFFF` | ROM | Holds the program and reset vector |
| Elsewhere | Unmapped | Reads return zero; writes are ignored |

To experiment, copy `counter.rs` to `machines/toy/examples/my_board.rs`
and run `cargo run -p emulatorverse-machine-toy --example my_board`. The toy
package already depends on the three libraries you need. For a separate
project alongside this checkout, use these dependencies:

```toml
[dependencies]
emulatorverse-core = { path = "../emulatorverse/crates/core" }
emulatorverse-cpu6502 = { path = "../emulatorverse/crates/cpu6502" }
emulatorverse-devices = { path = "../emulatorverse/crates/devices" }
```

## 2. Implement the board

The example's `Board` owns a `Ram`, a `Rom`, the last output byte, and a
tick counter. Its `Bus` implementation asks RAM and ROM whether they cover
each read. Both return `Option<u8>` so a mapped zero stays distinguishable
from an unmapped address. `Ram::new(AddressRange::new(0, 0x1fff), 2048)`
makes `$0810` an alias of `$0010`.

For writes, handle `$4000` first. Forward everything else to `Ram::write`,
which ignores addresses outside its window. This also protects the ROM.
To add an input port, intercept a read before the memory lookup and return
a byte stored on `Board`.

## 3. Supply a clock

`Clocked::tick` increments `ticks`. The scheduler calls it once after each
CPU read or write, including dummy cycles and stalled reads. Advance timers
here. Calling `tick` yourself from `Bus::read` would double-count.

The default bus leaves IRQ and NMI inactive and RDY high. If you implement
RDY, make sure device ticks eventually release it. `run_until` checks its
budget between instructions and cannot interrupt a stalled read.

## 4. Install the program

| Address | Bytes | Instruction | Cycles |
| --- | --- | --- | ---: |
| `$FF00` | `E6 10` | Increment RAM at `$10` | 5 |
| `$FF02` | `A5 10` | Load the result into A | 3 |
| `$FF04` | `8D 00 40` | Store A in the output register | 4 |
| `$FF07` | `4C 00 FF` | Jump to `$FF00` | 3 |

The reset vector lives at `$FFFC` and `$FFFD`. Write `$00, $FF` to ROM
offsets `$FC, $FD` in little-endian order. `GeneratedCpu::new()` selects a
MOS 6502; `with_reset_vector` reads the mapped vector and masks IRQs. Cycle
zero is the start of the first instruction.

## 5. Run and check the result

`Machine::new(cpu, board)` connects the processor and clock.
`machine.run_until(200, |b| b.output == 10)` returns `Ok(true)` when the
condition is reached, `Ok(false)` on budget exhaustion, or a CPU error.
Nine complete loops use 135 cycles. The tenth store takes another 12,
so the example asserts **147 cycles** and the same number of device ticks.

Try changing the stop value to 12 and the expected cycle count to 177.
Then try a budget of 100 and check for `Ok(false)`. For a larger project,
see how the [Atari](../machines/atari2600/src/lib.rs) waits for video sync
or how the [NES](../machines/nes/src/lib.rs) stalls the CPU during DMA.
