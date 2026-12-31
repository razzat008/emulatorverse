//! Launch Beacon: a hand-assembled 2 KiB cartridge. The 6507 generates
//! sync, reads the trigger and streams one half of a reflected playfield.

/// Build a cartridge that displays a flashing rocket against a dark sky.
pub fn demo() -> [u8; 2048] {
    let mut rom = [0; 2048];
    let mut code = vec![
        0x78, 0xd8, // SEI, CLD
        0xa9, 0, 0x85, 0x80, // frame counter in RIOT RAM
        0xa9, 1, 0x85, 10, // CTRLPF: reflect
        0xa9, 0x82, 0x85, 9, // COLUBK
    ];
    let frame = 0xf800 + code.len() as u16;
    code.extend([
        0xa9, 2, 0x85, 0, 0x85, 1, // VSYNC and VBLANK
        0x85, 2, 0x85, 2, 0x85, 2, // three WSYNCs
        0xa9, 0, 0x85, 0, // end VSYNC
        0xe6, 0x80, 0xa5, 0x80, 0x29, 0x10, 0x09, 0x2e, // flash every 16 frames
        0x24, 12, 0x30, 2, 0xa9, 0xce, // BIT INPT4: green when pressed
        0x85, 8, // COLUPF
        0xa2, 36, 0x85, 2, 0xca, 0xd0, 0xfb, // 36 blank lines
        0xa2, 0, 0x85, 2, 0x86, 1, // final blank line, STX VBLANK
    ]);
    let line = code.len();
    code.extend([
        0xbd, 0, 0xf9, 0x85, 14, // LDA $F900,X / STA PF1
        0xbd, 0, 0xfa, 0x85, 15, // LDA $FA00,X / STA PF2
        0xe8, 0x85, 2, 0xe0, 192, // INX / STA WSYNC / CPX #192
    ]);
    code.extend([0xd0, (line as isize - code.len() as isize - 2) as u8]);
    code.extend([
        0xa9,
        2,
        0x85,
        1, // overscan
        0xa2,
        30,
        0x85,
        2,
        0xca,
        0xd0,
        0xfb,
        0x4c,
        frame as u8,
        (frame >> 8) as u8,
    ]);
    rom[..code.len()].copy_from_slice(&code);
    // Each row supplies the inner 16 of the 20 left-hand playfield bits.
    // Twelve scanlines per row. The TIA supplies the right-hand reflection.
    let rows = [
        "................",
        "...............#",
        "..............##",
        "....#........###",
        "............####",
        "............##..",
        "............##..",
        "............####",
        "...........#####",
        "..........######",
        ".........###.###",
        ".........##.....",
        "..............##",
        "...............#",
        "................",
        "................",
    ];
    for y in 0..192 {
        for (i, c) in rows[y / 12].bytes().enumerate() {
            if c == b'#' {
                if i < 8 {
                    rom[0x100 + y] |= 128 >> i;
                } else {
                    rom[0x200 + y] |= 1 << (i - 8);
                }
            }
        }
    }
    rom[0x7fc..].copy_from_slice(&[0, 0xf8, 0, 0xf8]);
    rom
}
