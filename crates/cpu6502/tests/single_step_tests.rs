use std::fs::File;
use std::io::BufReader;
use std::path::PathBuf;

use emulatorverse_core::Bus;
use emulatorverse_cpu6502::{CpuVariant, GeneratedCpu as Cpu6502};
use serde::Deserialize;

#[derive(Clone, Debug, PartialEq, Eq)]
enum Access {
    Read(u16, u8),
    Write(u16, u8),
}

struct TestBus {
    memory: Vec<u8>,
    accesses: Vec<Access>,
}

impl Default for TestBus {
    fn default() -> Self {
        Self {
            memory: vec![0; 65_536],
            accesses: Vec::new(),
        }
    }
}

impl Bus for TestBus {
    fn read(&mut self, address: u16) -> u8 {
        let value = self.memory[usize::from(address)];
        self.accesses.push(Access::Read(address, value));
        value
    }

    fn write(&mut self, address: u16, value: u8) {
        self.memory[usize::from(address)] = value;
        self.accesses.push(Access::Write(address, value));
    }
}

#[derive(Deserialize)]
struct TestCase {
    name: String,
    initial: State,
    #[serde(rename = "final")]
    final_state: State,
    cycles: Vec<(u16, u8, String)>,
}

#[derive(Deserialize)]
struct State {
    pc: u16,
    s: u8,
    a: u8,
    x: u8,
    y: u8,
    p: u8,
    ram: Vec<(u16, u8)>,
}

const DOCUMENTED_OPCODES: &[u8] = &[
    0x00, 0x01, 0x05, 0x06, 0x08, 0x09, 0x0a, 0x0d, 0x0e, 0x10, 0x11, 0x15, 0x16, 0x18, 0x19, 0x1d,
    0x1e, 0x20, 0x21, 0x24, 0x25, 0x26, 0x28, 0x29, 0x2a, 0x2c, 0x2d, 0x2e, 0x30, 0x31, 0x35, 0x36,
    0x38, 0x39, 0x3d, 0x3e, 0x40, 0x41, 0x45, 0x46, 0x48, 0x49, 0x4a, 0x4c, 0x4d, 0x4e, 0x50, 0x51,
    0x55, 0x56, 0x58, 0x59, 0x5d, 0x5e, 0x60, 0x61, 0x65, 0x66, 0x68, 0x69, 0x6a, 0x6c, 0x6d, 0x6e,
    0x70, 0x71, 0x75, 0x76, 0x78, 0x79, 0x7d, 0x7e, 0x81, 0x84, 0x85, 0x86, 0x88, 0x8a, 0x8c, 0x8d,
    0x8e, 0x90, 0x91, 0x94, 0x95, 0x96, 0x98, 0x99, 0x9a, 0x9d, 0xa0, 0xa1, 0xa2, 0xa4, 0xa5, 0xa6,
    0xa8, 0xa9, 0xaa, 0xac, 0xad, 0xae, 0xb0, 0xb1, 0xb4, 0xb5, 0xb6, 0xb8, 0xb9, 0xba, 0xbc, 0xbd,
    0xbe, 0xc0, 0xc1, 0xc4, 0xc5, 0xc6, 0xc8, 0xc9, 0xca, 0xcc, 0xcd, 0xce, 0xd0, 0xd1, 0xd5, 0xd6,
    0xd8, 0xd9, 0xdd, 0xde, 0xe0, 0xe1, 0xe4, 0xe5, 0xe6, 0xe8, 0xe9, 0xea, 0xec, 0xed, 0xee, 0xf0,
    0xf1, 0xf5, 0xf6, 0xf8, 0xf9, 0xfd, 0xfe,
];

#[test]
fn documented_opcodes_match_single_step_state_memory_and_bus_cycles() {
    check_variant(CpuVariant::Mos6502, "6502");
}

#[test]
fn ricoh_2a03_matches_nes_single_step_tests() {
    check_variant(CpuVariant::Ricoh2A03, "nes6502");
}

fn check_variant(variant: CpuVariant, suite: &str) {
    let data_directory = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/data/tom-harte-6502")
        .join(suite)
        .join("v1");

    for opcode in DOCUMENTED_OPCODES {
        let path = data_directory.join(format!("{opcode:02x}.json"));
        let file = File::open(&path).unwrap_or_else(|error| {
            panic!(
                "could not open {}: {error}; fetch the pinned test data first",
                path.display()
            )
        });
        let cases: Vec<TestCase> = serde_json::from_reader(BufReader::new(file))
            .unwrap_or_else(|error| panic!("could not parse {}: {error}", path.display()));

        for case in cases {
            assert_case(variant, *opcode, case);
        }
    }
}

fn assert_case(variant: CpuVariant, opcode: u8, case: TestCase) {
    let mut bus = TestBus::default();
    for (address, value) in &case.initial.ram {
        bus.memory[usize::from(*address)] = *value;
    }

    let mut cpu = Cpu6502::with_variant(variant);
    cpu.pc = case.initial.pc;
    cpu.sp = case.initial.s;
    cpu.a = case.initial.a;
    cpu.x = case.initial.x;
    cpu.y = case.initial.y;
    cpu.status = case.initial.p;

    let result = cpu
        .step(&mut bus)
        .unwrap_or_else(|error| panic!("{} ({opcode:02x}): {error:?}", case.name));

    assert_eq!(result.cycles as usize, case.cycles.len(), "{}", case.name);
    assert_eq!(cpu.pc, case.final_state.pc, "{}", case.name);
    assert_eq!(cpu.sp, case.final_state.s, "{}", case.name);
    assert_eq!(cpu.a, case.final_state.a, "{}", case.name);
    assert_eq!(cpu.x, case.final_state.x, "{}", case.name);
    assert_eq!(cpu.y, case.final_state.y, "{}", case.name);
    assert_eq!(cpu.status, case.final_state.p, "{}", case.name);

    for (address, value) in case.final_state.ram {
        assert_eq!(
            bus.memory[usize::from(address)],
            value,
            "{} at {address:#06x}",
            case.name
        );
    }

    let expected_accesses = case
        .cycles
        .into_iter()
        .map(|(address, value, access)| match access.as_str() {
            "read" => Access::Read(address, value),
            "write" => Access::Write(address, value),
            other => panic!("{} has unknown cycle kind {other}", case.name),
        })
        .collect::<Vec<_>>();
    assert_eq!(bus.accesses, expected_accesses, "{}", case.name);
}
