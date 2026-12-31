# NES

The NES machine combines a generated Ricoh 2A03 core with a cartridge, a
scanline renderer, two controller ports, sprite DMA, and mono audio. The
default build works without a display, audio device, or external ROM.

## Play

Install SDL2 development libraries (for example, `libsdl2-dev` on Debian)
and run from the workspace root:

```sh
cargo run --release -p emulatorverse-machine-nes --features desktop --bin play
```

The built-in game, [Meteor Scoop](src/scoop.rs), runs as a mapper-0
cartridge. Move left and right to catch a falling meteor. A catch plays
a short sound and advances the score marker at the top of the screen.
A miss resets the streak.

Append `-- path/to/game.nes` to play a compatible cartridge you own.
Use the arrow keys for the D-pad, Z and X for A and B, right Shift for
Select, Enter for Start, and Escape to quit.

## Headless use

```sh
cargo run --release -p emulatorverse-machine-nes -- --demo 120
cargo run --release -p emulatorverse-machine-nes -- path/to/game.nes 120
```

These commands print the number of frames, elapsed CPU cycles, program
counter, and audio sample count. The default run lasts 120 frames.

For a custom frontend, `boot(&image)` returns a `Machine`. Set
`nes.devices.controllers[0]` before calling `run_frame(&mut nes)`.
The button mask from bit 0 to 7 is A, B, Select, Start, Up, Down, Left,
Right. Read `nes.devices.ppu.pixels` for 256 × 240 row-major palette
indices and drain `nes.devices.take_audio()` each frame for 44.1 kHz
mono `f32` samples. `nes.step()` runs a single instruction or interrupt.

## Compatibility

- NTSC iNES: NROM (0), UxROM (2), and CNROM (3), with horizontal or
  vertical mirroring. NES 2.0, PAL and four-screen layouts are unsupported.
- Rendering evaluates a whole scanline at once. Mid-line changes, sprite
  overflow quirks and color emphasis are approximate or omitted.
- The audio mixer is approximate. Pulse sweep and DMC bus steals are
  omitted. Cartridge RAM is in memory only; battery saves are not persisted.
- The machine starts at the reset vector. The trace comparison includes the
  seven initial CPU cycles; `Machine::cycles()` counts from the first instruction.

The [fixture guide](../../tests/README.md) explains the optional `nestest`
trace comparison and CPU, PPU, and APU ROM suites.
