use emulatorverse_core::Bus;
use emulatorverse_machine_nes::{boot, demo, run_frame, Cartridge, Devices, LoadError, WIDTH};

fn image(mapper: u8, prg: u8, chr: u8) -> Vec<u8> {
    let mut rom = vec![0; 16 + usize::from(prg) * 16384 + usize::from(chr) * 8192];
    rom[..4].copy_from_slice(b"NES\x1a");
    rom[4..7].copy_from_slice(&[prg, chr, mapper << 4]);
    rom
}
fn address(d: &mut Devices, a: u16) {
    d.write(0x2006, (a >> 8) as u8);
    d.write(0x2006, a as u8);
}
fn video(d: &mut Devices, a: u16) -> u8 {
    address(d, a);
    if a < 0x3f00 {
        d.read(0x2007);
    }
    d.read(0x2007)
}

#[test]
fn rejects_bad_headers_and_truncated_images() {
    let mut rom = image(0, 1, 1);
    assert_eq!(
        Cartridge::load(&rom[..100]).err(),
        Some(LoadError::Truncated)
    );
    rom[7] = 8;
    assert_eq!(
        Cartridge::load(&rom).err(),
        Some(LoadError::UnsupportedFormat)
    );
    rom[0] = 0;
    assert_eq!(Cartridge::load(&rom).err(), Some(LoadError::InvalidHeader));
    assert_eq!(
        Cartridge::load(&image(0, 3, 1)).err(),
        Some(LoadError::InvalidSize)
    );
    assert_eq!(
        Cartridge::load(&image(4, 2, 1)).err(),
        Some(LoadError::UnsupportedMapper(4))
    );
}

#[test]
fn trainer_reset_vector_and_mirrors() {
    let mut rom = demo();
    rom[6] |= 4;
    rom.splice(16..16, [42; 512]);
    let mut n = boot(&rom).unwrap();
    assert_eq!(n.cpu.pc, 0x8000);
    let d = &mut n.devices;
    assert_eq!(d.read(0x71ff), 42);
    d.write(0x8000, 0);
    assert_eq!(d.read(0xc000), 0x78);
    d.write(0x17ff, 45);
    assert_eq!(d.read(0x7ff), 45);
    address(d, 0x2000);
    d.write(0x3fff, 0x55);
    assert_eq!(video(d, 0x2400), 0x55);
    assert_eq!(video(d, 0x2800), 0);
    address(d, 0x3f10);
    d.write(0x2007, 0x29);
    assert_eq!(video(d, 0x3f00), 0x29);
}

#[test]
fn uxrom_switches_prg_keeps_last_bank_and_accepts_chr_ram() {
    let mut rom = image(2, 4, 0);
    rom[6] |= 1;
    for i in 0..4 {
        rom[16 + 16384 * i] = i as u8;
    }
    let mut d = boot(&rom).unwrap().devices;
    assert_eq!(d.read(0x8000), 0);
    d.write(0x8000, 2);
    assert_eq!(d.read(0x8000), 2);
    assert_eq!(d.read(0xc000), 3);
    address(&mut d, 8);
    d.write(0x2007, 91);
    assert_eq!(video(&mut d, 8), 91);
    address(&mut d, 0x2000);
    d.write(0x2007, 77);
    assert_eq!(video(&mut d, 0x2800), 77);
}

#[test]
fn cnrom_selects_read_only_chr_bank() {
    let mut rom = image(3, 2, 4);
    rom[16 + 32768 + 8192] = 0x42;
    let mut d = boot(&rom).unwrap().devices;
    assert_eq!(video(&mut d, 0), 0);
    d.write(0xffff, 1);
    address(&mut d, 0);
    d.write(0x2007, 0);
    assert_eq!(video(&mut d, 0), 0x42);
}

#[test]
fn controller_shift_registers_latch_both_players() {
    let mut d = boot(&demo()).unwrap().devices;
    d.controllers = [0x81, 0x42];
    d.write(0x4016, 1);
    assert_eq!(d.read(0x4016) & 1, 1);
    d.write(0x4016, 0);
    d.controllers = [0; 2];
    for (port, expected) in [(0x4016, 0x81), (0x4017, 0x42)] {
        let mut bits = 0;
        for i in 0..8 {
            bits |= (d.read(port) & 1) << i;
        }
        assert_eq!(bits, expected);
        assert_eq!(d.read(port) & 1, 1);
    }
}

#[test]
fn dma_stalls_reads_for_both_parities_and_wraps_oam() {
    for (opcode, stall) in [(0xea, 513), (0x24, 514)] {
        let mut rom = demo();
        rom[16..24].copy_from_slice(&[opcode, 0xea, 0xa9, 2, 0x8d, 0x14, 0x40, 0xea]);
        let mut n = boot(&rom).unwrap();
        for i in 0..256 {
            n.devices.write(0x200 + i, i as u8);
        }
        n.devices.write(0x2003, 19);
        while n.cpu.pc != 0x8007 {
            n.step().unwrap();
        }
        assert_eq!(n.step().unwrap(), stall + 2);
        assert_eq!(n.cpu.pc, 0x8008);
        for i in 0..=255u8 {
            n.devices.write(0x2003, i.wrapping_add(19));
            assert_eq!(n.devices.read(0x2004), i);
        }
    }
}

#[test]
fn background_fetches_tile_and_attribute_and_sets_sprite_hit() {
    let mut rom = image(0, 1, 0);
    rom[16..19].copy_from_slice(&[0x4c, 0, 128]);
    rom[16 + 0x3ffd] = 128;
    let mut n = boot(&rom).unwrap();
    for (a, v) in [(0, 0xff), (0x23c0, 2), (0x3f09, 0x13), (0x3f11, 0x27)] {
        address(&mut n.devices, a);
        n.devices.write(0x2007, v);
    }
    for b in [7, 0, 0, 5] {
        n.devices.write(0x2004, b);
    }
    n.devices.write(0x2000, 0);
    n.devices.write(0x2005, 0);
    n.devices.write(0x2005, 0);
    n.devices.write(0x2001, 30);
    run_frame(&mut n).unwrap();
    run_frame(&mut n).unwrap();
    assert_eq!(n.devices.ppu.pixels[WIDTH * 8], 0x13);
    assert_eq!(n.devices.ppu.pixels[WIDTH * 8 + 5], 0x27);
    assert_ne!(n.devices.read(0x2002) & 64, 0);
}

#[test]
fn playing_the_cartridge_moves_the_scoop_and_a_catch_makes_sound() {
    let mut n = boot(&demo()).unwrap();
    run_frame(&mut n).unwrap();
    n.devices.controllers[0] = 128;
    for _ in 0..8 {
        run_frame(&mut n).unwrap();
    }
    assert_eq!(n.devices.peek_ram(0), 144);
    assert_eq!(n.devices.ppu.pixels[209 * WIDTH + 144], 0x2b);
    n.devices.controllers[0] = 0;
    assert!(n.devices.take_audio().iter().all(|x| *x == 0.0));
    for _ in 0..94 {
        run_frame(&mut n).unwrap();
    }
    assert_eq!(n.devices.peek_ram(3), 1);
    assert!(n.devices.take_audio().iter().any(|x| *x > 0.01));
    for _ in 0..100 {
        run_frame(&mut n).unwrap();
    }
    assert_eq!(n.devices.peek_ram(3), 0);
}
