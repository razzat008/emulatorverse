use emulatorverse_core::Bus;
use emulatorverse_cpu6502::GeneratedCpu;
use emulatorverse_cpu6502_reference::Cpu6502;

#[derive(Clone, Debug, PartialEq, Eq)]
enum Access {
    Read { address: u16, value: u8 },
    Write { address: u16, value: u8 },
}

#[derive(Clone)]
struct TraceBus {
    memory: Vec<u8>,
    accesses: Vec<Access>,
}

impl Default for TraceBus {
    fn default() -> Self {
        Self {
            memory: vec![0; 65_536],
            accesses: Vec::new(),
        }
    }
}

impl Bus for TraceBus {
    fn read(&mut self, address: u16) -> u8 {
        let value = self.memory[usize::from(address)];
        self.accesses.push(Access::Read { address, value });
        value
    }

    fn write(&mut self, address: u16, value: u8) {
        self.accesses.push(Access::Write { address, value });
        self.memory[usize::from(address)] = value;
    }
}

fn assert_equal_state(reference: &Cpu6502, generated: &GeneratedCpu) {
    assert_eq!(reference.a, generated.a, "accumulator");
    assert_eq!(reference.x, generated.x, "X register");
    assert_eq!(reference.y, generated.y, "Y register");
    assert_eq!(reference.sp, generated.sp, "stack pointer");
    assert_eq!(reference.status, generated.status, "status");
    assert_eq!(reference.pc, generated.pc, "program counter");
}

fn step_both(
    reference: &mut Cpu6502,
    generated: &mut GeneratedCpu,
    reference_bus: &mut TraceBus,
    generated_bus: &mut TraceBus,
) {
    let reference_access_start = reference_bus.accesses.len();
    let generated_access_start = generated_bus.accesses.len();
    let reference_result = reference.step(reference_bus).unwrap();
    let generated_result = generated.step(generated_bus).unwrap();

    assert_eq!(reference_result.cycles, generated_result.cycles);
    assert_equal_state(reference, generated);
    assert_eq!(
        &reference_bus.accesses[reference_access_start..],
        &generated_bus.accesses[generated_access_start..]
    );
    assert_eq!(reference_bus.memory, generated_bus.memory);
}

// Together, these deterministic cases cover every emitted opcode: LDA
// immediate/absolute,X, STA zero-page/indirect,Y, INC zero-page/zero-page,X,
// BNE taken/not-taken, PHA, PLA, and indirect JMP.
#[test]
fn representative_bootstrap_instructions_match_state_memory_and_bus_trace() {
    let mut reference = Cpu6502::new();
    let mut generated = GeneratedCpu::new();
    let mut reference_bus = TraceBus::default();
    let mut generated_bus = TraceBus::default();
    let program = [
        0xa9, 0x80, // LDA #$80
        0x85, 0x10, // STA $10
        0xe6, 0x10, // INC $10
        0x48, // PHA
        0xa9, 0x00, // LDA #$00
        0x68, // PLA
    ];
    reference.pc = 0x8000;
    generated.pc = 0x8000;
    reference_bus.memory[0x8000..0x8000 + program.len()].copy_from_slice(&program);
    generated_bus.memory.copy_from_slice(&reference_bus.memory);

    for _ in 0..6 {
        step_both(
            &mut reference,
            &mut generated,
            &mut reference_bus,
            &mut generated_bus,
        );
    }
    assert_eq!(generated.a, 0x80);
    assert_eq!(reference_bus.memory[0x10], 0x81);
}

#[test]
fn taken_branch_page_crossing_matches_intermediate_bus_read() {
    let mut reference = Cpu6502::new();
    let mut generated = GeneratedCpu::new();
    let mut reference_bus = TraceBus::default();
    let mut generated_bus = TraceBus::default();
    reference.pc = 0x80fd;
    generated.pc = 0x80fd;
    reference.status &= !emulatorverse_cpu6502::FLAG_ZERO;
    generated.status &= !emulatorverse_cpu6502::FLAG_ZERO;
    reference_bus.memory[0x80fd..0x80ff].copy_from_slice(&[0xd0, 0x01]);
    generated_bus.memory.copy_from_slice(&reference_bus.memory);

    step_both(
        &mut reference,
        &mut generated,
        &mut reference_bus,
        &mut generated_bus,
    );

    assert_eq!(generated.pc, 0x8100);
}

#[test]
fn not_taken_branch_does_not_issue_taken_branch_dummy_reads() {
    let mut reference = Cpu6502::new();
    let mut generated = GeneratedCpu::new();
    let mut reference_bus = TraceBus::default();
    let mut generated_bus = TraceBus::default();
    reference.pc = 0x80fd;
    generated.pc = 0x80fd;
    reference.status |= emulatorverse_cpu6502::FLAG_ZERO;
    generated.status |= emulatorverse_cpu6502::FLAG_ZERO;
    // The hypothetical target (0x8100) crosses a page, but the branch is not taken.
    reference_bus.memory[0x80fd..0x80ff].copy_from_slice(&[0xd0, 0x01]);
    generated_bus.memory.copy_from_slice(&reference_bus.memory);

    step_both(
        &mut reference,
        &mut generated,
        &mut reference_bus,
        &mut generated_bus,
    );

    assert_eq!(generated.pc, 0x80ff);
    assert_eq!(generated_bus.accesses.len(), 2);
}

#[test]
fn indexed_read_store_and_read_modify_write_profiles_match() {
    let mut reference = Cpu6502::new();
    let mut generated = GeneratedCpu::new();
    let mut reference_bus = TraceBus::default();
    let mut generated_bus = TraceBus::default();
    reference.pc = 0x8000;
    generated.pc = 0x8000;
    reference.x = 1;
    generated.x = 1;
    reference.y = 1;
    generated.y = 1;
    reference_bus.memory[0x8000..0x8008]
        .copy_from_slice(&[0xbd, 0xff, 0x20, 0x91, 0xff, 0xf6, 0x30, 0xea]);
    reference_bus.memory[0x00ff] = 0xff;
    reference_bus.memory[0x0000] = 0x21;
    reference_bus.memory[0x2100] = 0x7f;
    reference_bus.memory[0x0031] = 0x80;
    generated_bus.memory.copy_from_slice(&reference_bus.memory);

    for _ in 0..3 {
        step_both(
            &mut reference,
            &mut generated,
            &mut reference_bus,
            &mut generated_bus,
        );
    }

    assert_eq!(generated.a, reference_bus.memory[0x2100]);
    assert_eq!(generated_bus.memory[0x2200], generated.a);
    assert_eq!(generated_bus.memory[0x0031], 0x81);
}

#[test]
fn indirect_jump_preserves_the_nmos_page_wrap_bug() {
    let mut reference = Cpu6502::new();
    let mut generated = GeneratedCpu::new();
    let mut reference_bus = TraceBus::default();
    let mut generated_bus = TraceBus::default();
    reference.pc = 0x9000;
    generated.pc = 0x9000;
    reference_bus.memory[0x9000..0x9003].copy_from_slice(&[0x6c, 0xff, 0x12]);
    reference_bus.memory[0x12ff] = 0x34;
    reference_bus.memory[0x1200] = 0x56;
    reference_bus.memory[0x1300] = 0x99;
    generated_bus.memory.copy_from_slice(&reference_bus.memory);

    step_both(
        &mut reference,
        &mut generated,
        &mut reference_bus,
        &mut generated_bus,
    );

    assert_eq!(generated.pc, 0x5634);
}

#[test]
fn deterministic_random_instruction_streams_match_state_and_bus_trace() {
    let mut seed = 0x6502_1234_u32;
    let mut program = Vec::new();
    for _ in 0..96 {
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        match (seed >> 28) as u8 % 6 {
            0 => program.extend_from_slice(&[0xa9, (seed >> 8) as u8]),
            1 => program.extend_from_slice(&[0x85, 0x10 + ((seed >> 8) as u8 & 0x3f)]),
            2 => program.extend_from_slice(&[0xe6, 0x10 + ((seed >> 8) as u8 & 0x3f)]),
            3 => program.extend_from_slice(&[0xd0, 0x00]),
            4 => program.push(0x48),
            _ => program.push(0x68),
        }
    }

    let mut reference = Cpu6502::new();
    let mut generated = GeneratedCpu::new();
    let mut reference_bus = TraceBus::default();
    let mut generated_bus = TraceBus::default();
    reference.pc = 0x8000;
    generated.pc = 0x8000;
    reference_bus.memory[0x8000..0x8000 + program.len()].copy_from_slice(&program);
    generated_bus.memory.copy_from_slice(&reference_bus.memory);
    for index in 0_u8..128 {
        let value = index.wrapping_mul(37).wrapping_add(11);
        reference_bus.memory[usize::from(index)] = value;
        generated_bus.memory[usize::from(index)] = value;
    }

    for _ in 0..96 {
        step_both(
            &mut reference,
            &mut generated,
            &mut reference_bus,
            &mut generated_bus,
        );
    }
}
