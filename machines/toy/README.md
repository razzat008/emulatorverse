# Toy 6502 machine

Run `cargo run -q -p emulatorverse-machine-toy` to boot the [built-in demo](src/lib.rs).
Pass `-- path/to/image.rom` to use a raw 256-byte image instead. The machine
starts at the little-endian address stored at offsets `$FC` and `$FD`.
The clock starts at the first instruction; reset bus cycles are omitted.

| Address | Behavior |
| --- | --- |
| `$0000–$1FFF` | 2 KiB of zeroed RAM repeated four times |
| `$4000` | Write one byte to the terminal |
| `$4001` | Write any byte to halt after this instruction |
| `$4002` | Read the low byte of the elapsed cycle count |
| `$FF00–$FFFF` | ROM, writes ignored |

Unmapped reads return zero. Unmapped writes have no effect. The scheduler
ticks the counter after each bus access. The CLI stops with an error if the
machine is still running after one million cycles.

For a minimal image that prints `!`, start with 256 zero bytes. Write
`A9 21 8D 00 40 8D 01 40` at offset zero and `00 FF` at offset `$FC`.
Those instructions load `!`, write it to the terminal, then write to the halt port.
