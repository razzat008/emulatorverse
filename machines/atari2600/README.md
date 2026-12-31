# Atari 2600: Launch Beacon

Run the original 2 KiB [Launch Beacon cartridge](src/beacon.rs) from the
workspace root:

```sh
cargo run -q -p emulatorverse-machine-atari2600
```

The cartridge draws a rocket with a porthole, fins, and exhaust. The terminal
shows one completed frame at 40 × 32 character resolution. The program
samples one pixel per 4 × 6 block and maps luminance to characters, so hue
changes are only visible in the full framebuffer.

To run a compatible raw cartridge and print its tenth frame:

```sh
cargo run -q -p emulatorverse-machine-atari2600 -- path/to/image.bin 10
```

## Machine API

`boot(&image)` accepts unbanked 2 or 4 KiB ROMs. `run_frame(&mut machine)`
waits for the next complete interval between rising VSYNC edges. A program
that never produces a frame returns `Error::MissingSync` after a bounded
wait. Use `machine.step()` for instruction-level control.

`machine.devices.pixels()` returns the last completed 160 × 192 frame of
TIA color codes. The demo changes hue every 16 frames. Set
`machine.devices.fire = true` before advancing a frame to turn the rocket
green. `directions` holds the first joystick's up, down, left, and right
buttons in bits 0–3, with a set bit meaning pressed.

## Hardware scope

This example implements the 6507, mirrored RIOT RAM, a countdown timer,
digital joystick and trigger input, and the TIA playfield, color, reflection,
blanking and sync registers. It crops output to the first 192 active lines.
It omits player and missile graphics, ball, collisions, audio, paddles,
bank switching, and exact register write delays. General game compatibility
has not been established.

Run `cargo test -p emulatorverse-machine-atari2600` for the cartridge,
timing, memory, input, and missing-sync checks. No downloads are required.
