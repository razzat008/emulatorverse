//! Spec-generated bootstrap implementation of the 6502 CPU.

use emulatorverse_core::Bus;

pub const FLAG_CARRY: u8 = 0x01;
pub const FLAG_ZERO: u8 = 0x02;
pub const FLAG_INTERRUPT_DISABLE: u8 = 0x04;
pub const FLAG_DECIMAL: u8 = 0x08;
pub const FLAG_BREAK: u8 = 0x10;
pub const FLAG_UNUSED: u8 = 0x20;
pub const FLAG_OVERFLOW: u8 = 0x40;
pub const FLAG_NEGATIVE: u8 = 0x80;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StepResult {
    pub cycles: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CpuError {
    UnsupportedOpcode(u8),
}

/// Spec-generated CPU state. Only the bootstrap instruction slice is present.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GeneratedCpu {
    pub a: u8,
    pub x: u8,
    pub y: u8,
    pub sp: u8,
    pub status: u8,
    pub pc: u16,
    cycles: u64,
}

impl Default for GeneratedCpu {
    fn default() -> Self {
        Self::new()
    }
}

impl GeneratedCpu {
    pub fn new() -> Self {
        Self {
            a: 0,
            x: 0,
            y: 0,
            sp: 0xfd,
            status: FLAG_UNUSED,
            pc: 0,
            cycles: 0,
        }
    }

    pub fn step<B: Bus>(&mut self, bus: &mut B) -> Result<StepResult, CpuError> {
        let starting_cycles = self.cycles;
        let opcode = self.fetch_byte(bus);
        self.execute_generated(bus, opcode)?;
        self.normalize_status();
        Ok(StepResult {
            cycles: self.cycles - starting_cycles,
        })
    }

    fn read_cycle<B: Bus>(&mut self, bus: &mut B, address: u16) -> u8 {
        loop {
            let value = bus.read(address);
            self.cycles = self.cycles.saturating_add(1);
            if bus.rdy() {
                return value;
            }
        }
    }

    fn write_cycle<B: Bus>(&mut self, bus: &mut B, address: u16, value: u8) {
        bus.write(address, value);
        self.cycles = self.cycles.saturating_add(1);
    }

    fn fetch_byte<B: Bus>(&mut self, bus: &mut B) -> u8 {
        let value = self.read_cycle(bus, self.pc);
        self.pc = self.pc.wrapping_add(1);
        value
    }

    fn push<B: Bus>(&mut self, bus: &mut B, value: u8) {
        self.write_cycle(bus, 0x0100 | u16::from(self.sp), value);
        self.sp = self.sp.wrapping_sub(1);
    }

    fn pop<B: Bus>(&mut self, bus: &mut B) -> u8 {
        self.sp = self.sp.wrapping_add(1);
        self.read_cycle(bus, 0x0100 | u16::from(self.sp))
    }

    fn update_zero_and_negative(&mut self, value: u8) {
        self.set_flag(FLAG_ZERO, value == 0);
        self.set_flag(FLAG_NEGATIVE, value & FLAG_NEGATIVE != 0);
    }

    fn set_flag(&mut self, flag: u8, value: bool) {
        if value {
            self.status |= flag;
        } else {
            self.status &= !flag;
        }
    }

    fn normalize_status(&mut self) {
        self.status = (self.status | FLAG_UNUSED) & !FLAG_BREAK;
    }
}

include!(concat!(env!("OUT_DIR"), "/bootstrap.rs"));
