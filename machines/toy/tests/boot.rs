use emulatorverse_core::Bus;
use emulatorverse_machine_toy::{boot, Image, DEMO};
use std::process::Command;

const TOY: &str = env!("CARGO_BIN_EXE_emulatorverse-machine-toy");

fn program(code: &[u8]) -> Image {
    let mut image = [0; 256];
    image[0x20..0x20 + code.len()].copy_from_slice(code);
    image[0xfc..0xfe].copy_from_slice(&0xff20u16.to_le_bytes());
    image
}

#[test]
fn demo_prints_to_stdout() {
    let result = Command::new(TOY).output().unwrap();
    assert!(result.status.success(), "{result:?}");
    assert_eq!(result.stdout, b"Hello, Emulatorverse!\n");
}

#[test]
fn boots_external_image_at_its_own_vector_and_rejects_short_images() {
    let path = std::env::temp_dir().join(format!("toy-{}.rom", std::process::id()));
    let image = program(&[0xa9, b'!', 0x8d, 0, 0x40, 0x8d, 1, 0x40]);
    std::fs::write(&path, image).unwrap();
    let result = Command::new(TOY).arg(&path).output().unwrap();
    std::fs::write(&path, [0]).unwrap();
    let short = Command::new(TOY).arg(&path).output().unwrap();
    std::fs::remove_file(path).unwrap();
    assert!(result.status.success(), "{result:?}");
    assert_eq!(result.stdout, b"!");
    assert!(!short.status.success());
    assert!(String::from_utf8_lossy(&short.stderr).contains("256-byte ROM"));
}

#[test]
fn counter_ticks_during_instructions_and_ram_is_mirrored() {
    let mut toy = boot(program(&[
        0xad, 2, 0x40, // LDA counter (before tick 4)
        0x85, 0x10, // STA $10
        0xad, 0x10, 0x18, // LDA $1810
        0x8d, 0, 0x40, // STA output
        0x8d, 1, 0x40, // STA halt
    ]));
    for cycles in [4, 3, 4, 4, 4] {
        assert!(!toy.devices.halted);
        assert_eq!(toy.step().unwrap(), cycles);
    }
    assert!(toy.devices.halted);
    assert_eq!(toy.devices.output, [3]);
    assert_eq!(toy.cycles(), 19);
    assert_eq!(toy.devices.read(0x4002), 19);
}

#[test]
fn decoding_respects_boundaries_and_ignores_rom_writes() {
    let mut bus = boot(DEMO).devices;
    bus.write(0x1fff, 42);
    bus.write(0x2000, 99);
    bus.write(0xff00, 0);
    assert_eq!(bus.read(0x07ff), 42);
    assert_eq!(bus.read(0), 0);
    assert_eq!(bus.read(0x2000), 0);
    assert_eq!(bus.read(0xff00), 0xa2);
}
