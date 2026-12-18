use std::fs;
use std::path::PathBuf;

use emulatorverse_core::Bus;
use emulatorverse_cpu6502::GeneratedCpu as Cpu6502;

struct FlatBus {
    memory: Vec<u8>,
}

impl Bus for FlatBus {
    fn read(&mut self, address: u16) -> u8 {
        self.memory[usize::from(address)]
    }

    fn write(&mut self, address: u16, value: u8) {
        self.memory[usize::from(address)] = value;
    }
}

#[test]
fn klaus_6502_functional_test_reaches_success_trap() {
    let binary = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/data/klaus-functional/bin_files/6502_functional_test.bin");
    let image = fs::read(&binary).unwrap_or_else(|error| {
        panic!(
            "could not open {}: {error}; fetch the pinned test data first",
            binary.display()
        )
    });
    assert_eq!(image.len(), 65_536, "unexpected functional-test image size");

    let mut bus = FlatBus { memory: image };
    let mut cpu = Cpu6502::new();
    cpu.pc = 0x0400;

    for _ in 0..500_000_000 {
        if cpu.pc == 0x3469 {
            return;
        }
        cpu.step(&mut bus)
            .unwrap_or_else(|error| panic!("functional test failed: {error:?}"));
    }

    panic!(
        "functional test did not reach success trap; stopped at PC {:#06x}",
        cpu.pc
    );
}
