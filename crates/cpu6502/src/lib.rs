#![doc = include_str!("../README.md")]

use emulatorverse_core::Bus;

/// Arithmetic carry or inverted borrow.
pub const FLAG_CARRY: u8 = 0x01;
/// Zero result.
pub const FLAG_ZERO: u8 = 0x02;
/// Mask level-triggered IRQs.
pub const FLAG_INTERRUPT_DISABLE: u8 = 0x04;
/// Decimal arithmetic mode, ignored by the 2A03 ALU.
pub const FLAG_DECIMAL: u8 = 0x08;
/// Marker in status bytes pushed by BRK or PHP.
pub const FLAG_BREAK: u8 = 0x10;
/// Reserved status bit, normally set.
pub const FLAG_UNUSED: u8 = 0x20;
/// Signed arithmetic overflow.
pub const FLAG_OVERFLOW: u8 = 0x40;
/// High bit of the most recent flag-setting result.
pub const FLAG_NEGATIVE: u8 = 0x80;

/// Timing for one completed instruction or interrupt.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StepResult {
    /// Bus cycles including stalled reads.
    pub cycles: u64,
}

/// An instruction that the current dispatch tables cannot execute.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CpuError {
    /// The fetched opcode byte has no enabled implementation.
    UnsupportedOpcode(u8),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum GeneratedOperation {
    Anc,
    Alr,
    Arr,
    Axs,
    Shx,
    Shy,
    Lax,
    Sax,
    Discard,
    Slo,
    Rla,
    Sre,
    Rra,
    Isc,
    Dcp,
    LoadAccumulator,
    LoadX,
    LoadY,
    StoreAccumulator,
    StoreX,
    StoreY,
    OrAccumulator,
    AndAccumulator,
    XorAccumulator,
    AddWithCarry,
    SubtractWithCarry,
    CompareAccumulator,
    CompareX,
    CompareY,
    BitTest,
    ArithmeticShiftLeft,
    LogicalShiftRight,
    RotateLeft,
    RotateRight,
    Increment,
    Decrement,
    BranchIfNegativeSet,
    BranchIfOverflowClear,
    BranchIfOverflowSet,
    BranchIfCarryClear,
    BranchIfCarrySet,
    BranchIfZeroSet,
    BranchIfZeroClear,
    BranchIfNegativeClear,
    JumpAbsolute,
    JumpSubroutine,
    ReturnFromSubroutine,
    ReturnFromInterrupt,
    SoftwareInterrupt,
    PushAccumulator,
    PullAccumulator,
    PushStatus,
    PullStatus,
    TransferAToX,
    TransferAToY,
    TransferXToA,
    TransferYToA,
    TransferXToStack,
    TransferStackToX,
    IncrementX,
    DecrementX,
    IncrementY,
    DecrementY,
    ClearCarry,
    SetCarry,
    ClearInterruptDisable,
    SetInterruptDisable,
    ClearOverflow,
    ClearDecimal,
    SetDecimal,
    Nop,
    JumpIndirectNmos,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum GeneratedAddressingMode {
    Implied,
    Accumulator,
    Immediate,
    ZeroPage,
    ZeroPageX,
    ZeroPageY,
    Absolute,
    AbsoluteX,
    AbsoluteY,
    IndexedIndirect,
    IndirectIndexed,
    Relative,
    Pointer,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(dead_code)]
enum GeneratedCycleProfile {
    Standard,
    PageCrossPenalty,
    AlwaysDummy,
    ReadModifyWrite,
    IndexingDummyThenOldAndNewWrite,
    AbsoluteIndexedDummyThenOldAndNewWrite,
    Branch,
    Named,
}

/// Supported 6502-family execution profiles.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CpuVariant {
    /// NMOS 6502 with decimal arithmetic.
    #[default]
    Mos6502,
    /// NES CPU with binary arithmetic regardless of the decimal flag.
    Ricoh2A03,
    /// 13-bit external address bus and no IRQ or NMI pins.
    Mos6507,
    /// 6502 execution with a machine-mapped I/O port.
    Mos6510,
}

/// CPU state configured for a selected 6502-family variant.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GeneratedCpu {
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
    /// Logical address of the next instruction.
    pub pc: u16,
    cycles: u64,
    pending_interrupt: Option<InterruptKind>,
    variant: CpuVariant,
    undocumented_opcodes: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum InterruptKind {
    Irq,
    Nmi,
}

impl emulatorverse_core::Processor for GeneratedCpu {
    type Error = CpuError;

    fn step<B: Bus>(&mut self, bus: &mut B) -> Result<u64, CpuError> {
        GeneratedCpu::step(self, bus).map(|result| result.cycles)
    }
}

impl Default for GeneratedCpu {
    fn default() -> Self {
        Self::new()
    }
}

impl GeneratedCpu {
    /// Initialize a freshly constructed CPU from the mapped reset vector.
    /// The reader sees physical addresses (e.g. `$1FFC` on the 6507).
    /// Like the machine examples, this starts at the first instruction;
    /// it does not simulate reset cycles or reset a running machine.
    pub fn with_reset_vector(mut self, mut read: impl FnMut(u16) -> u8) -> Self {
        self.pc = u16::from_le_bytes([
            read(self.bus_address(0xfffc)),
            read(self.bus_address(0xfffd)),
        ]);
        self.status |= FLAG_INTERRUPT_DISABLE;
        self
    }

    /// Construct a documented-opcode MOS 6502 at PC zero.
    pub fn new() -> Self {
        Self::with_variant(CpuVariant::Mos6502)
    }

    /// Select a chip profile with undocumented opcodes disabled.
    pub fn with_variant(variant: CpuVariant) -> Self {
        Self::with_variant_and_undocumented(variant, false)
    }

    /// Select a chip profile and optionally enable the extra opcode table.
    pub fn with_variant_and_undocumented(variant: CpuVariant, undocumented_opcodes: bool) -> Self {
        Self {
            a: 0,
            x: 0,
            y: 0,
            sp: 0xfd,
            status: FLAG_UNUSED,
            pc: 0,
            cycles: 0,
            pending_interrupt: None,
            variant,
            undocumented_opcodes,
        }
    }

    /// Execute one instruction or pending interrupt. An unsupported opcode
    /// returns an error after the opcode fetch has advanced the PC.
    pub fn step<B: Bus>(&mut self, bus: &mut B) -> Result<StepResult, CpuError> {
        let starting_cycles = self.cycles;
        if let Some(interrupt) = self.pending_interrupt.take() {
            let pin = match interrupt {
                InterruptKind::Nmi => "nmi_pin",
                InterruptKind::Irq => "irq_pin",
            };
            if self.variant_feature(pin) != Some("false") {
                self.enter_interrupt(bus, interrupt);
                return Ok(StepResult {
                    cycles: self.cycles - starting_cycles,
                });
            }
        }
        let opcode = self.fetch_byte(bus);
        match self.execute_generated(bus, opcode) {
            Err(CpuError::UnsupportedOpcode(_)) if self.undocumented_opcodes => {
                self.execute_generated_with_undocumented(bus, opcode)?;
            }
            result => result?,
        }
        self.normalize_status();
        Ok(StepResult {
            cycles: self.cycles - starting_cycles,
        })
    }

    fn bus_address(&self, address: u16) -> u16 {
        match self
            .variant_feature("address_bits")
            .and_then(|value| value.parse::<u8>().ok())
        {
            Some(bits @ 1..=15) => address & ((1u16 << bits) - 1),
            _ => address,
        }
    }

    fn variant_name(&self) -> &'static str {
        match self.variant {
            CpuVariant::Mos6502 => "6502",
            CpuVariant::Ricoh2A03 => "2a03",
            CpuVariant::Mos6507 => "6507",
            CpuVariant::Mos6510 => "6510",
        }
    }

    fn variant_feature(&self, feature: &str) -> Option<&'static str> {
        generated_variant_feature(self.variant_name(), feature)
    }

    fn read_cycle<B: Bus>(&mut self, bus: &mut B, address: u16) -> u8 {
        loop {
            let value = bus.read(self.bus_address(address));
            self.cycles = self.cycles.saturating_add(1);
            if bus.rdy() {
                return value;
            }
        }
    }

    fn write_cycle<B: Bus>(&mut self, bus: &mut B, address: u16, value: u8) {
        bus.write(self.bus_address(address), value);
        self.cycles = self.cycles.saturating_add(1);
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

    fn read_final<B: Bus>(&mut self, bus: &mut B, address: u16) -> u8 {
        self.poll_interrupts(bus);
        self.read_cycle(bus, address)
    }

    fn write_final<B: Bus>(&mut self, bus: &mut B, address: u16, value: u8) {
        self.poll_interrupts(bus);
        self.write_cycle(bus, address, value);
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

    fn execute_generated_operation<B: Bus>(
        &mut self,
        bus: &mut B,
        operation: GeneratedOperation,
        mode: GeneratedAddressingMode,
        profile: GeneratedCycleProfile,
    ) -> Result<(), CpuError> {
        match operation {
            GeneratedOperation::Shx | GeneratedOperation::Shy => {
                let base = self.fetch_address(bus);
                let (index, source) = if operation == GeneratedOperation::Shx {
                    (self.y, self.x)
                } else {
                    (self.x, self.y)
                };
                let mut address = base.wrapping_add(u16::from(index));
                self.read_cycle(bus, (base & 0xff00) | (address & 255));
                let value = source & ((base >> 8) as u8).wrapping_add(1);
                if address & 0xff00 != base & 0xff00 {
                    address = (u16::from(value) << 8) | (address & 255);
                }
                self.write_final(bus, address, value);
            }
            GeneratedOperation::Anc
            | GeneratedOperation::Alr
            | GeneratedOperation::Arr
            | GeneratedOperation::Axs
            | GeneratedOperation::Lax
            | GeneratedOperation::Discard
            | GeneratedOperation::LoadAccumulator
            | GeneratedOperation::LoadX
            | GeneratedOperation::LoadY
            | GeneratedOperation::OrAccumulator
            | GeneratedOperation::AndAccumulator
            | GeneratedOperation::XorAccumulator
            | GeneratedOperation::AddWithCarry
            | GeneratedOperation::SubtractWithCarry
            | GeneratedOperation::CompareAccumulator
            | GeneratedOperation::CompareX
            | GeneratedOperation::CompareY
            | GeneratedOperation::BitTest => {
                let value = self.read_operand(bus, mode, profile);
                match operation {
                    GeneratedOperation::Discard => {}
                    GeneratedOperation::Anc => {
                        self.a &= value;
                        self.update_zero_and_negative(self.a);
                        self.set_flag(FLAG_CARRY, self.a & 128 != 0);
                    }
                    GeneratedOperation::Alr => {
                        self.a = self
                            .modify_value(self.a & value, GeneratedOperation::LogicalShiftRight);
                    }
                    GeneratedOperation::Arr => {
                        self.a = self.modify_value(self.a & value, GeneratedOperation::RotateRight);
                        self.set_flag(FLAG_CARRY, self.a & 64 != 0);
                        self.set_flag(FLAG_OVERFLOW, (self.a ^ (self.a << 1)) & 64 != 0);
                    }
                    GeneratedOperation::Axs => {
                        self.compare(self.a & self.x, value);
                        self.x = (self.a & self.x).wrapping_sub(value);
                    }
                    GeneratedOperation::Lax => {
                        self.a = value;
                        self.x = value;
                        self.update_zero_and_negative(value);
                    }
                    GeneratedOperation::LoadAccumulator => {
                        self.a = value;
                        self.update_zero_and_negative(value);
                    }
                    GeneratedOperation::LoadX => {
                        self.x = value;
                        self.update_zero_and_negative(value);
                    }
                    GeneratedOperation::LoadY => {
                        self.y = value;
                        self.update_zero_and_negative(value);
                    }
                    GeneratedOperation::OrAccumulator => {
                        self.a |= value;
                        self.update_zero_and_negative(self.a);
                    }
                    GeneratedOperation::AndAccumulator => {
                        self.a &= value;
                        self.update_zero_and_negative(self.a);
                    }
                    GeneratedOperation::XorAccumulator => {
                        self.a ^= value;
                        self.update_zero_and_negative(self.a);
                    }
                    GeneratedOperation::AddWithCarry => self.adc(value),
                    GeneratedOperation::SubtractWithCarry => self.sbc(value),
                    GeneratedOperation::CompareAccumulator => self.compare(self.a, value),
                    GeneratedOperation::CompareX => self.compare(self.x, value),
                    GeneratedOperation::CompareY => self.compare(self.y, value),
                    GeneratedOperation::BitTest => {
                        self.set_flag(FLAG_ZERO, self.a & value == 0);
                        self.set_flag(FLAG_NEGATIVE, value & FLAG_NEGATIVE != 0);
                        self.set_flag(FLAG_OVERFLOW, value & FLAG_OVERFLOW != 0);
                    }
                    _ => unreachable!(),
                }
            }
            GeneratedOperation::Sax
            | GeneratedOperation::StoreAccumulator
            | GeneratedOperation::StoreX
            | GeneratedOperation::StoreY => {
                let address = self.store_address(bus, mode, profile);
                let value = match operation {
                    GeneratedOperation::StoreAccumulator => self.a,
                    GeneratedOperation::Sax => self.a & self.x,
                    GeneratedOperation::StoreX => self.x,
                    _ => self.y,
                };
                self.write_final(bus, address, value);
            }
            GeneratedOperation::Slo
            | GeneratedOperation::Rla
            | GeneratedOperation::Sre
            | GeneratedOperation::Rra
            | GeneratedOperation::Isc
            | GeneratedOperation::Dcp
            | GeneratedOperation::Increment
            | GeneratedOperation::Decrement
            | GeneratedOperation::ArithmeticShiftLeft
            | GeneratedOperation::LogicalShiftRight
            | GeneratedOperation::RotateLeft
            | GeneratedOperation::RotateRight => self.modify_memory(bus, mode, operation, profile),
            GeneratedOperation::BranchIfNegativeSet
            | GeneratedOperation::BranchIfOverflowClear
            | GeneratedOperation::BranchIfOverflowSet
            | GeneratedOperation::BranchIfCarryClear
            | GeneratedOperation::BranchIfCarrySet
            | GeneratedOperation::BranchIfZeroSet
            | GeneratedOperation::BranchIfZeroClear
            | GeneratedOperation::BranchIfNegativeClear => self.branch(bus, operation),
            GeneratedOperation::PushAccumulator => {
                self.read_cycle(bus, self.pc);
                self.push(bus, self.a);
            }
            GeneratedOperation::PullAccumulator => {
                self.read_cycle(bus, self.pc);
                self.read_cycle(bus, 0x0100 | u16::from(self.sp));
                self.a = self.pop(bus);
                self.update_zero_and_negative(self.a);
            }
            GeneratedOperation::JumpIndirectNmos => {
                let pointer = self.fetch_address(bus);
                let high_address = (pointer & 0xff00) | (pointer.wrapping_add(1) & 0xff);
                let low = u16::from(self.read_cycle(bus, pointer));
                let high = u16::from(self.read_cycle(bus, high_address));
                self.pc = low | (high << 8);
            }
            _ => self.execute_control(bus, operation, mode)?,
        }
        Ok(())
    }

    fn fetch_address<B: Bus>(&mut self, bus: &mut B) -> u16 {
        let low = u16::from(self.fetch_byte(bus));
        low | (u16::from(self.fetch_byte(bus)) << 8)
    }

    fn read_operand<B: Bus>(
        &mut self,
        bus: &mut B,
        mode: GeneratedAddressingMode,
        profile: GeneratedCycleProfile,
    ) -> u8 {
        match mode {
            GeneratedAddressingMode::Immediate => self.fetch_byte_final(bus),
            GeneratedAddressingMode::ZeroPage => {
                let address = u16::from(self.fetch_byte(bus));
                self.read_final(bus, address)
            }
            GeneratedAddressingMode::ZeroPageX | GeneratedAddressingMode::ZeroPageY => {
                let base = self.fetch_byte(bus);
                self.read_cycle(bus, u16::from(base));
                let index = if mode == GeneratedAddressingMode::ZeroPageX {
                    self.x
                } else {
                    self.y
                };
                self.read_final(bus, u16::from(base.wrapping_add(index)))
            }
            GeneratedAddressingMode::Absolute => {
                let address = self.fetch_address(bus);
                self.read_final(bus, address)
            }
            GeneratedAddressingMode::AbsoluteX | GeneratedAddressingMode::AbsoluteY => {
                let base = self.fetch_address(bus);
                let index = if mode == GeneratedAddressingMode::AbsoluteX {
                    self.x
                } else {
                    self.y
                };
                let address = base.wrapping_add(u16::from(index));
                if profile == GeneratedCycleProfile::PageCrossPenalty
                    && base & 0xff00 != address & 0xff00
                {
                    self.read_cycle(bus, (base & 0xff00) | (address & 0x00ff));
                }
                self.read_final(bus, address)
            }
            GeneratedAddressingMode::IndexedIndirect => {
                let base = self.fetch_byte(bus);
                self.read_cycle(bus, u16::from(base));
                let pointer = base.wrapping_add(self.x);
                let low = u16::from(self.read_cycle(bus, u16::from(pointer)));
                let high = u16::from(self.read_cycle(bus, u16::from(pointer.wrapping_add(1))));
                self.read_final(bus, low | (high << 8))
            }
            GeneratedAddressingMode::IndirectIndexed => {
                let pointer = self.fetch_byte(bus);
                let low = u16::from(self.read_cycle(bus, u16::from(pointer)));
                let high = u16::from(self.read_cycle(bus, u16::from(pointer.wrapping_add(1))));
                let base = low | (high << 8);
                let address = base.wrapping_add(u16::from(self.y));
                if profile == GeneratedCycleProfile::PageCrossPenalty
                    && base & 0xff00 != address & 0xff00
                {
                    self.read_cycle(bus, (base & 0xff00) | (address & 0x00ff));
                }
                self.read_final(bus, address)
            }
            _ => unreachable!("invalid read addressing mode"),
        }
    }

    fn store_address<B: Bus>(
        &mut self,
        bus: &mut B,
        mode: GeneratedAddressingMode,
        _profile: GeneratedCycleProfile,
    ) -> u16 {
        match mode {
            GeneratedAddressingMode::ZeroPage => u16::from(self.fetch_byte(bus)),
            GeneratedAddressingMode::ZeroPageX | GeneratedAddressingMode::ZeroPageY => {
                let base = self.fetch_byte(bus);
                self.read_cycle(bus, u16::from(base));
                let index = if mode == GeneratedAddressingMode::ZeroPageX {
                    self.x
                } else {
                    self.y
                };
                u16::from(base.wrapping_add(index))
            }
            GeneratedAddressingMode::Absolute => self.fetch_address(bus),
            GeneratedAddressingMode::AbsoluteX | GeneratedAddressingMode::AbsoluteY => {
                let base = self.fetch_address(bus);
                let index = if mode == GeneratedAddressingMode::AbsoluteX {
                    self.x
                } else {
                    self.y
                };
                let effective = base.wrapping_add(u16::from(index));
                self.read_cycle(bus, (base & 0xff00) | (effective & 0x00ff));
                effective
            }
            GeneratedAddressingMode::IndexedIndirect => {
                let base = self.fetch_byte(bus);
                self.read_cycle(bus, u16::from(base));
                let pointer = base.wrapping_add(self.x);
                let low = u16::from(self.read_cycle(bus, u16::from(pointer)));
                let high = u16::from(self.read_cycle(bus, u16::from(pointer.wrapping_add(1))));
                low | (high << 8)
            }
            GeneratedAddressingMode::IndirectIndexed => {
                let pointer = self.fetch_byte(bus);
                let low = u16::from(self.read_cycle(bus, u16::from(pointer)));
                let high = u16::from(self.read_cycle(bus, u16::from(pointer.wrapping_add(1))));
                let base = low | (high << 8);
                let effective = base.wrapping_add(u16::from(self.y));
                self.read_cycle(bus, (base & 0xff00) | (effective & 0x00ff));
                effective
            }
            _ => unreachable!("invalid store addressing mode"),
        }
    }

    fn modify_memory<B: Bus>(
        &mut self,
        bus: &mut B,
        mode: GeneratedAddressingMode,
        operation: GeneratedOperation,
        _profile: GeneratedCycleProfile,
    ) {
        if mode == GeneratedAddressingMode::Accumulator {
            self.read_cycle(bus, self.pc);
            self.a = self.modify_value(self.a, operation);
            return;
        }
        let address = match mode {
            GeneratedAddressingMode::ZeroPage => u16::from(self.fetch_byte(bus)),
            GeneratedAddressingMode::ZeroPageX => {
                let base = self.fetch_byte(bus);
                self.read_cycle(bus, u16::from(base));
                u16::from(base.wrapping_add(self.x))
            }
            GeneratedAddressingMode::Absolute => self.fetch_address(bus),
            GeneratedAddressingMode::AbsoluteX => {
                let base = self.fetch_address(bus);
                let effective = base.wrapping_add(u16::from(self.x));
                self.read_cycle(bus, (base & 0xff00) | (effective & 0x00ff));
                effective
            }
            _ => self.store_address(bus, mode, GeneratedCycleProfile::AlwaysDummy),
        };
        let old = self.read_cycle(bus, address);
        self.poll_interrupts(bus);
        self.write_cycle(bus, address, old);
        use GeneratedOperation::*;
        let first = match operation {
            Slo => ArithmeticShiftLeft,
            Rla => RotateLeft,
            Sre => LogicalShiftRight,
            Rra => RotateRight,
            Isc => Increment,
            Dcp => Decrement,
            _ => operation,
        };
        let value = self.modify_value(old, first);
        self.write_cycle(bus, address, value);
        match operation {
            Rra => self.adc(value),
            Isc => self.sbc(value),
            Dcp => self.compare(self.a, value),
            Slo | Rla | Sre => {
                self.a = match operation {
                    Slo => self.a | value,
                    Rla => self.a & value,
                    _ => self.a ^ value,
                };
                self.update_zero_and_negative(self.a);
            }
            _ => {}
        }
    }

    fn modify_value(&mut self, value: u8, operation: GeneratedOperation) -> u8 {
        let carry_in = u8::from(self.status & FLAG_CARRY != 0);
        let result = match operation {
            GeneratedOperation::Increment => value.wrapping_add(1),
            GeneratedOperation::Decrement => value.wrapping_sub(1),
            GeneratedOperation::ArithmeticShiftLeft => {
                self.set_flag(FLAG_CARRY, value & FLAG_NEGATIVE != 0);
                value.wrapping_shl(1)
            }
            GeneratedOperation::LogicalShiftRight => {
                self.set_flag(FLAG_CARRY, value & 1 != 0);
                value >> 1
            }
            GeneratedOperation::RotateLeft => {
                self.set_flag(FLAG_CARRY, value & FLAG_NEGATIVE != 0);
                value.wrapping_shl(1) | carry_in
            }
            GeneratedOperation::RotateRight => {
                self.set_flag(FLAG_CARRY, value & 1 != 0);
                (value >> 1) | (carry_in << 7)
            }
            _ => unreachable!(),
        };
        self.update_zero_and_negative(result);
        result
    }

    fn compare(&mut self, register: u8, value: u8) {
        self.set_flag(FLAG_CARRY, register >= value);
        self.update_zero_and_negative(register.wrapping_sub(value));
    }

    fn adc(&mut self, value: u8) {
        let carry = u16::from(self.status & FLAG_CARRY != 0);
        let sum = u16::from(self.a) + u16::from(value) + carry;
        let binary = sum as u8;
        if self.status & FLAG_DECIMAL != 0 && self.variant_feature("decimal") != Some("false") {
            let mut low = u16::from(self.a & 0x0f) + u16::from(value & 0x0f) + carry;
            let mut high = u16::from(self.a >> 4) + u16::from(value >> 4);
            if low > 9 {
                low += 6;
                high += 1;
            }
            let intermediate = ((high << 4) as u8) | ((low as u8) & 0x0f);
            self.set_flag(
                FLAG_OVERFLOW,
                (!(self.a ^ value) & (self.a ^ intermediate) & FLAG_NEGATIVE) != 0,
            );
            self.set_flag(FLAG_NEGATIVE, intermediate & FLAG_NEGATIVE != 0);
            self.set_flag(FLAG_ZERO, binary == 0);
            if high > 9 {
                high += 6;
            }
            self.set_flag(FLAG_CARRY, high > 0x0f);
            self.a = ((high << 4) as u8) | ((low as u8) & 0x0f);
        } else {
            self.set_flag(FLAG_CARRY, sum > 0xff);
            self.set_flag(
                FLAG_OVERFLOW,
                (!(self.a ^ value) & (self.a ^ binary) & FLAG_NEGATIVE) != 0,
            );
            self.update_zero_and_negative(binary);
            self.a = binary;
        }
    }

    fn sbc(&mut self, value: u8) {
        let borrow = i16::from(self.status & FLAG_CARRY == 0);
        let difference = i16::from(self.a) - i16::from(value) - borrow;
        let binary = difference as u8;
        self.set_flag(FLAG_CARRY, difference >= 0);
        self.set_flag(
            FLAG_OVERFLOW,
            ((self.a ^ binary) & (self.a ^ value) & 0x80) != 0,
        );
        self.update_zero_and_negative(binary);
        if self.status & FLAG_DECIMAL != 0 && self.variant_feature("decimal") != Some("false") {
            let mut low = i16::from(self.a & 0x0f) - i16::from(value & 0x0f) - borrow;
            let mut high = i16::from(self.a >> 4) - i16::from(value >> 4);
            if low < 0 {
                low -= 6;
                high -= 1;
            }
            if high < 0 {
                high -= 6;
            }
            self.a = ((high as u8) << 4) | (low as u8 & 0x0f);
        } else {
            self.a = binary;
        }
    }

    fn branch<B: Bus>(&mut self, bus: &mut B, operation: GeneratedOperation) {
        let taken = match operation {
            GeneratedOperation::BranchIfNegativeSet => self.status & FLAG_NEGATIVE != 0,
            GeneratedOperation::BranchIfNegativeClear => self.status & FLAG_NEGATIVE == 0,
            GeneratedOperation::BranchIfOverflowClear => self.status & FLAG_OVERFLOW == 0,
            GeneratedOperation::BranchIfOverflowSet => self.status & FLAG_OVERFLOW != 0,
            GeneratedOperation::BranchIfCarryClear => self.status & FLAG_CARRY == 0,
            GeneratedOperation::BranchIfCarrySet => self.status & FLAG_CARRY != 0,
            GeneratedOperation::BranchIfZeroClear => self.status & FLAG_ZERO == 0,
            GeneratedOperation::BranchIfZeroSet => self.status & FLAG_ZERO != 0,
            _ => unreachable!(),
        };
        if !taken {
            self.poll_interrupts(bus);
        }
        let offset = self.fetch_byte(bus) as i8;
        if taken {
            let old_pc = self.pc;
            let target = old_pc.wrapping_add_signed(i16::from(offset));
            if old_pc & 0xff00 != target & 0xff00 {
                self.read_cycle(bus, old_pc);
                self.poll_interrupts(bus);
                self.read_cycle(bus, (old_pc & 0xff00) | (target & 0xff));
            } else {
                self.poll_interrupts(bus);
                self.read_cycle(bus, old_pc);
            }
            self.pc = target;
        }
    }

    fn execute_control<B: Bus>(
        &mut self,
        bus: &mut B,
        operation: GeneratedOperation,
        _mode: GeneratedAddressingMode,
    ) -> Result<(), CpuError> {
        match operation {
            GeneratedOperation::TransferAToX => {
                self.x = self.a;
                self.update_zero_and_negative(self.x);
            }
            GeneratedOperation::TransferAToY => {
                self.y = self.a;
                self.update_zero_and_negative(self.y);
            }
            GeneratedOperation::TransferXToA => {
                self.a = self.x;
                self.update_zero_and_negative(self.a);
            }
            GeneratedOperation::TransferYToA => {
                self.a = self.y;
                self.update_zero_and_negative(self.a);
            }
            GeneratedOperation::TransferXToStack => self.sp = self.x,
            GeneratedOperation::TransferStackToX => {
                self.x = self.sp;
                self.update_zero_and_negative(self.x);
            }
            GeneratedOperation::IncrementX => {
                self.x = self.x.wrapping_add(1);
                self.update_zero_and_negative(self.x);
            }
            GeneratedOperation::DecrementX => {
                self.x = self.x.wrapping_sub(1);
                self.update_zero_and_negative(self.x);
            }
            GeneratedOperation::IncrementY => {
                self.y = self.y.wrapping_add(1);
                self.update_zero_and_negative(self.y);
            }
            GeneratedOperation::DecrementY => {
                self.y = self.y.wrapping_sub(1);
                self.update_zero_and_negative(self.y);
            }
            GeneratedOperation::ClearCarry => self.set_flag(FLAG_CARRY, false),
            GeneratedOperation::SetCarry => self.set_flag(FLAG_CARRY, true),
            GeneratedOperation::ClearInterruptDisable => {
                self.set_flag(FLAG_INTERRUPT_DISABLE, false)
            }
            GeneratedOperation::SetInterruptDisable => self.set_flag(FLAG_INTERRUPT_DISABLE, true),
            GeneratedOperation::ClearOverflow => self.set_flag(FLAG_OVERFLOW, false),
            GeneratedOperation::ClearDecimal => self.set_flag(FLAG_DECIMAL, false),
            GeneratedOperation::SetDecimal => self.set_flag(FLAG_DECIMAL, true),
            GeneratedOperation::Nop => {}
            GeneratedOperation::JumpAbsolute => {
                let low = u16::from(self.fetch_byte(bus));
                self.pc = low | (u16::from(self.fetch_byte_final(bus)) << 8);
                return Ok(());
            }
            GeneratedOperation::JumpSubroutine => {
                let low = u16::from(self.fetch_byte(bus));
                self.read_cycle(bus, 0x0100 | u16::from(self.sp));
                let return_address = self.pc;
                self.push(bus, (return_address >> 8) as u8);
                self.push(bus, return_address as u8);
                self.pc = low | (u16::from(self.fetch_byte_final(bus)) << 8);
                return Ok(());
            }
            GeneratedOperation::ReturnFromSubroutine => {
                self.read_cycle(bus, self.pc);
                self.read_cycle(bus, 0x0100 | u16::from(self.sp));
                let low = u16::from(self.pop(bus));
                let high = u16::from(self.pop(bus));
                let address = low | (high << 8);
                self.read_final(bus, address);
                self.pc = address.wrapping_add(1);
                return Ok(());
            }
            GeneratedOperation::ReturnFromInterrupt => {
                self.read_cycle(bus, self.pc);
                self.read_cycle(bus, 0x0100 | u16::from(self.sp));
                self.status = self.pop(bus);
                self.normalize_status();
                let low = u16::from(self.pop(bus));
                let high = u16::from(self.pop(bus));
                self.pc = low | (high << 8);
                return Ok(());
            }
            GeneratedOperation::SoftwareInterrupt => {
                self.fetch_byte(bus);
                self.push(bus, (self.pc >> 8) as u8);
                self.push(bus, self.pc as u8);
                self.push(bus, self.status | FLAG_BREAK | FLAG_UNUSED);
                self.set_flag(FLAG_INTERRUPT_DISABLE, true);
                let low = u16::from(self.read_cycle(bus, 0xfffe));
                let high = u16::from(self.read_cycle(bus, 0xffff));
                self.pc = low | (high << 8);
                return Ok(());
            }
            GeneratedOperation::PushStatus => {
                self.read_cycle(bus, self.pc);
                self.push(bus, self.status | FLAG_BREAK | FLAG_UNUSED);
                return Ok(());
            }
            GeneratedOperation::PullStatus => {
                self.read_cycle(bus, self.pc);
                self.read_cycle(bus, 0x0100 | u16::from(self.sp));
                self.status = self.pop(bus);
                self.normalize_status();
                return Ok(());
            }
            _ => return Err(CpuError::UnsupportedOpcode(0)),
        }
        self.poll_interrupts(bus);
        self.read_cycle(bus, self.pc);
        Ok(())
    }

    fn poll_interrupts<B: Bus>(&mut self, bus: &mut B) {
        if self.variant_feature("nmi_pin") != Some("false") && bus.nmi_pending() {
            self.pending_interrupt = Some(InterruptKind::Nmi);
        } else if self.pending_interrupt.is_none()
            && self.status & FLAG_INTERRUPT_DISABLE == 0
            && self.variant_feature("irq_pin") != Some("false")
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
        let vector = if interrupt == InterruptKind::Nmi {
            0xfffa
        } else {
            0xfffe
        };
        let low = u16::from(self.read_cycle(bus, vector));
        let high = u16::from(self.read_cycle(bus, vector + 1));
        self.pc = low | (high << 8);
    }
}

include!(concat!(env!("OUT_DIR"), "/bootstrap.rs"));
include!(concat!(env!("OUT_DIR"), "/undocumented.rs"));
include!(concat!(env!("OUT_DIR"), "/variant_features.rs"));
