use std::error::Error;
use std::fmt;

use emulatorverse_core::Bus;

/// Carry or inverted borrow.
pub const FLAG_CARRY: u8 = 0x01;
/// Zero result.
pub const FLAG_ZERO: u8 = 0x02;
/// Mask IRQs.
pub const FLAG_INTERRUPT_DISABLE: u8 = 0x04;
/// Enable decimal arithmetic.
pub const FLAG_DECIMAL: u8 = 0x08;
/// BRK/PHP marker in stacked status.
pub const FLAG_BREAK: u8 = 0x10;
/// Reserved status bit.
pub const FLAG_UNUSED: u8 = 0x20;
/// Signed arithmetic overflow.
pub const FLAG_OVERFLOW: u8 = 0x40;
/// Sign bit of the result.
pub const FLAG_NEGATIVE: u8 = 0x80;

/// The observable CPU state for the reference 6502.
///
/// Register fields are public to support debuggers and test harnesses. The
/// deterministic initial state is a convenience, not a claim about the
/// power-on values of all 6502-family chips.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cpu6502 {
    /// Accumulator.
    pub a: u8,
    /// X index register.
    pub x: u8,
    /// Y index register.
    pub y: u8,
    /// Stack offset in page one.
    pub sp: u8,
    /// Packed processor flags.
    pub status: u8,
    /// Address of the next instruction.
    pub pc: u16,
    cycles: u64,
    pending_interrupt: Option<InterruptKind>,
}

impl Default for Cpu6502 {
    fn default() -> Self {
        Self::new()
    }
}

impl Cpu6502 {
    /// Carry mask.
    pub const FLAG_CARRY: u8 = FLAG_CARRY;
    /// Zero mask.
    pub const FLAG_ZERO: u8 = FLAG_ZERO;
    /// IRQ disable mask.
    pub const FLAG_INTERRUPT_DISABLE: u8 = FLAG_INTERRUPT_DISABLE;
    /// Decimal mode mask.
    pub const FLAG_DECIMAL: u8 = FLAG_DECIMAL;
    /// Break marker mask.
    pub const FLAG_BREAK: u8 = FLAG_BREAK;
    /// Reserved bit mask.
    pub const FLAG_UNUSED: u8 = FLAG_UNUSED;
    /// Overflow mask.
    pub const FLAG_OVERFLOW: u8 = FLAG_OVERFLOW;
    /// Negative mask.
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
            pending_interrupt: None,
        }
    }

    /// Return the total number of bus cycles issued by this CPU.
    pub const fn cycles(&self) -> u64 {
        self.cycles
    }

    /// Execute one instruction and return the number of bus cycles it used.
    pub fn step<B: Bus>(&mut self, bus: &mut B) -> Result<StepResult, CpuError> {
        let starting_cycles = self.cycles;
        if let Some(interrupt) = self.pending_interrupt.take() {
            self.enter_interrupt(bus, interrupt);
            self.normalize_status();
            return Ok(StepResult {
                cycles: self.cycles - starting_cycles,
            });
        }

        let opcode_address = self.pc;
        let opcode = self.fetch_byte(bus);

        match opcode {
            // LDA
            0xa9 => {
                let value = self.fetch_byte_final(bus);
                self.load_accumulator(value);
            }
            0xa5 => {
                let address = u16::from(self.fetch_byte(bus));
                let value = self.read_final(bus, address);
                self.load_accumulator(value);
            }
            0xb5 => {
                let base = self.fetch_byte(bus);
                self.read_cycle(bus, u16::from(base));
                let address = u16::from(base.wrapping_add(self.x));
                let value = self.read_final(bus, address);
                self.load_accumulator(value);
            }
            0xad => {
                let address = self.fetch_address(bus);
                let value = self.read_final(bus, address);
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
                let base = self.fetch_byte(bus);
                self.read_cycle(bus, u16::from(base));
                let pointer = base.wrapping_add(self.x);
                let address = self.read_zero_page_pointer(bus, pointer);
                let value = self.read_final(bus, address);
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
                self.write_final(bus, address, self.a);
            }
            0x95 => {
                let base = self.fetch_byte(bus);
                self.read_cycle(bus, u16::from(base));
                let address = u16::from(base.wrapping_add(self.x));
                self.write_final(bus, address, self.a);
            }
            0x8d => {
                let address = self.fetch_address(bus);
                self.write_final(bus, address, self.a);
            }
            0x9d => {
                let address = self.fetch_address(bus);
                let effective = address.wrapping_add(u16::from(self.x));
                self.dummy_indexed_read(bus, address, effective);
                self.write_final(bus, effective, self.a);
            }
            0x99 => {
                let address = self.fetch_address(bus);
                let effective = address.wrapping_add(u16::from(self.y));
                self.dummy_indexed_read(bus, address, effective);
                self.write_final(bus, effective, self.a);
            }
            0x81 => {
                let base = self.fetch_byte(bus);
                self.read_cycle(bus, u16::from(base));
                let pointer = base.wrapping_add(self.x);
                let address = self.read_zero_page_pointer(bus, pointer);
                self.write_final(bus, address, self.a);
            }
            0x91 => {
                let pointer = self.fetch_byte(bus);
                let base = self.read_zero_page_pointer(bus, pointer);
                let effective = base.wrapping_add(u16::from(self.y));
                self.dummy_indexed_read(bus, base, effective);
                self.write_final(bus, effective, self.a);
            }

            // ADC
            0x69 => {
                let value = self.fetch_byte_final(bus);
                self.add_with_carry(value);
            }
            0x65 => {
                let address = u16::from(self.fetch_byte(bus));
                let value = self.read_final(bus, address);
                self.add_with_carry(value);
            }
            0x75 => {
                let base = self.fetch_byte(bus);
                self.read_cycle(bus, u16::from(base));
                let address = u16::from(base.wrapping_add(self.x));
                let value = self.read_final(bus, address);
                self.add_with_carry(value);
            }
            0x6d => {
                let address = self.fetch_address(bus);
                let value = self.read_final(bus, address);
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
                let base = self.fetch_byte(bus);
                self.read_cycle(bus, u16::from(base));
                let pointer = base.wrapping_add(self.x);
                let address = self.read_zero_page_pointer(bus, pointer);
                let value = self.read_final(bus, address);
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
                self.poll_interrupts(bus);
                self.read_cycle(bus, self.pc);
                self.push(bus, self.a);
            }
            0x68 => {
                self.read_cycle(bus, self.pc);
                self.read_cycle(bus, 0x0100 | u16::from(self.sp));
                self.poll_interrupts(bus);
                self.a = self.pop(bus);
                self.update_zero_and_negative(self.a);
            }

            // JMP
            0x4c => self.pc = self.fetch_address_final(bus),
            0x6c => self.jump_indirect(bus),

            // BRK
            0x00 => self.software_interrupt(bus),

            _ => {
                if !self.execute_additional(bus, opcode) {
                    return Err(CpuError::InvalidOpcode {
                        opcode,
                        address: opcode_address,
                    });
                }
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

    fn fetch_byte_final<B: Bus>(&mut self, bus: &mut B) -> u8 {
        self.poll_interrupts(bus);
        self.fetch_byte(bus)
    }

    fn fetch_address<B: Bus>(&mut self, bus: &mut B) -> u16 {
        let low = u16::from(self.fetch_byte(bus));
        let high = u16::from(self.fetch_byte(bus));
        low | (high << 8)
    }

    fn fetch_address_final<B: Bus>(&mut self, bus: &mut B) -> u16 {
        let low = u16::from(self.fetch_byte(bus));
        let high = u16::from(self.fetch_byte_final(bus));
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

    fn read_final<B: Bus>(&mut self, bus: &mut B, address: u16) -> u8 {
        self.poll_interrupts(bus);
        self.read_cycle(bus, address)
    }

    fn write_final<B: Bus>(&mut self, bus: &mut B, address: u16, value: u8) {
        self.poll_interrupts(bus);
        self.write_cycle(bus, address, value);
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
        self.read_final(bus, effective)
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

        if self.status & FLAG_DECIMAL != 0 {
            // NMOS 6502 N/V reflect the intermediate ALU result after
            // low-digit correction; Z reflects the unadjusted binary result.
            // Reference: Visual6502 decimal-mode notes,
            // https://www.nesdev.org/wiki/Visual6502wiki/6502DecimalMode
            let mut low = u16::from(self.a & 0x0f) + u16::from(value & 0x0f) + carry_in;
            let mut high = u16::from(self.a >> 4) + u16::from(value >> 4);
            if low > 9 {
                low += 6;
                high += 1;
            }
            let intermediate = ((high << 4) as u8) | ((low as u8) & 0x0f);
            let overflow = (!(self.a ^ value) & (self.a ^ intermediate) & FLAG_NEGATIVE) != 0;
            self.set_flag(FLAG_OVERFLOW, overflow);
            self.set_flag(FLAG_NEGATIVE, intermediate & FLAG_NEGATIVE != 0);
            self.set_flag(FLAG_ZERO, binary_result == 0);
            if high > 9 {
                high += 6;
            }
            self.set_flag(FLAG_CARRY, high > 0x0f);
            self.a = ((high << 4) as u8) | ((low as u8) & 0x0f);
        } else {
            let overflow = (!(self.a ^ value) & (self.a ^ binary_result) & FLAG_NEGATIVE) != 0;
            self.set_flag(FLAG_CARRY, binary_sum > 0xff);
            self.set_flag(FLAG_OVERFLOW, overflow);
            self.update_zero_and_negative(binary_result);
            self.a = binary_result;
        }
    }

    fn increment_memory<B: Bus>(&mut self, bus: &mut B, address: u16) {
        let value = self.read_cycle(bus, address);
        self.poll_interrupts(bus);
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
        let high = self.fetch_byte_final(bus);
        self.pc = u16::from(low) | (u16::from(high) << 8);
    }

    fn return_from_subroutine<B: Bus>(&mut self, bus: &mut B) {
        self.read_cycle(bus, self.pc);
        self.read_cycle(bus, 0x0100 | u16::from(self.sp));
        let low = u16::from(self.pop(bus));
        let high = u16::from(self.pop(bus));
        let return_address = low | (high << 8);
        self.read_final(bus, return_address);
        self.pc = return_address.wrapping_add(1);
    }

    fn branch_if_not_equal<B: Bus>(&mut self, bus: &mut B) {
        if self.status & FLAG_ZERO != 0 {
            self.poll_interrupts(bus);
            self.fetch_byte(bus);
            return;
        }

        let offset = self.fetch_byte(bus) as i8;
        let old_pc = self.pc;
        let target = old_pc.wrapping_add_signed(i16::from(offset));
        if page_crossed(old_pc, target) {
            self.read_cycle(bus, old_pc);
            let wrong_page = (old_pc & 0xff00) | (target & 0x00ff);
            self.poll_interrupts(bus);
            self.read_cycle(bus, wrong_page);
        } else {
            self.poll_interrupts(bus);
            self.read_cycle(bus, old_pc);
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
        let high = u16::from(self.read_final(bus, high_address));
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
        let high = u16::from(self.read_final(bus, 0xffff));
        self.pc = low | (high << 8);
    }

    fn poll_interrupts<B: Bus>(&mut self, bus: &mut B) {
        if bus.nmi_pending() {
            self.pending_interrupt = Some(InterruptKind::Nmi);
        } else if self.pending_interrupt.is_none()
            && self.status & FLAG_INTERRUPT_DISABLE == 0
            && bus.irq_asserted()
        {
            self.pending_interrupt = Some(InterruptKind::Irq);
        }
    }

    fn enter_interrupt<B: Bus>(&mut self, bus: &mut B, interrupt: InterruptKind) {
        self.read_cycle(bus, self.pc);
        self.read_cycle(bus, self.pc);
        self.push(bus, (self.pc >> 8) as u8);
        self.push(bus, self.pc as u8);
        self.push(bus, (self.status | FLAG_UNUSED) & !FLAG_BREAK);
        self.set_flag(FLAG_INTERRUPT_DISABLE, true);
        let vector = match interrupt {
            InterruptKind::Nmi => 0xfffa,
            InterruptKind::Irq => 0xfffe,
        };
        let low = u16::from(self.read_cycle(bus, vector));
        let high = u16::from(self.read_cycle(bus, vector + 1));
        self.pc = low | (high << 8);
    }

    fn execute_additional<B: Bus>(&mut self, bus: &mut B, opcode: u8) -> bool {
        use AddressingMode::*;
        use Instruction::*;

        let (instruction, mode) = match opcode {
            // ORA
            0x01 => (Ora, IndexedIndirect),
            0x05 => (Ora, ZeroPage),
            0x09 => (Ora, Immediate),
            0x0d => (Ora, Absolute),
            0x11 => (Ora, IndirectIndexed),
            0x15 => (Ora, ZeroPageX),
            0x19 => (Ora, AbsoluteY),
            0x1d => (Ora, AbsoluteX),
            // ASL
            0x06 => (Asl, ZeroPage),
            0x0a => (Asl, Accumulator),
            0x0e => (Asl, Absolute),
            0x16 => (Asl, ZeroPageX),
            0x1e => (Asl, AbsoluteX),
            // AND
            0x21 => (And, IndexedIndirect),
            0x25 => (And, ZeroPage),
            0x29 => (And, Immediate),
            0x2d => (And, Absolute),
            0x31 => (And, IndirectIndexed),
            0x35 => (And, ZeroPageX),
            0x39 => (And, AbsoluteY),
            0x3d => (And, AbsoluteX),
            // BIT
            0x24 => (Bit, ZeroPage),
            0x2c => (Bit, Absolute),
            // ROL
            0x26 => (Rol, ZeroPage),
            0x2a => (Rol, Accumulator),
            0x2e => (Rol, Absolute),
            0x36 => (Rol, ZeroPageX),
            0x3e => (Rol, AbsoluteX),
            // Branches
            0x10 => (Bpl, Relative),
            0x30 => (Bmi, Relative),
            0x50 => (Bvc, Relative),
            0x70 => (Bvs, Relative),
            0x90 => (Bcc, Relative),
            0xb0 => (Bcs, Relative),
            0xf0 => (Beq, Relative),
            // EOR
            0x41 => (Eor, IndexedIndirect),
            0x45 => (Eor, ZeroPage),
            0x49 => (Eor, Immediate),
            0x4d => (Eor, Absolute),
            0x51 => (Eor, IndirectIndexed),
            0x55 => (Eor, ZeroPageX),
            0x59 => (Eor, AbsoluteY),
            0x5d => (Eor, AbsoluteX),
            // LSR
            0x46 => (Lsr, ZeroPage),
            0x4a => (Lsr, Accumulator),
            0x4e => (Lsr, Absolute),
            0x56 => (Lsr, ZeroPageX),
            0x5e => (Lsr, AbsoluteX),
            // ROR
            0x66 => (Ror, ZeroPage),
            0x6a => (Ror, Accumulator),
            0x6e => (Ror, Absolute),
            0x76 => (Ror, ZeroPageX),
            0x7e => (Ror, AbsoluteX),
            // STY
            0x84 => (Sty, ZeroPage),
            0x8c => (Sty, Absolute),
            0x94 => (Sty, ZeroPageX),
            // STX
            0x86 => (Stx, ZeroPage),
            0x8e => (Stx, Absolute),
            0x96 => (Stx, ZeroPageY),
            // Transfers and flag instructions
            0x88 => (Dey, Implied),
            0x8a => (Txa, Implied),
            0x98 => (Tya, Implied),
            0x9a => (Txs, Implied),
            0xa8 => (Tay, Implied),
            0xaa => (Tax, Implied),
            0xb8 => (Clv, Implied),
            0xba => (Tsx, Implied),
            0xc8 => (Iny, Implied),
            0xca => (Dex, Implied),
            0xd8 => (Cld, Implied),
            0xe8 => (Inx, Implied),
            0xf8 => (Sed, Implied),
            // LDY
            0xa0 => (Ldy, Immediate),
            0xa4 => (Ldy, ZeroPage),
            0xac => (Ldy, Absolute),
            0xb4 => (Ldy, ZeroPageX),
            0xbc => (Ldy, AbsoluteX),
            // LDX
            0xa2 => (Ldx, Immediate),
            0xa6 => (Ldx, ZeroPage),
            0xae => (Ldx, Absolute),
            0xb6 => (Ldx, ZeroPageY),
            0xbe => (Ldx, AbsoluteY),
            // CMP
            0xc1 => (Cmp, IndexedIndirect),
            0xc5 => (Cmp, ZeroPage),
            0xc9 => (Cmp, Immediate),
            0xcd => (Cmp, Absolute),
            0xd1 => (Cmp, IndirectIndexed),
            0xd5 => (Cmp, ZeroPageX),
            0xd9 => (Cmp, AbsoluteY),
            0xdd => (Cmp, AbsoluteX),
            // DEC
            0xc6 => (Dec, ZeroPage),
            0xce => (Dec, Absolute),
            0xd6 => (Dec, ZeroPageX),
            0xde => (Dec, AbsoluteX),
            // CPY
            0xc0 => (Cpy, Immediate),
            0xc4 => (Cpy, ZeroPage),
            0xcc => (Cpy, Absolute),
            // CPX
            0xe0 => (Cpx, Immediate),
            0xe4 => (Cpx, ZeroPage),
            0xec => (Cpx, Absolute),
            // SBC
            0xe1 => (Sbc, IndexedIndirect),
            0xe5 => (Sbc, ZeroPage),
            0xe9 => (Sbc, Immediate),
            0xed => (Sbc, Absolute),
            0xf1 => (Sbc, IndirectIndexed),
            0xf5 => (Sbc, ZeroPageX),
            0xf9 => (Sbc, AbsoluteY),
            0xfd => (Sbc, AbsoluteX),
            // NOP
            0xea => (Nop, Implied),
            // Stack and interrupt return
            0x08 => (Php, Implied),
            0x28 => (Plp, Implied),
            0x40 => (Rti, Implied),
            // Flag operations
            0x18 => (Clc, Implied),
            0x38 => (Sec, Implied),
            0x58 => (Cli, Implied),
            0x78 => (Sei, Implied),
            // Increment / decrement registers
            _ => return false,
        };

        match instruction {
            Ora | And | Eor => {
                let value = self.read_operand(bus, mode);
                self.a = match instruction {
                    Ora => self.a | value,
                    And => self.a & value,
                    Eor => self.a ^ value,
                    _ => unreachable!(),
                };
                self.update_zero_and_negative(self.a);
            }
            Asl | Lsr | Rol | Ror => self.shift(bus, mode, instruction),
            Bit => {
                let value = self.read_operand(bus, mode);
                self.set_flag(FLAG_ZERO, self.a & value == 0);
                self.set_flag(FLAG_NEGATIVE, value & FLAG_NEGATIVE != 0);
                self.set_flag(FLAG_OVERFLOW, value & FLAG_OVERFLOW != 0);
            }
            Bpl | Bmi | Bvc | Bvs | Bcc | Bcs | Beq => {
                self.branch(bus, instruction);
            }
            Sty | Stx => {
                let address = self.store_address(bus, mode);
                let value = if instruction == Sty { self.y } else { self.x };
                self.write_final(bus, address, value);
            }
            Dey | Txa | Tya | Txs | Tay | Tax | Clv | Tsx | Iny | Dex | Cld | Inx | Sed | Nop
            | Php | Plp | Rti | Clc | Sec | Cli | Sei => {
                self.execute_implied(bus, instruction);
            }
            Ldy | Ldx => {
                let value = self.read_operand(bus, mode);
                if instruction == Ldy {
                    self.y = value;
                } else {
                    self.x = value;
                }
                self.update_zero_and_negative(value);
            }
            Cmp | Cpx | Cpy => {
                let value = self.read_operand(bus, mode);
                let register = match instruction {
                    Cmp => self.a,
                    Cpx => self.x,
                    Cpy => self.y,
                    _ => unreachable!(),
                };
                self.compare(register, value);
            }
            Dec => self.modify_memory(bus, mode, Instruction::Dec),
            Sbc => {
                let value = self.read_operand(bus, mode);
                self.subtract_with_carry(value);
            }
        }

        true
    }

    fn read_operand<B: Bus>(&mut self, bus: &mut B, mode: AddressingMode) -> u8 {
        use AddressingMode::*;

        match mode {
            Immediate => self.fetch_byte_final(bus),
            ZeroPage => {
                let address = u16::from(self.fetch_byte(bus));
                self.read_final(bus, address)
            }
            ZeroPageX | ZeroPageY => {
                let base = self.fetch_byte(bus);
                self.read_cycle(bus, u16::from(base));
                let index = if mode == ZeroPageX { self.x } else { self.y };
                self.read_final(bus, u16::from(base.wrapping_add(index)))
            }
            Absolute => {
                let address = self.fetch_address(bus);
                self.read_final(bus, address)
            }
            AbsoluteX | AbsoluteY => {
                let base = self.fetch_address(bus);
                let index = if mode == AbsoluteX { self.x } else { self.y };
                let effective = base.wrapping_add(u16::from(index));
                self.read_indexed_value(bus, base, effective)
            }
            IndexedIndirect => {
                let base = self.fetch_byte(bus);
                self.read_cycle(bus, u16::from(base));
                let pointer = base.wrapping_add(self.x);
                let address = self.read_zero_page_pointer(bus, pointer);
                self.read_final(bus, address)
            }
            IndirectIndexed => {
                let pointer = self.fetch_byte(bus);
                let base = self.read_zero_page_pointer(bus, pointer);
                let effective = base.wrapping_add(u16::from(self.y));
                self.read_indexed_value(bus, base, effective)
            }
            Accumulator | Implied | Relative => unreachable!(),
        }
    }

    fn store_address<B: Bus>(&mut self, bus: &mut B, mode: AddressingMode) -> u16 {
        use AddressingMode::*;

        match mode {
            ZeroPage => u16::from(self.fetch_byte(bus)),
            ZeroPageX | ZeroPageY => {
                let base = self.fetch_byte(bus);
                self.read_cycle(bus, u16::from(base));
                let index = if mode == ZeroPageX { self.x } else { self.y };
                u16::from(base.wrapping_add(index))
            }
            Absolute => self.fetch_address(bus),
            AbsoluteX | AbsoluteY => {
                let base = self.fetch_address(bus);
                let index = if mode == AbsoluteX { self.x } else { self.y };
                let effective = base.wrapping_add(u16::from(index));
                self.dummy_indexed_read(bus, base, effective);
                effective
            }
            IndexedIndirect => {
                let base = self.fetch_byte(bus);
                self.read_cycle(bus, u16::from(base));
                let pointer = base.wrapping_add(self.x);
                self.read_zero_page_pointer(bus, pointer)
            }
            IndirectIndexed => {
                let pointer = self.fetch_byte(bus);
                let base = self.read_zero_page_pointer(bus, pointer);
                let effective = base.wrapping_add(u16::from(self.y));
                self.dummy_indexed_read(bus, base, effective);
                effective
            }
            Immediate | Accumulator | Implied | Relative => unreachable!(),
        }
    }

    fn modify_memory<B: Bus>(
        &mut self,
        bus: &mut B,
        mode: AddressingMode,
        instruction: Instruction,
    ) {
        use AddressingMode::*;

        let address = match mode {
            ZeroPage => u16::from(self.fetch_byte(bus)),
            ZeroPageX => {
                let base = self.fetch_byte(bus);
                self.read_cycle(bus, u16::from(base));
                u16::from(base.wrapping_add(self.x))
            }
            Absolute => self.fetch_address(bus),
            AbsoluteX => {
                let base = self.fetch_address(bus);
                let effective = base.wrapping_add(u16::from(self.x));
                self.dummy_indexed_read(bus, base, effective);
                effective
            }
            _ => unreachable!(),
        };
        let value = self.read_cycle(bus, address);
        self.write_cycle(bus, address, value);
        let result = match instruction {
            Instruction::Dec => value.wrapping_sub(1),
            _ => unreachable!(),
        };
        self.write_cycle(bus, address, result);
        self.update_zero_and_negative(result);
    }

    fn shift<B: Bus>(&mut self, bus: &mut B, mode: AddressingMode, instruction: Instruction) {
        use AddressingMode::*;
        if mode == Accumulator {
            self.poll_interrupts(bus);
            self.read_cycle(bus, self.pc);
            self.a = self.shift_value(self.a, instruction);
            return;
        }

        let address = match mode {
            ZeroPage => u16::from(self.fetch_byte(bus)),
            ZeroPageX => {
                let base = self.fetch_byte(bus);
                self.read_cycle(bus, u16::from(base));
                u16::from(base.wrapping_add(self.x))
            }
            Absolute => self.fetch_address(bus),
            AbsoluteX => {
                let base = self.fetch_address(bus);
                let effective = base.wrapping_add(u16::from(self.x));
                self.dummy_indexed_read(bus, base, effective);
                effective
            }
            _ => unreachable!(),
        };
        let value = self.read_cycle(bus, address);
        self.poll_interrupts(bus);
        self.write_cycle(bus, address, value);
        let result = self.shift_value(value, instruction);
        self.write_cycle(bus, address, result);
    }

    fn shift_value(&mut self, value: u8, instruction: Instruction) -> u8 {
        use Instruction::*;

        let carry_in = u8::from(self.status & FLAG_CARRY != 0);
        let result = match instruction {
            Asl => {
                self.set_flag(FLAG_CARRY, value & FLAG_NEGATIVE != 0);
                value.wrapping_shl(1)
            }
            Lsr => {
                self.set_flag(FLAG_CARRY, value & FLAG_CARRY != 0);
                value >> 1
            }
            Rol => {
                self.set_flag(FLAG_CARRY, value & FLAG_NEGATIVE != 0);
                value.wrapping_shl(1) | carry_in
            }
            Ror => {
                self.set_flag(FLAG_CARRY, value & FLAG_CARRY != 0);
                (value >> 1) | (carry_in << 7)
            }
            _ => unreachable!(),
        };
        self.update_zero_and_negative(result);
        result
    }

    fn branch<B: Bus>(&mut self, bus: &mut B, instruction: Instruction) {
        use Instruction::*;

        let branch_taken = match instruction {
            Bpl => self.status & FLAG_NEGATIVE == 0,
            Bmi => self.status & FLAG_NEGATIVE != 0,
            Bvc => self.status & FLAG_OVERFLOW == 0,
            Bvs => self.status & FLAG_OVERFLOW != 0,
            Bcc => self.status & FLAG_CARRY == 0,
            Bcs => self.status & FLAG_CARRY != 0,
            Beq => self.status & FLAG_ZERO != 0,
            _ => unreachable!(),
        };
        if !branch_taken {
            self.poll_interrupts(bus);
        }
        let offset = self.fetch_byte(bus) as i8;
        if !branch_taken {
            return;
        }

        let old_pc = self.pc;
        let target = old_pc.wrapping_add_signed(i16::from(offset));
        if page_crossed(old_pc, target) {
            self.read_cycle(bus, old_pc);
            let wrong_page = (old_pc & 0xff00) | (target & 0x00ff);
            self.poll_interrupts(bus);
            self.read_cycle(bus, wrong_page);
        } else {
            self.poll_interrupts(bus);
            self.read_cycle(bus, old_pc);
        }
        self.pc = target;
    }

    fn execute_implied<B: Bus>(&mut self, bus: &mut B, instruction: Instruction) {
        use Instruction::*;

        if matches!(instruction, Plp | Rti) {
            self.read_cycle(bus, self.pc);
            self.read_cycle(bus, 0x0100 | u16::from(self.sp));
            if instruction == Plp {
                self.poll_interrupts(bus);
                self.status = self.pop(bus);
                self.normalize_status();
                return;
            }
            self.status = self.pop(bus);
            self.normalize_status();
            let low = u16::from(self.pop(bus));
            self.poll_interrupts(bus);
            let high = u16::from(self.pop(bus));
            self.pc = low | (high << 8);
            return;
        }

        self.poll_interrupts(bus);
        self.read_cycle(bus, self.pc);
        match instruction {
            Dey => self.y = self.y.wrapping_sub(1),
            Txa => self.a = self.x,
            Tya => self.a = self.y,
            Txs => self.sp = self.x,
            Tay => self.y = self.a,
            Tax => self.x = self.a,
            Clv => self.set_flag(FLAG_OVERFLOW, false),
            Tsx => self.x = self.sp,
            Iny => self.y = self.y.wrapping_add(1),
            Dex => self.x = self.x.wrapping_sub(1),
            Cld => self.set_flag(FLAG_DECIMAL, false),
            Inx => self.x = self.x.wrapping_add(1),
            Sed => self.set_flag(FLAG_DECIMAL, true),
            Nop => {}
            Php => self.push(bus, self.status | FLAG_BREAK | FLAG_UNUSED),
            Clc => self.set_flag(FLAG_CARRY, false),
            Sec => self.set_flag(FLAG_CARRY, true),
            Cli => self.set_flag(FLAG_INTERRUPT_DISABLE, false),
            Sei => self.set_flag(FLAG_INTERRUPT_DISABLE, true),
            _ => unreachable!(),
        }
        if matches!(
            instruction,
            Txa | Tya | Tay | Tax | Tsx | Iny | Dex | Inx | Dey
        ) {
            let value = match instruction {
                Txa | Tya => self.a,
                Tay | Iny | Dey => self.y,
                Tax | Tsx | Dex | Inx => self.x,
                _ => unreachable!(),
            };
            self.update_zero_and_negative(value);
        }
    }

    fn compare(&mut self, register: u8, value: u8) {
        let result = register.wrapping_sub(value);
        self.set_flag(FLAG_CARRY, register >= value);
        self.update_zero_and_negative(result);
    }

    fn subtract_with_carry(&mut self, value: u8) {
        let borrow = u8::from(self.status & FLAG_CARRY == 0);
        let difference = i16::from(self.a) - i16::from(value) - i16::from(borrow);
        let binary_result = difference as u8;
        let overflow = ((self.a ^ binary_result) & (self.a ^ value) & FLAG_NEGATIVE) != 0;
        self.set_flag(FLAG_CARRY, difference >= 0);
        self.set_flag(FLAG_OVERFLOW, overflow);
        self.update_zero_and_negative(binary_result);

        if self.status & FLAG_DECIMAL != 0 {
            // NMOS 6502 N, Z, and V reflect the binary ALU result while the
            // accumulator receives decimal correction.
            // Reference: Visual6502 decimal-mode notes,
            // https://www.nesdev.org/wiki/Visual6502wiki/6502DecimalMode
            let mut low = i16::from(self.a & 0x0f) - i16::from(value & 0x0f) - i16::from(borrow);
            let mut high = i16::from(self.a >> 4) - i16::from(value >> 4);
            if low < 0 {
                low -= 6;
                high -= 1;
            }
            if high < 0 {
                high -= 6;
            }
            self.a = ((high as u8) << 4) | ((low as u8) & 0x0f);
        } else {
            self.a = binary_result;
        }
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum AddressingMode {
    Immediate,
    ZeroPage,
    ZeroPageX,
    ZeroPageY,
    Absolute,
    AbsoluteX,
    AbsoluteY,
    IndexedIndirect,
    IndirectIndexed,
    Accumulator,
    Implied,
    Relative,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Instruction {
    Ora,
    And,
    Eor,
    Asl,
    Lsr,
    Rol,
    Ror,
    Bit,
    Bpl,
    Bmi,
    Bvc,
    Bvs,
    Bcc,
    Bcs,
    Beq,
    Sty,
    Stx,
    Dey,
    Txa,
    Tya,
    Txs,
    Tay,
    Tax,
    Clv,
    Tsx,
    Iny,
    Dex,
    Cld,
    Inx,
    Sed,
    Ldy,
    Ldx,
    Cmp,
    Dec,
    Cpy,
    Cpx,
    Sbc,
    Nop,
    Php,
    Plp,
    Rti,
    Clc,
    Sec,
    Cli,
    Sei,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum InterruptKind {
    Nmi,
    Irq,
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
    /// The interpreter has no implementation for this instruction.
    InvalidOpcode {
        /// Byte fetched from the instruction stream.
        opcode: u8,
        /// Address of the opcode fetch.
        address: u16,
    },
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
