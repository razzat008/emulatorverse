use emulatorverse_core::Bus;
use emulatorverse_cpu6502_reference::Cpu6502;

#[derive(Clone, Debug, PartialEq, Eq)]
enum Access {
    Read { address: u16, value: u8 },
    Write { address: u16, value: u8 },
}

struct TraceBus {
    memory: Vec<u8>,
    accesses: Vec<Access>,
    ready_after_reads: Option<usize>,
    read_count: usize,
    irq_asserted: bool,
    irq_assert_after_read: Option<usize>,
    nmi_pending: bool,
}

impl Default for TraceBus {
    fn default() -> Self {
        Self {
            memory: vec![0; 65_536],
            accesses: Vec::new(),
            ready_after_reads: None,
            read_count: 0,
            irq_asserted: false,
            irq_assert_after_read: None,
            nmi_pending: false,
        }
    }
}

impl TraceBus {
    fn load(&mut self, address: u16, bytes: &[u8]) {
        let start = usize::from(address);
        self.memory[start..start + bytes.len()].copy_from_slice(bytes);
    }
}

impl Bus for TraceBus {
    fn read(&mut self, address: u16) -> u8 {
        self.read_count += 1;
        let value = self.memory[usize::from(address)];
        self.accesses.push(Access::Read { address, value });
        if self
            .irq_assert_after_read
            .is_some_and(|read| self.read_count >= read)
        {
            self.irq_asserted = true;
        }
        value
    }

    fn write(&mut self, address: u16, value: u8) {
        self.memory[usize::from(address)] = value;
        self.accesses.push(Access::Write { address, value });
    }

    fn rdy(&self) -> bool {
        self.ready_after_reads
            .is_none_or(|ready_after| self.read_count >= ready_after)
    }

    fn nmi_pending(&mut self) -> bool {
        std::mem::take(&mut self.nmi_pending)
    }

    fn irq_asserted(&self) -> bool {
        self.irq_asserted
    }
}

#[test]
fn lda_absolute_x_reads_the_wrong_page_before_crossing() {
    let mut bus = TraceBus::default();
    bus.load(0x80fd, &[0xbd, 0xff, 0x20]);
    bus.memory[0x2100] = 0x80;
    let mut cpu = Cpu6502::new();
    cpu.pc = 0x80fd;
    cpu.x = 1;

    let result = cpu.step(&mut bus).unwrap();

    assert_eq!(result.cycles, 5);
    assert_eq!(cpu.a, 0x80);
    assert_ne!(cpu.status & Cpu6502::FLAG_NEGATIVE, 0);
    assert_eq!(
        bus.accesses,
        [
            Access::Read {
                address: 0x80fd,
                value: 0xbd
            },
            Access::Read {
                address: 0x80fe,
                value: 0xff
            },
            Access::Read {
                address: 0x80ff,
                value: 0x20
            },
            Access::Read {
                address: 0x2000,
                value: 0
            },
            Access::Read {
                address: 0x2100,
                value: 0x80
            },
        ]
    );
}

#[test]
fn sta_zero_page_x_performs_the_indexing_dummy_read() {
    let mut bus = TraceBus::default();
    bus.load(0x8000, &[0x95, 0x10]);
    let mut cpu = Cpu6502::new();
    cpu.pc = 0x8000;
    cpu.x = 2;
    cpu.a = 0x5a;

    let result = cpu.step(&mut bus).unwrap();

    assert_eq!(result.cycles, 4);
    assert_eq!(bus.memory[0x12], 0x5a);
    assert_eq!(
        bus.accesses,
        [
            Access::Read {
                address: 0x8000,
                value: 0x95
            },
            Access::Read {
                address: 0x8001,
                value: 0x10
            },
            Access::Read {
                address: 0x0010,
                value: 0
            },
            Access::Write {
                address: 0x0012,
                value: 0x5a
            },
        ]
    );
}

#[test]
fn lda_indirect_y_wraps_the_zero_page_pointer_and_handles_page_crossing() {
    let mut bus = TraceBus::default();
    bus.load(0x8000, &[0xb1, 0xff]);
    bus.memory[0x00ff] = 0xff;
    bus.memory[0x0000] = 0x20;
    bus.memory[0x2100] = 0x7f;
    let mut cpu = Cpu6502::new();
    cpu.pc = 0x8000;
    cpu.y = 1;

    let result = cpu.step(&mut bus).unwrap();

    assert_eq!(result.cycles, 6);
    assert_eq!(cpu.a, 0x7f);
    assert_eq!(
        bus.accesses,
        [
            Access::Read {
                address: 0x8000,
                value: 0xb1
            },
            Access::Read {
                address: 0x8001,
                value: 0xff
            },
            Access::Read {
                address: 0x00ff,
                value: 0xff
            },
            Access::Read {
                address: 0x0000,
                value: 0x20
            },
            Access::Read {
                address: 0x2000,
                value: 0
            },
            Access::Read {
                address: 0x2100,
                value: 0x7f
            },
        ]
    );
}

#[test]
fn sta_indirect_y_has_a_dummy_read_even_without_page_crossing() {
    let mut bus = TraceBus::default();
    bus.load(0x8000, &[0x91, 0x10]);
    bus.memory[0x0010] = 0x00;
    bus.memory[0x0011] = 0x20;
    let mut cpu = Cpu6502::new();
    cpu.pc = 0x8000;
    cpu.y = 1;
    cpu.a = 0x42;

    let result = cpu.step(&mut bus).unwrap();

    assert_eq!(result.cycles, 6);
    assert_eq!(bus.memory[0x2001], 0x42);
    assert_eq!(
        &bus.accesses[4..],
        &[
            Access::Read {
                address: 0x2001,
                value: 0
            },
            Access::Write {
                address: 0x2001,
                value: 0x42
            },
        ]
    );
}

#[test]
fn adc_sets_binary_result_and_overflow_flags() {
    let mut bus = TraceBus::default();
    bus.load(0x8000, &[0x69, 0x50]);
    let mut cpu = Cpu6502::new();
    cpu.pc = 0x8000;
    cpu.a = 0x50;

    let result = cpu.step(&mut bus).unwrap();

    assert_eq!(result.cycles, 2);
    assert_eq!(cpu.a, 0xa0);
    assert_ne!(cpu.status & Cpu6502::FLAG_NEGATIVE, 0);
    assert_ne!(cpu.status & Cpu6502::FLAG_OVERFLOW, 0);
    assert_eq!(cpu.status & Cpu6502::FLAG_CARRY, 0);
}

#[test]
fn adc_in_decimal_mode_adjusts_the_accumulator_but_keeps_nmos_alu_flags() {
    let mut bus = TraceBus::default();
    bus.load(0x8000, &[0x69, 0x50]);
    let mut cpu = Cpu6502::new();
    cpu.pc = 0x8000;
    cpu.a = 0x50;
    cpu.status |= Cpu6502::FLAG_DECIMAL;

    cpu.step(&mut bus).unwrap();

    assert_eq!(cpu.a, 0x00);
    assert_ne!(cpu.status & Cpu6502::FLAG_CARRY, 0);
    assert_ne!(cpu.status & Cpu6502::FLAG_NEGATIVE, 0);
    assert_ne!(cpu.status & Cpu6502::FLAG_OVERFLOW, 0);
    assert_eq!(cpu.status & Cpu6502::FLAG_ZERO, 0);
}

#[test]
fn inc_zero_page_emits_read_then_two_writes() {
    let mut bus = TraceBus::default();
    bus.load(0x8000, &[0xe6, 0x10]);
    bus.memory[0x10] = 0xff;
    let mut cpu = Cpu6502::new();
    cpu.pc = 0x8000;

    let result = cpu.step(&mut bus).unwrap();

    assert_eq!(result.cycles, 5);
    assert_eq!(bus.memory[0x10], 0);
    assert_ne!(cpu.status & Cpu6502::FLAG_ZERO, 0);
    assert_eq!(
        bus.accesses,
        [
            Access::Read {
                address: 0x8000,
                value: 0xe6
            },
            Access::Read {
                address: 0x8001,
                value: 0x10
            },
            Access::Read {
                address: 0x0010,
                value: 0xff
            },
            Access::Write {
                address: 0x0010,
                value: 0xff
            },
            Access::Write {
                address: 0x0010,
                value: 0
            },
        ]
    );
}

#[test]
fn inc_absolute_x_emits_wrong_page_read_and_read_modify_write_cycles() {
    let mut bus = TraceBus::default();
    bus.load(0x8000, &[0xfe, 0xff, 0x20]);
    bus.memory[0x2100] = 0x7f;
    let mut cpu = Cpu6502::new();
    cpu.pc = 0x8000;
    cpu.x = 1;

    let result = cpu.step(&mut bus).unwrap();

    assert_eq!(result.cycles, 7);
    assert_eq!(bus.memory[0x2100], 0x80);
    assert_eq!(
        &bus.accesses[3..],
        &[
            Access::Read {
                address: 0x2000,
                value: 0
            },
            Access::Read {
                address: 0x2100,
                value: 0x7f
            },
            Access::Write {
                address: 0x2100,
                value: 0x7f
            },
            Access::Write {
                address: 0x2100,
                value: 0x80
            },
        ]
    );
}

#[test]
fn jsr_and_rts_preserve_the_6502_return_address_convention() {
    let mut bus = TraceBus::default();
    bus.load(0x8000, &[0x20, 0x00, 0x90]);
    bus.memory[0x9000] = 0x60;
    let mut cpu = Cpu6502::new();
    cpu.pc = 0x8000;

    assert_eq!(cpu.step(&mut bus).unwrap().cycles, 6);
    assert_eq!(cpu.pc, 0x9000);
    assert_eq!(bus.memory[0x01fd], 0x80);
    assert_eq!(bus.memory[0x01fc], 0x02);

    assert_eq!(cpu.step(&mut bus).unwrap().cycles, 6);
    assert_eq!(cpu.pc, 0x8003);
    assert_eq!(cpu.sp, 0xfd);
}

#[test]
fn bne_taken_across_a_page_reads_the_intermediate_address() {
    let mut bus = TraceBus::default();
    bus.load(0x80fd, &[0xd0, 0x02]);
    let mut cpu = Cpu6502::new();
    cpu.pc = 0x80fd;
    cpu.status &= !Cpu6502::FLAG_ZERO;

    let result = cpu.step(&mut bus).unwrap();

    assert_eq!(result.cycles, 4);
    assert_eq!(cpu.pc, 0x8101);
    assert_eq!(
        &bus.accesses[2..],
        &[
            Access::Read {
                address: 0x80ff,
                value: 0
            },
            Access::Read {
                address: 0x8001,
                value: 0
            },
        ]
    );
}

#[test]
fn pha_and_pla_use_the_stack_page_and_expected_dummy_cycles() {
    let mut bus = TraceBus::default();
    bus.load(0x8000, &[0x48, 0x68]);
    let mut cpu = Cpu6502::new();
    cpu.pc = 0x8000;
    cpu.a = 0x5a;

    assert_eq!(cpu.step(&mut bus).unwrap().cycles, 3);
    assert_eq!(cpu.sp, 0xfc);
    assert_eq!(bus.memory[0x01fd], 0x5a);

    cpu.a = 0;
    assert_eq!(cpu.step(&mut bus).unwrap().cycles, 4);
    assert_eq!(cpu.a, 0x5a);
    assert_eq!(cpu.sp, 0xfd);
    assert_eq!(cpu.status & Cpu6502::FLAG_ZERO, 0);
}

#[test]
fn indirect_jmp_wraps_the_high_byte_read_within_the_pointer_page() {
    let mut bus = TraceBus::default();
    bus.load(0x8000, &[0x6c, 0xff, 0x12]);
    bus.memory[0x12ff] = 0x34;
    bus.memory[0x1200] = 0x56;
    bus.memory[0x1300] = 0x78;
    let mut cpu = Cpu6502::new();
    cpu.pc = 0x8000;

    let result = cpu.step(&mut bus).unwrap();

    assert_eq!(result.cycles, 5);
    assert_eq!(cpu.pc, 0x5634);
    assert!(bus.accesses.contains(&Access::Read {
        address: 0x1200,
        value: 0x56
    }));
    assert!(!bus.accesses.contains(&Access::Read {
        address: 0x1300,
        value: 0x78
    }));
}

#[test]
fn unsupported_opcodes_return_the_address_and_value() {
    let mut bus = TraceBus::default();
    bus.load(0x8000, &[0x02]);
    let mut cpu = Cpu6502::new();
    cpu.pc = 0x8000;

    let error = cpu.step(&mut bus).unwrap_err();

    assert_eq!(
        error,
        emulatorverse_cpu6502_reference::CpuError::InvalidOpcode {
            opcode: 0x02,
            address: 0x8000,
        }
    );
}

#[test]
fn brk_pushes_the_software_interrupt_status_and_reads_the_irq_vector() {
    let mut bus = TraceBus::default();
    bus.load(0x8000, &[0x00, 0xea]);
    bus.memory[0xfffe] = 0x34;
    bus.memory[0xffff] = 0x12;
    let mut cpu = Cpu6502::new();
    cpu.pc = 0x8000;

    let result = cpu.step(&mut bus).unwrap();

    assert_eq!(result.cycles, 7);
    assert_eq!(cpu.pc, 0x1234);
    assert_eq!(cpu.sp, 0xfa);
    assert_eq!(bus.memory[0x01fd], 0x80);
    assert_eq!(bus.memory[0x01fc], 0x02);
    assert_ne!(bus.memory[0x01fb] & Cpu6502::FLAG_BREAK, 0);
    assert_ne!(bus.memory[0x01fb] & Cpu6502::FLAG_UNUSED, 0);
    assert_ne!(cpu.status & Cpu6502::FLAG_INTERRUPT_DISABLE, 0);
}

#[test]
fn rdy_repeats_read_cycles_until_the_bus_is_ready() {
    let mut bus = TraceBus {
        ready_after_reads: Some(2),
        ..TraceBus::default()
    };
    bus.load(0x8000, &[0xa9, 0x42]);
    let mut cpu = Cpu6502::new();
    cpu.pc = 0x8000;

    let result = cpu.step(&mut bus).unwrap();

    assert_eq!(result.cycles, 3);
    assert_eq!(cpu.a, 0x42);
    assert_eq!(
        bus.accesses,
        [
            Access::Read {
                address: 0x8000,
                value: 0xa9
            },
            Access::Read {
                address: 0x8000,
                value: 0xa9
            },
            Access::Read {
                address: 0x8001,
                value: 0x42
            },
        ]
    );
}

#[test]
fn irq_is_serviced_at_the_boundary_after_the_instruction_that_sampled_it() {
    let mut bus = TraceBus {
        irq_asserted: true,
        ..TraceBus::default()
    };
    bus.load(0x8000, &[0xa9, 0x42]);
    bus.memory[0xfffe] = 0x00;
    bus.memory[0xffff] = 0x90;
    let mut cpu = Cpu6502::new();
    cpu.pc = 0x8000;

    assert_eq!(cpu.step(&mut bus).unwrap().cycles, 2);
    assert_eq!(cpu.a, 0x42);
    assert_eq!(cpu.pc, 0x8002);

    let result = cpu.step(&mut bus).unwrap();

    assert_eq!(result.cycles, 7);
    assert_eq!(cpu.pc, 0x9000);
    assert_eq!(cpu.sp, 0xfa);
    assert_eq!(bus.memory[0x01fb] & Cpu6502::FLAG_BREAK, 0);
    assert_ne!(cpu.status & Cpu6502::FLAG_INTERRUPT_DISABLE, 0);
}

#[test]
fn nmi_has_priority_over_irq_and_uses_its_vector() {
    let mut bus = TraceBus {
        irq_asserted: true,
        nmi_pending: true,
        ..TraceBus::default()
    };
    bus.load(0x8000, &[0xea]);
    bus.memory[0xfffa] = 0x34;
    bus.memory[0xfffb] = 0x12;
    bus.memory[0xfffe] = 0x00;
    bus.memory[0xffff] = 0x90;
    let mut cpu = Cpu6502::new();
    cpu.pc = 0x8000;

    assert_eq!(cpu.step(&mut bus).unwrap().cycles, 2);
    assert_eq!(cpu.step(&mut bus).unwrap().cycles, 7);
    assert_eq!(cpu.pc, 0x1234);
    assert_eq!(cpu.sp, 0xfa);
    assert_eq!(bus.memory[0x01fb] & Cpu6502::FLAG_BREAK, 0);
}

#[test]
fn irq_asserted_during_the_last_cycle_is_sampled_by_the_next_instruction() {
    let mut bus = TraceBus {
        irq_assert_after_read: Some(2),
        ..TraceBus::default()
    };
    bus.load(0x8000, &[0xa9, 0x42, 0xea]);
    bus.memory[0xfffe] = 0x00;
    bus.memory[0xffff] = 0x90;
    let mut cpu = Cpu6502::new();
    cpu.pc = 0x8000;

    cpu.step(&mut bus).unwrap();
    assert_eq!(cpu.pc, 0x8002);
    assert_eq!(cpu.step(&mut bus).unwrap().cycles, 2);
    assert_eq!(cpu.pc, 0x8003);
    assert_eq!(cpu.step(&mut bus).unwrap().cycles, 7);
    assert_eq!(cpu.pc, 0x9000);
}

#[test]
fn cli_delays_a_masked_irq_until_the_following_instruction() {
    let mut bus = TraceBus {
        irq_asserted: true,
        ..TraceBus::default()
    };
    bus.load(0x8000, &[0x58, 0xea]);
    bus.memory[0xfffe] = 0x00;
    bus.memory[0xffff] = 0x90;
    let mut cpu = Cpu6502::new();
    cpu.pc = 0x8000;
    cpu.status |= Cpu6502::FLAG_INTERRUPT_DISABLE;

    assert_eq!(cpu.step(&mut bus).unwrap().cycles, 2);
    assert_eq!(cpu.pc, 0x8001);
    assert_eq!(cpu.step(&mut bus).unwrap().cycles, 2);
    assert_eq!(cpu.pc, 0x8002);
    assert_eq!(cpu.step(&mut bus).unwrap().cycles, 7);
    assert_eq!(cpu.pc, 0x9000);
}

#[test]
fn sei_does_not_cancel_an_irq_sampled_before_it_sets_the_mask() {
    let mut bus = TraceBus {
        irq_asserted: true,
        ..TraceBus::default()
    };
    bus.load(0x8000, &[0x78]);
    bus.memory[0xfffe] = 0x00;
    bus.memory[0xffff] = 0x90;
    let mut cpu = Cpu6502::new();
    cpu.pc = 0x8000;

    assert_eq!(cpu.step(&mut bus).unwrap().cycles, 2);
    assert_ne!(cpu.status & Cpu6502::FLAG_INTERRUPT_DISABLE, 0);
    assert_eq!(cpu.step(&mut bus).unwrap().cycles, 7);
    assert_eq!(cpu.pc, 0x9000);
}
