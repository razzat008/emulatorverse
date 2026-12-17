use std::error::Error;
use std::fmt;

use emulatorverse_core::Bus;

pub const FLAG_CARRY: u8 = 0x01;
pub const FLAG_ZERO: u8 = 0x02;
pub const FLAG_INTERRUPT_DISABLE: u8 = 0x04;
pub const FLAG_DECIMAL: u8 = 0x08;
pub const FLAG_BREAK: u8 = 0x10;
pub const FLAG_UNUSED: u8 = 0x20;
pub const FLAG_OVERFLOW: u8 = 0x40;
pub const FLAG_NEGATIVE: u8 = 0x80;

/// The observable CPU state for the reference 6502.
///
/// Register fields are public to support debuggers and test harnesses. The
/// deterministic initial state is a convenience, not a claim about the
/// power-on values of all 6502-family chips.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cpu6502 {
    pub a: u8,
    pub x: u8,
    pub y: u8,
    pub sp: u8,
    pub status: u8,
    pub pc: u16,
    cycles: u64,
}

impl Default for Cpu6502 {
    fn default() -> Self {
        Self::new()
    }
}

impl Cpu6502 {
    pub const FLAG_CARRY: u8 = FLAG_CARRY;
    pub const FLAG_ZERO: u8 = FLAG_ZERO;
    pub const FLAG_INTERRUPT_DISABLE: u8 = FLAG_INTERRUPT_DISABLE;
    pub const FLAG_DECIMAL: u8 = FLAG_DECIMAL;
    pub const FLAG_BREAK: u8 = FLAG_BREAK;
    pub const FLAG_UNUSED: u8 = FLAG_UNUSED;
    pub const FLAG_OVERFLOW: u8 = FLAG_OVERFLOW;
    pub const FLAG_NEGATIVE: u8 = FLAG_NEGATIVE;

    /// Construct a CPU in a deterministic state suitable for loading a
    /// program or restoring a snapshot.
    pub const fn new() -> Self {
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

    /// Return the total number of bus cycles issued by this CPU.
    pub const fn cycles(&self) -> u64 {
        self.cycles
    }

    /// Execute one instruction and return the number of bus cycles it used.
    pub fn step<B: Bus>(&mut self, bus: &mut B) -> Result<StepResult, CpuError> {
        let starting_cycles = self.cycles;
        let opcode_address = self.pc;
        let opcode = self.fetch_byte(bus);

        match opcode {
            // LDA
            0xa9 => {
                let value = self.fetch_byte(bus);
                self.load_accumulator(value);
            }
            0xa5 => {
                let address = u16::from(self.fetch_byte(bus));
                let value = self.read_cycle(bus, address);
                self.load_accumulator(value);
            }
            0xb5 => {
                let base = self.fetch_byte(bus);
                self.read_cycle(bus, u16::from(base));
                let address = u16::from(base.wrapping_add(self.x));
                let value = self.read_cycle(bus, address);
                self.load_accumulator(value);
            }
            0xad => {
                let address = self.fetch_address(bus);
                let value = self.read_cycle(bus, address);
                self.load_accumulator(value);
            }
            0xbd => {
                let address = self.fetch_address(bus);
                let effective = address.wrapping_add(u16::from(self.x));
                let value = self.read_indexed_value(bus, address, effective);
                self.load_accumulator(value);
            }
            0xb9 => {
                let address = self.fetch_address(bus);
                let effective = address.wrapping_add(u16::from(self.y));
                let value = self.read_indexed_value(bus, address, effective);
                self.load_accumulator(value);
            }
            0xa1 => {
                let pointer = self.fetch_byte(bus).wrapping_add(self.x);
                let address = self.read_zero_page_pointer(bus, pointer);
                let value = self.read_cycle(bus, address);
                self.load_accumulator(value);
            }
            0xb1 => {
                let pointer = self.fetch_byte(bus);
                let base = self.read_zero_page_pointer(bus, pointer);
                let effective = base.wrapping_add(u16::from(self.y));
                let value = self.read_indexed_value(bus, base, effective);
                self.load_accumulator(value);
            }

            // STA
            0x85 => {
                let address = u16::from(self.fetch_byte(bus));
                self.write_cycle(bus, address, self.a);
            }
            0x95 => {
                let base = self.fetch_byte(bus);
                self.read_cycle(bus, u16::from(base));
                let address = u16::from(base.wrapping_add(self.x));
                self.write_cycle(bus, address, self.a);
            }
            0x8d => {
                let address = self.fetch_address(bus);
                self.write_cycle(bus, address, self.a);
            }
            0x9d => {
                let address = self.fetch_address(bus);
                let effective = address.wrapping_add(u16::from(self.x));
                self.dummy_indexed_read(bus, address, effective);
                self.write_cycle(bus, effective, self.a);
            }
            0x99 => {
                let address = self.fetch_address(bus);
                let effective = address.wrapping_add(u16::from(self.y));
                self.dummy_indexed_read(bus, address, effective);
                self.write_cycle(bus, effective, self.a);
            }
            0x81 => {
                let pointer = self.fetch_byte(bus).wrapping_add(self.x);
                let address = self.read_zero_page_pointer(bus, pointer);
                self.write_cycle(bus, address, self.a);
            }
            0x91 => {
                let pointer = self.fetch_byte(bus);
                let base = self.read_zero_page_pointer(bus, pointer);
                let effective = base.wrapping_add(u16::from(self.y));
                self.dummy_indexed_read(bus, base, effective);
                self.write_cycle(bus, effective, self.a);
            }

            // ADC
            0x69 => {
                let value = self.fetch_byte(bus);
                self.add_with_carry(value);
            }
            0x65 => {
                let address = u16::from(self.fetch_byte(bus));
                let value = self.read_cycle(bus, address);
                self.add_with_carry(value);
            }
            0x75 => {
                let base = self.fetch_byte(bus);
                self.read_cycle(bus, u16::from(base));
                let address = u16::from(base.wrapping_add(self.x));
                let value = self.read_cycle(bus, address);
                self.add_with_carry(value);
            }
            0x6d => {
                let address = self.fetch_address(bus);
                let value = self.read_cycle(bus, address);
                self.add_with_carry(value);
            }
            0x7d => {
                let address = self.fetch_address(bus);
                let effective = address.wrapping_add(u16::from(self.x));
                let value = self.read_indexed_value(bus, address, effective);
                self.add_with_carry(value);
            }
            0x79 => {
                let address = self.fetch_address(bus);
                let effective = address.wrapping_add(u16::from(self.y));
                let value = self.read_indexed_value(bus, address, effective);
                self.add_with_carry(value);
            }
            0x61 => {
                let pointer = self.fetch_byte(bus).wrapping_add(self.x);
                let address = self.read_zero_page_pointer(bus, pointer);
                let value = self.read_cycle(bus, address);
                self.add_with_carry(value);
            }
            0x71 => {
                let pointer = self.fetch_byte(bus);
                let base = self.read_zero_page_pointer(bus, pointer);
                let effective = base.wrapping_add(u16::from(self.y));
                let value = self.read_indexed_value(bus, base, effective);
                self.add_with_carry(value);
            }

            // INC
            0xe6 => {
                let address = u16::from(self.fetch_byte(bus));
                self.increment_memory(bus, address);
            }
            0xf6 => {
                let base = self.fetch_byte(bus);
                self.read_cycle(bus, u16::from(base));
                let address = u16::from(base.wrapping_add(self.x));
                self.increment_memory(bus, address);
            }
            0xee => {
                let address = self.fetch_address(bus);
                self.increment_memory(bus, address);
            }
            0xfe => {
                let address = self.fetch_address(bus);
                let effective = address.wrapping_add(u16::from(self.x));
                self.dummy_indexed_read(bus, address, effective);
                self.increment_memory(bus, effective);
            }

            // JSR / RTS
            0x20 => self.jump_to_subroutine(bus),
            0x60 => self.return_from_subroutine(bus),

            // BNE
            0xd0 => self.branch_if_not_equal(bus),

            // PHA / PLA
            0x48 => {
                self.read_cycle(bus, self.pc);
                self.push(bus, self.a);
            }
            0x68 => {
                self.read_cycle(bus, self.pc);
                self.read_cycle(bus, 0x0100 | u16::from(self.sp));
                self.a = self.pop(bus);
                self.update_zero_and_negative(self.a);
            }

            // JMP
            0x4c => self.pc = self.fetch_address(bus),
            0x6c => self.jump_indirect(bus),

            // BRK
            0x00 => self.software_interrupt(bus),

            _ => {
                return Err(CpuError::InvalidOpcode {
                    opcode,
                    address: opcode_address,
                });
            }
        }

        self.normalize_status();
        Ok(StepResult {
            cycles: self.cycles - starting_cycles,
        })
    }

    fn fetch_byte<B: Bus>(&mut self, bus: &mut B) -> u8 {
        let value = self.read_cycle(bus, self.pc);
        self.pc = self.pc.wrapping_add(1);
        value
    }

    fn fetch_address<B: Bus>(&mut self, bus: &mut B) -> u16 {
        let low = u16::from(self.fetch_byte(bus));
        let high = u16::from(self.fetch_byte(bus));
        low | (high << 8)
    }

    fn read_cycle<B: Bus>(&mut self, bus: &mut B, address: u16) -> u8 {
        let mut value = bus.read(address);
        self.cycles = self.cycles.saturating_add(1);
        while !bus.rdy() {
            value = bus.read(address);
            self.cycles = self.cycles.saturating_add(1);
        }
        value
    }

    fn write_cycle<B: Bus>(&mut self, bus: &mut B, address: u16, value: u8) {
        bus.write(address, value);
        self.cycles = self.cycles.saturating_add(1);
    }

    fn read_zero_page_pointer<B: Bus>(&mut self, bus: &mut B, pointer: u8) -> u16 {
        let low = u16::from(self.read_cycle(bus, u16::from(pointer)));
        let high_pointer = pointer.wrapping_add(1);
        let high = u16::from(self.read_cycle(bus, u16::from(high_pointer)));
        low | (high << 8)
    }

    fn read_indexed_value<B: Bus>(&mut self, bus: &mut B, base: u16, effective: u16) -> u8 {
        if page_crossed(base, effective) {
            self.dummy_indexed_read(bus, base, effective);
        }
        self.read_cycle(bus, effective)
    }

    fn dummy_indexed_read<B: Bus>(&mut self, bus: &mut B, base: u16, effective: u16) {
        let wrong_page = (base & 0xff00) | (effective & 0x00ff);
        self.read_cycle(bus, wrong_page);
    }

    fn load_accumulator(&mut self, value: u8) {
        self.a = value;
        self.update_zero_and_negative(value);
    }

    fn add_with_carry(&mut self, value: u8) {
        let carry_in = u16::from(self.status & FLAG_CARRY != 0);
        let binary_sum = u16::from(self.a) + u16::from(value) + carry_in;
        let binary_result = binary_sum as u8;
        let overflow = (!(self.a ^ value) & (self.a ^ binary_result) & FLAG_NEGATIVE) != 0;

        self.set_flag(FLAG_CARRY, binary_sum > 0xff);
        self.set_flag(FLAG_OVERFLOW, overflow);
        self.update_zero_and_negative(binary_result);

        if self.status & FLAG_DECIMAL != 0 {
            // NMOS 6502 N, Z, and V reflect the binary ALU result while the
            // accumulator and carry receive BCD correction.
            // Reference: Visual6502 decimal-mode notes,
            // https://www.nesdev.org/wiki/Visual6502wiki/6502DecimalMode
            let mut low = u16::from(self.a & 0x0f) + u16::from(value & 0x0f) + carry_in;
            let mut high = u16::from(self.a >> 4) + u16::from(value >> 4);
            if low > 9 {
                low += 6;
                high += 1;
            }
            if high > 9 {
                high += 6;
            }
            self.set_flag(FLAG_CARRY, high > 0x0f);
            self.a = ((high << 4) as u8) | ((low as u8) & 0x0f);
        } else {
            self.a = binary_result;
        }
    }

    fn increment_memory<B: Bus>(&mut self, bus: &mut B, address: u16) {
        let value = self.read_cycle(bus, address);
        self.write_cycle(bus, address, value);
        let result = value.wrapping_add(1);
        self.write_cycle(bus, address, result);
        self.update_zero_and_negative(result);
    }

    fn jump_to_subroutine<B: Bus>(&mut self, bus: &mut B) {
        let low = self.fetch_byte(bus);
        self.read_cycle(bus, 0x0100 | u16::from(self.sp));
        self.push(bus, (self.pc >> 8) as u8);
        self.push(bus, self.pc as u8);
        let high = self.fetch_byte(bus);
        self.pc = u16::from(low) | (u16::from(high) << 8);
    }

    fn return_from_subroutine<B: Bus>(&mut self, bus: &mut B) {
        self.read_cycle(bus, self.pc);
        self.read_cycle(bus, 0x0100 | u16::from(self.sp));
        let low = u16::from(self.pop(bus));
        let high = u16::from(self.pop(bus));
        let return_address = low | (high << 8);
        self.read_cycle(bus, return_address);
        self.pc = return_address.wrapping_add(1);
    }

    fn branch_if_not_equal<B: Bus>(&mut self, bus: &mut B) {
        let offset = self.fetch_byte(bus) as i8;
        if self.status & FLAG_ZERO != 0 {
            return;
        }

        let old_pc = self.pc;
        let target = old_pc.wrapping_add_signed(i16::from(offset));
        self.read_cycle(bus, old_pc);
        if page_crossed(old_pc, target) {
            let wrong_page = (old_pc & 0xff00) | (target & 0x00ff);
            self.read_cycle(bus, wrong_page);
        }
        self.pc = target;
    }

    fn push<B: Bus>(&mut self, bus: &mut B, value: u8) {
        let address = 0x0100 | u16::from(self.sp);
        self.write_cycle(bus, address, value);
        self.sp = self.sp.wrapping_sub(1);
    }

    fn pop<B: Bus>(&mut self, bus: &mut B) -> u8 {
        self.sp = self.sp.wrapping_add(1);
        let address = 0x0100 | u16::from(self.sp);
        self.read_cycle(bus, address)
    }

    fn jump_indirect<B: Bus>(&mut self, bus: &mut B) {
        let pointer = self.fetch_address(bus);
        let low = u16::from(self.read_cycle(bus, pointer));
        // NMOS 6502 indirect JMP wraps within the pointer's page.
        // Reference: Visual6502, https://www.nesdev.org/wiki/Visual6502wiki/6502_Indirect_JMP_bug
        let high_address = (pointer & 0xff00) | (pointer.wrapping_add(1) & 0x00ff);
        let high = u16::from(self.read_cycle(bus, high_address));
        self.pc = low | (high << 8);
    }

    fn software_interrupt<B: Bus>(&mut self, bus: &mut B) {
        self.read_cycle(bus, self.pc);
        self.pc = self.pc.wrapping_add(1);
        self.push(bus, (self.pc >> 8) as u8);
        self.push(bus, self.pc as u8);
        let pushed_status = self.status | FLAG_BREAK | FLAG_UNUSED;
        self.push(bus, pushed_status);
        self.set_flag(FLAG_INTERRUPT_DISABLE, true);
        let low = u16::from(self.read_cycle(bus, 0xfffe));
        let high = u16::from(self.read_cycle(bus, 0xffff));
        self.pc = low | (high << 8);
    }

    fn set_flag(&mut self, flag: u8, value: bool) {
        if value {
            self.status |= flag;
        } else {
            self.status &= !flag;
        }
        self.normalize_status();
    }

    fn update_zero_and_negative(&mut self, value: u8) {
        self.set_flag(FLAG_ZERO, value == 0);
        self.set_flag(FLAG_NEGATIVE, value & FLAG_NEGATIVE != 0);
    }

    fn normalize_status(&mut self) {
        self.status = (self.status | FLAG_UNUSED) & !FLAG_BREAK;
    }
}

fn page_crossed(base: u16, effective: u16) -> bool {
    base & 0xff00 != effective & 0xff00
}

/// The result of one executed instruction.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StepResult {
    /// Bus cycles issued, including repeated reads while RDY is low.
    pub cycles: u64,
}

/// An error produced when the reference CPU encounters an unsupported opcode.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CpuError {
    InvalidOpcode { opcode: u8, address: u16 },
}

impl fmt::Display for CpuError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidOpcode { opcode, address } => {
                write!(formatter, "invalid opcode {opcode:#04x} at {address:#06x}")
            }
        }
    }
}

impl Error for CpuError {}
