//! NTSC Atari 2600 subset: fixed cartridges, RIOT RAM/timer and TIA playfield.

mod beacon;
mod tia;

pub use beacon::demo;
pub use tia::{HEIGHT, WIDTH};

use emulatorverse_core::{Bus, Clocked, Machine};
use emulatorverse_cpu6502::{CpuError, CpuVariant, GeneratedCpu};
use emulatorverse_devices::{AddressRange, Ram, Rom};
use tia::Tia;

/// A 6507 coupled to a fixed cartridge, RIOT and TIA.
pub type Atari = Machine<GeneratedCpu, Devices>;
/// 228 color clocks at three clocks per CPU cycle.
pub const CYCLES_PER_LINE: u64 = 76;

#[derive(Debug, PartialEq, Eq)]
/// Failure during cartridge loading or frame execution.
pub enum Error {
    /// Image length in bytes was neither 2048 nor 4096.
    CartridgeSize(usize),
    /// Instruction execution failed.
    Cpu(CpuError),
    /// No complete VSYNC interval within the frame budget.
    MissingSync,
}

/// Load a raw, unbanked cartridge. A 2 KiB image repeats in both halves
/// of the 4 KiB cartridge window.
pub fn boot(image: &[u8]) -> Result<Atari, Error> {
    if !matches!(image.len(), 2048 | 4096) {
        return Err(Error::CartridgeSize(image.len()));
    }
    let rom = Rom::new(AddressRange::new(0x1000, 0x1fff), image);
    let cpu =
        GeneratedCpu::with_variant(CpuVariant::Mos6507).with_reset_vector(|a| rom.read(a).unwrap());
    Ok(Machine::new(
        cpu,
        Devices {
            rom,
            // A12=0, A9=0, A7=1. A8, A10 and A11 are not connected.
            ram: Ram::new(AddressRange::new(0x80, 0xff).ignoring(0x0d00), 128),
            tia: Tia::default(),
            timer: Timer::default(),
            ready: true,
            directions: 0,
            fire: false,
        },
    ))
}

/// Run to the next completed software-timed frame. Allow for the first
/// partial frame, and bound execution if the cartridge never writes VSYNC.
pub fn run_frame(machine: &mut Atari) -> Result<(), Error> {
    let frame = machine.devices.frame();
    if machine
        .run_until(2 * 312 * CYCLES_PER_LINE, |d| d.frame() != frame)
        .map_err(Error::Cpu)?
    {
        Ok(())
    } else {
        Err(Error::MissingSync)
    }
}

/// Atari memory map, input lines and video output.
pub struct Devices {
    rom: Rom,
    ram: Ram,
    tia: Tia,
    timer: Timer,
    ready: bool,
    /// Pressed joystick directions in bits 0..3: up, down, left, right.
    pub directions: u8,
    /// Pull the first trigger input low when pressed.
    pub fire: bool,
}

impl Devices {
    /// Number of complete intervals between rising VSYNC edges.
    pub fn frame(&self) -> u64 {
        self.tia.frame
    }

    /// Last complete frame, row-major TIA color codes, cropped to 192 lines.
    pub fn pixels(&self) -> &[u8] {
        &self.tia.front
    }
}

impl Bus for Devices {
    fn read(&mut self, address: u16) -> u8 {
        // Sample before the scheduler advances the beam. A read stalled
        // during cycle 75 must still be retried on the following line.
        self.ready = !self.tia.waiting;
        let a = address & 0x1fff;
        if let Some(b) = self.rom.read(a).or_else(|| self.ram.read(a)) {
            return b;
        }
        if a & 0x80 == 0 {
            return match a & 15 {
                12 if self.fire => 0,
                8..=13 => 0x80,
                _ => 0,
            };
        }
        match a & 7 {
            0 => !(self.directions << 4),
            2 => 0xff,
            4 | 6 => self.timer.value,
            5 | 7 => {
                let flag = self.timer.expired;
                self.timer.expired = false;
                u8::from(flag) << 7
            }
            _ => 0,
        }
    }
    fn write(&mut self, address: u16, value: u8) {
        let a = address & 0x1fff;
        if a >= 0x1000 || self.ram.write(a, value) {
            return;
        }
        if a & 0x80 == 0 {
            self.tia.write(a & 63, value);
        } else if a & 0x14 == 0x14 {
            self.timer
                .start(value, [1, 8, 64, 1024][usize::from(a & 3)]);
        }
    }
    fn rdy(&self) -> bool {
        self.ready
    }
}

impl Clocked for Devices {
    fn tick(&mut self) {
        self.timer.tick();
        for _ in 0..3 {
            self.tia.clock();
        }
    }
}

#[derive(Default)]
struct Timer {
    value: u8,
    divider: u16,
    left: u16,
    expired: bool,
}

impl Timer {
    fn start(&mut self, value: u8, divider: u16) {
        self.value = value;
        self.divider = divider;
        self.left = 1;
        self.expired = false;
    }
    fn tick(&mut self) {
        if self.left == 0 {
            return;
        }
        self.left -= 1;
        if self.left == 0 {
            if self.value == 0 {
                self.expired = true;
                self.divider = 1;
            }
            self.value = self.value.wrapping_sub(1);
            self.left = self.divider;
        }
    }
}
