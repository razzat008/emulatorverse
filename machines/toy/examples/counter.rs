//! Tutorial machine: increment one RAM byte until the output port reaches 10.
use emulatorverse_core::{Bus, Clocked, Machine};
use emulatorverse_cpu6502::GeneratedCpu;
use emulatorverse_devices::{AddressRange, Ram, Rom};

struct Board {
    ram: Ram,
    rom: Rom,
    output: u8,
    ticks: u64,
}

impl Bus for Board {
    fn read(&mut self, address: u16) -> u8 {
        self.ram
            .read(address)
            .or_else(|| self.rom.read(address))
            .unwrap_or(0)
    }

    fn write(&mut self, address: u16, value: u8) {
        if address == 0x4000 {
            self.output = value;
        } else {
            self.ram.write(address, value);
        }
    }
}

impl Clocked for Board {
    fn tick(&mut self) {
        self.ticks += 1;
    }
}

fn main() {
    let mut image = [0; 256];
    image[..10].copy_from_slice(&[
        0xe6, 0x10, // INC $10
        0xa5, 0x10, // LDA $10
        0x8d, 0, 0x40, // STA $4000
        0x4c, 0, 0xff, // JMP $FF00
    ]);
    image[0xfc..0xfe].copy_from_slice(&0xff00_u16.to_le_bytes());
    let board = Board {
        ram: Ram::new(AddressRange::new(0, 0x1fff), 2048),
        rom: Rom::new(AddressRange::new(0xff00, 0xffff), image),
        output: 0,
        ticks: 0,
    };
    let cpu = GeneratedCpu::new().with_reset_vector(|a| board.rom.read(a).unwrap());
    let mut machine = Machine::new(cpu, board);
    assert!(machine.run_until(200, |b| b.output == 10).unwrap());
    assert_eq!(machine.cycles(), 147);
    assert_eq!(machine.devices.ticks, machine.cycles());
    println!(
        "output={} cycles={}",
        machine.devices.output,
        machine.cycles()
    );
}
