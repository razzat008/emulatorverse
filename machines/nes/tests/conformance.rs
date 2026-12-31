use emulatorverse_core::Bus;
use emulatorverse_machine_nes::{boot, Nes};
use std::{fs, path::Path};

fn data(name: &str) -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/data/nes")
        .join(name)
}

#[test]
#[ignore = "requires the pinned NES fixtures"]
fn nestest() {
    let mut n = boot(&fs::read(data("other/nestest.nes")).unwrap()).unwrap();
    n.cpu.pc = 0xc000;
    let log = fs::read_to_string(data("other/nestest.log")).unwrap();
    assert_eq!(log.lines().count(), 8991);
    for (i, line) in log.lines().enumerate() {
        let c = &n.cpu;
        let p = &n.devices.ppu;
        let state = format!(
            "{:04X} A:{:02X} X:{:02X} Y:{:02X} P:{:02X} SP:{:02X} PPU:{:3},{:3} CYC:{}",
            c.pc,
            c.a,
            c.x,
            c.y,
            c.status,
            c.sp,
            p.scanline,
            p.dot,
            n.cycles() + 7
        );
        assert_eq!(
            state,
            format!("{} {}", &line[..4], &line[48..]),
            "step {} {line}",
            i + 1
        );
        n.step().unwrap();
    }
    assert_eq!([n.devices.read(2), n.devices.read(3)], [0, 0]);
}

fn blargg(n: &mut Nes) -> String {
    for _ in 0..8_000_000 {
        if let Err(e) = n.step() {
            return format!("{e:?} at {:04X}", n.cpu.pc);
        }
        if n.devices.peek_ram(0x6001) == 0xde
            && n.devices.peek_ram(0x6002) == 0xb0
            && n.devices.peek_ram(0x6003) == 0x61
        {
            let status = n.devices.peek_ram(0x6000);
            if status < 128 {
                if status == 0 {
                    return String::new();
                }
                let text: String = (0x6004..0x6200)
                    .map(|a| n.devices.read(a))
                    .take_while(|b| *b != 0)
                    .map(char::from)
                    .collect();
                return format!("{status} {text}");
            }
        }
    }
    format!("timeout at {:04X}", n.cpu.pc)
}

#[test]
#[ignore = "requires the pinned NES fixtures"]
fn test_roms() {
    let mut failures = vec![];
    for (folder, count) in [
        ("apu_test/rom_singles", 8),
        ("instr_test-v5/rom_singles", 16),
        ("ppu_vbl_nmi/rom_singles", 10),
    ] {
        let mut tested = 0;
        for f in fs::read_dir(data(folder)).unwrap() {
            let path = f.unwrap().path();
            if path.extension().is_none_or(|x| x != "nes") {
                continue;
            }
            let name = path.file_name().unwrap().to_string_lossy();
            tested += 1;
            let mut n = boot(&fs::read(&path).unwrap()).unwrap();
            let result = blargg(&mut n);
            if !result.is_empty() {
                failures.push(format!("{name}: {result}"));
            } else {
                println!("passed {folder}/{name}");
            }
        }
        assert_eq!(tested, count, "incomplete fixture set: {folder}");
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
