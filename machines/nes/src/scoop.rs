//! Meteor Scoop, an original NROM-128 cartridge. All game logic runs on
//! the emulated CPU. Zero page: $00 scoop X, $01 meteor X, $02 Y, $03 score.

/// Assemble the original Meteor Scoop game as a complete mapper-0 image.
pub fn demo() -> Vec<u8> {
    let mut image = vec![0; 16 + 16384 + 8192];
    image[..6].copy_from_slice(b"NES\x1a\x01\x01");
    let mut code = vec![
        0x78, 0xd8, // SEI, CLD
        0xa9, 1, 0x8d, 0x15, 0x40, // enable pulse 1
        0xa9, 0x78, 0x85, 0, 0xa9, 0x90, 0x85, 1, // starting X positions
        0xa9, 0x3f, 0x8d, 6, 0x20, 0xa9, 0, 0x8d, 6, 0x20, // palette
    ];
    for color in [0x0c, 0x11, 0x21, 0x31]
        .repeat(4)
        .into_iter()
        .chain([0x0c, 0x2b, 0x28, 0x30])
    {
        code.extend([0xa9, color, 0x8d, 7, 0x20]);
    }
    code.extend([
        0xa9, 0, 0x8d, 5, 0x20, 0x8d, 5, 0x20, 0xa9, 0x14, 0x8d, 1, 0x20, // sprites on
    ]);
    // Wait for vblank interrupts. Polling $2002 in a tight loop can
    // suppress a vblank edge when the read lands on the preceding dot.
    code.extend([0xa9, 0x80, 0x8d, 0, 0x20]);
    let idle = 0x8000 + code.len() as u16;
    code.extend([0x4c, idle as u8, (idle >> 8) as u8]);
    let frame = 0x8000 + code.len() as u16;
    code.extend([
        0xa9, 1, 0x8d, 0x16, 0x40, 0xa9, 0, 0x8d, 0x16, 0x40, 0xa2, 6, 0xad, 0x16, 0x40, 0xca,
        0xd0, 0xfa, // skip to Left
        0xad, 0x16, 0x40, 0x4a, 0x90, 6, 0xc6, 0, 0xc6, 0, 0xc6, 0, 0xad, 0x16, 0x40, 0x4a, 0x90,
        6, 0xe6, 0, 0xe6, 0, 0xe6, 0, 0xe6, 2, 0xe6, 2, 0xa5, 2, 0xc9, 200, // advance meteor
    ]);
    let branch = code.len();
    code.extend([
        0x90, 0, // BCC draw
        0xa5, 1, 0x38, 0xe5, 0, 0x18, 0x69, 6, 0xc9, 28, // relative X
        0xb0, 19, // BCS miss
        0xe6, 3, // INC score
        0xa9, 0x84, 0x8d, 0, 0x40, 0xa9, 0x80, 0x8d, 2, 0x40, 0xa9, 0x08, 0x8d, 3,
        0x40, // catch sound
        0xd0, 4, // BNE reset
        0xa9, 0, 0x85, 3, // miss: clear score
        0xa9, 0, 0x85, 2, 0xa5, 1, 0x18, 0x69, 89, 0x85, 1,
    ]);
    code[branch + 1] = (code.len() - branch - 2) as u8;
    code.extend([0xa9, 0, 0x8d, 3, 0x20]); // OAM address
    for i in 0..3 {
        code.extend([
            0xa9,
            208,
            0x8d,
            4,
            0x20,
            0xa9,
            1,
            0x8d,
            4,
            0x20,
            0xa9,
            0,
            0x8d,
            4,
            0x20,
            0xa5,
            0,
            0x18,
            0x69,
            i * 8,
            0x8d,
            4,
            0x20,
        ]);
    }
    code.extend([
        0xa5, 2, 0x8d, 4, 0x20, 0xa9, 2, 0x8d, 4, 0x20, 0xa9, 0, 0x8d, 4, 0x20, 0xa5, 1, 0x8d, 4,
        0x20, // white score marker moves one tile per catch
        0xa9, 12, 0x8d, 4, 0x20, 0xa9, 3, 0x8d, 4, 0x20, 0xa9, 0, 0x8d, 4, 0x20, 0xa5, 3, 0x0a,
        0x0a, 0x0a, 0x8d, 4, 0x20, 0x40, // RTI
    ]);
    image[16..16 + code.len()].copy_from_slice(&code);
    let chr = 16 + 16384;
    image[chr - 6..chr].copy_from_slice(&[frame as u8, (frame >> 8) as u8, 0, 128, 0, 128]);
    image[chr + 16..chr + 24].copy_from_slice(&[0xff, 0xff, 0xff, 0x7e, 0x3c, 0x18, 0, 0]);
    image[chr + 40..chr + 48].copy_from_slice(&[8, 24, 56, 124, 254, 254, 124, 56]);
    image[chr + 48..chr + 64].fill(0x7e);
    image
}
