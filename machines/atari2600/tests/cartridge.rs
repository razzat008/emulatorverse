use emulatorverse_core::Bus;
use emulatorverse_machine_atari2600::{
    boot, demo, run_frame, Atari, Error, CYCLES_PER_LINE, HEIGHT, WIDTH,
};

fn program(bytes: &[u8]) -> Atari {
    let mut image = [0; 4096];
    image[..bytes.len()].copy_from_slice(bytes);
    image[4092..4094].copy_from_slice(&0xf000u16.to_le_bytes());
    boot(&image).unwrap()
}

#[test]
fn cartridge_and_riot_decode_only_connected_address_lines() {
    assert!(matches!(boot(&[0; 8192]), Err(Error::CartridgeSize(8192))));
    let mut m = boot(&demo()).unwrap();
    assert_eq!(m.cpu.pc, 0xf800);
    assert_eq!(m.devices.read(0x1000), 0x78);
    m.devices.write(0x1800, 0);
    assert_eq!(m.devices.read(0x1800), 0x78);
    m.devices.write(0x1ff, 42);
    assert_eq!(m.devices.read(0xff), 42);
    assert_eq!(m.devices.read(0xdff), 42);
    m.devices.directions = 0b0101;
    assert_eq!(m.devices.read(0x0280), 0xaf);
    m.devices.write(0x280, 1);
    assert_eq!(m.devices.read(0x80), 0);
}

#[test]
fn wsync_releases_on_next_scanline_while_riot_keeps_counting() {
    // LDA #2; STA TIM8T; STA WSYNC; NOP; LDA TIMINT
    let mut m = program(&[0xa9, 2, 0x8d, 0x95, 2, 0x85, 2, 0xea, 0xad, 0x85, 2]);
    assert_eq!(m.cpu.pc, 0xf000);
    assert_eq!(m.step().unwrap(), 2);
    assert_eq!(m.step().unwrap(), 4);
    assert_eq!(m.devices.read(0x284), 1);
    assert_eq!(m.step().unwrap(), 3);
    assert_eq!(m.step().unwrap(), CYCLES_PER_LINE - 9 + 2);
    assert_eq!(m.cpu.pc, 0xf008);
    assert_eq!(m.cycles(), 78);
    m.step().unwrap();
    assert_eq!(m.cpu.a, 0x80);
    assert_eq!(m.devices.read(0x285), 0);
}

#[test]
fn demo_draws_a_reflected_rocket_at_ntsc_frame_rate() {
    let mut m = boot(&demo()).unwrap();
    run_frame(&mut m).unwrap();
    let pixels = m.devices.pixels();
    assert_eq!(pixels.len(), WIDTH * HEIGHT);
    // Foreground widths for the tip, body, porthole, fins and exhaust.
    let widths = [0, 8, 16, 32, 32, 16, 16, 32, 40, 48, 48, 16, 16, 8, 0, 0];
    for (y, row) in pixels.chunks(WIDTH).enumerate() {
        assert!(row.iter().eq(row.iter().rev()));
        assert_eq!(
            row.iter().filter(|&&p| p == 0x2e).count(),
            widths[y / 12],
            "line {y}"
        );
        assert!(row.iter().all(|&p| p == 0x82 || p == 0x2e));
    }
    assert_eq!(pixels[65 * WIDTH + 79], 0x82);
    assert_eq!(pixels[65 * WIDTH + 65], 0x2e);
    for _ in 1..16 {
        let start = m.cycles();
        run_frame(&mut m).unwrap();
        assert_eq!(m.cycles() - start, 262 * CYCLES_PER_LINE);
    }
    assert_eq!(m.devices.pixels()[12 * WIDTH + 79], 0x3e);
    m.devices.fire = true;
    run_frame(&mut m).unwrap();
    assert_eq!(m.devices.pixels()[12 * WIDTH + 79], 0xce);
}

#[test]
fn missing_sync_returns_control_to_the_caller() {
    let mut m = program(&[0x4c, 0, 0xf0]);
    assert!(m.run_until(0, |d| d.frame() == 0).unwrap());
    assert_eq!(m.cycles(), 0);
    assert!(!m.run_until(5, |_| false).unwrap());
    assert_eq!(m.cycles(), 6);
    assert_eq!(run_frame(&mut m), Err(Error::MissingSync));
}
