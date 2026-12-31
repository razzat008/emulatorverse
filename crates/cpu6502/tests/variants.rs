use emulatorverse_core::Bus;
use emulatorverse_cpu6502::{CpuVariant, GeneratedCpu};

struct TestBus {
    memory: [u8; 65536],
    accesses: Vec<u16>,
    nmi: bool,
    irq: bool,
}

impl Default for TestBus {
    fn default() -> Self {
        Self {
            memory: [0; 65536],
            accesses: Vec::new(),
            nmi: false,
            irq: false,
        }
    }
}

impl Bus for TestBus {
    fn read(&mut self, address: u16) -> u8 {
        self.accesses.push(address);
        self.memory[address as usize]
    }

    fn write(&mut self, address: u16, value: u8) {
        self.accesses.push(address);
        self.memory[address as usize] = value;
    }

    fn nmi_pending(&mut self) -> bool {
        std::mem::take(&mut self.nmi)
    }

    fn irq_asserted(&self) -> bool {
        self.irq
    }
}

#[test]
fn two_a03_ignores_decimal_mode_for_adc() {
    let mut cpu = GeneratedCpu::with_variant(CpuVariant::Ricoh2A03);
    let mut bus = TestBus::default();
    cpu.pc = 0x8000;
    cpu.a = 0x45;
    cpu.status |= 0x08; // D
    bus.memory[0x8000..0x8002].copy_from_slice(&[0x69, 0x55]); // ADC #$55

    cpu.step(&mut bus).unwrap();

    assert_eq!(cpu.a, 0x9a);
    assert_eq!(cpu.status & 0x01, 0);
}

#[test]
fn two_a03_ignores_decimal_mode_for_sbc() {
    let mut cpu = GeneratedCpu::with_variant(CpuVariant::Ricoh2A03);
    let mut bus = TestBus::default();
    cpu.pc = 0x8000;
    cpu.a = 0x00;
    cpu.status = (cpu.status | 0x08 | 0x01) & !0x04; // D, carry, interrupts enabled
    bus.memory[0x8000..0x8002].copy_from_slice(&[0xe9, 0x01]); // SBC #$01

    cpu.step(&mut bus).unwrap();

    assert_eq!(cpu.a, 0xff);
}

#[test]
fn undocumented_opcode_dispatch_is_runtime_opt_in() {
    let mut bus = TestBus::default();
    bus.memory[0x8000..0x8002].copy_from_slice(&[0xa7, 0x10]); // undocumented LAX zp
    bus.memory[0x0010] = 0x42;

    let mut documented_cpu = GeneratedCpu::new();
    documented_cpu.pc = 0x8000;
    assert!(documented_cpu.step(&mut bus).is_err());

    let mut opted_in_cpu = GeneratedCpu::with_variant_and_undocumented(CpuVariant::Mos6502, true);
    opted_in_cpu.pc = 0x8000;
    opted_in_cpu.x = 0;
    opted_in_cpu.step(&mut bus).unwrap();
    assert_eq!(opted_in_cpu.a, 0x42);
    assert_eq!(opted_in_cpu.x, 0x42);
}

#[test]
fn mos_6502_applies_decimal_mode_for_adc() {
    let mut cpu = GeneratedCpu::new();
    let mut bus = TestBus::default();
    cpu.pc = 0x8000;
    cpu.a = 0x45;
    cpu.status |= 0x08; // D
    bus.memory[0x8000..0x8002].copy_from_slice(&[0x69, 0x55]); // ADC #$55

    cpu.step(&mut bus).unwrap();

    assert_eq!(cpu.a, 0x00);
    assert_ne!(cpu.status & 0x01, 0);
}

#[test]
fn mos_6507_masks_bus_addresses_to_thirteen_bits() {
    let mut cpu = GeneratedCpu::with_variant(CpuVariant::Mos6507);
    let mut bus = TestBus::default();
    cpu.pc = 0xe000;
    bus.memory[0] = 0xea; // NOP, visible through the 6507's 13-bit bus.

    cpu.step(&mut bus).unwrap();

    assert!(bus.accesses.iter().all(|address| *address <= 0x1fff));
}

#[test]
fn mos_6507_does_not_accept_nmi_pin_events() {
    let mut cpu = GeneratedCpu::with_variant(CpuVariant::Mos6507);
    let mut bus = TestBus::default();
    cpu.pc = 0x8000;
    bus.memory[0] = 0xea;
    bus.nmi = true;

    cpu.step(&mut bus).unwrap();

    assert_eq!(cpu.pc, 0x8001);
}

#[test]
fn mos_6507_does_not_accept_irq_pin_events() {
    let mut cpu = GeneratedCpu::with_variant(CpuVariant::Mos6507);
    let mut bus = TestBus::default();
    cpu.pc = 0x8000;
    cpu.status &= !0x04; // Enable IRQs.
    bus.memory[0] = 0xea; // NOP, visible through the 6507's 13-bit bus.
    bus.memory[1] = 0xea;
    bus.irq = true;
    bus.memory[0x1ffe] = 0x34;
    bus.memory[0x1fff] = 0x12;

    cpu.step(&mut bus).unwrap();
    cpu.step(&mut bus).unwrap();

    assert_eq!(cpu.pc, 0x8002);
}
