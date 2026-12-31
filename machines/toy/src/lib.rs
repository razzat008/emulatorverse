//! A small 6502 machine with a terminal, a cycle counter and a halt port.

use emulatorverse_core::{Bus, Clocked, Machine};
use emulatorverse_cpu6502::GeneratedCpu;
use emulatorverse_devices::{AddressRange, Ram, Rom};

/// The page mapped at `$FF00`, including interrupt vectors.
pub type Image = [u8; 256];
/// Assembled toy computer.
pub type Toy = Machine<GeneratedCpu, Devices>;

/// Hand-assembled at $FF00. The trailing zero after the message ends the loop.
pub const DEMO: Image = {
    let code = [
        0xa2, 0x00, // LDX #0
        0xbd, 0x10, 0xff, // loop: LDA $FF10,X
        0xf0, 0x06, // BEQ done
        0x8d, 0x00, 0x40, // STA $4000
        0xe8, // INX
        0xd0, 0xf5, // BNE loop
        0x8d, 0x01, 0x40, // done: STA $4001
    ];
    let message = b"Hello, Emulatorverse!\n";
    let mut image = [0; 256];
    let mut i = 0;
    while i < code.len() {
        image[i] = code[i];
        i += 1;
    }
    while i < code.len() + message.len() {
        image[i] = message[i - code.len()];
        i += 1;
    }
    image[0xfd] = 0xff; // $FFFC/$FFFD = $FF00
    image
};

/// Memory map, terminal, halt latch and cycle counter.
pub struct Devices {
    ram: Ram,
    rom: Rom,
    counter: u8,
    /// Bytes written to the terminal since the last drain.
    pub output: Vec<u8>,
    /// Whether software wrote to the halt port.
    pub halted: bool,
}

impl Bus for Devices {
    fn read(&mut self, address: u16) -> u8 {
        if address == 0x4002 {
            return self.counter;
        }
        self.ram
            .read(address)
            .or_else(|| self.rom.read(address))
            .unwrap_or(0)
    }

    fn write(&mut self, address: u16, value: u8) {
        match address {
            0x4000 => self.output.push(value),
            0x4001 => self.halted = true,
            _ => {
                self.ram.write(address, value);
            }
        }
    }
}

impl Clocked for Devices {
    fn tick(&mut self) {
        self.counter = self.counter.wrapping_add(1);
    }
}

/// Start at the reset vector, with the clock at the first instruction.
pub fn boot(image: Image) -> Toy {
    let rom = Rom::new(AddressRange::new(0xff00, 0xffff), image);
    let cpu = GeneratedCpu::new().with_reset_vector(|a| rom.read(a).unwrap());
    Machine::new(
        cpu,
        Devices {
            ram: Ram::new(AddressRange::new(0, 0x1fff), 2048),
            rom,
            counter: 0,
            output: Vec::new(),
            halted: false,
        },
    )
}
