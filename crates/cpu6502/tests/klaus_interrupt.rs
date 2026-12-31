use std::fs;
use std::path::PathBuf;

use emulatorverse_core::Bus;
use emulatorverse_cpu6502::GeneratedCpu as Cpu6502;

const FEEDBACK_PORT: u16 = 0xbffc;
const IRQ_BIT: u8 = 1 << 0;
const NMI_BIT: u8 = 1 << 1;
const SUCCESS_TRAP: u16 = 0x06f5;

struct InterruptBus {
    memory: Vec<u8>,
    feedback: u8,
    irq_asserted: bool,
    nmi_pending: bool,
}

impl Default for InterruptBus {
    fn default() -> Self {
        Self {
            memory: vec![0; 65_536],
            feedback: 0,
            irq_asserted: false,
            nmi_pending: false,
        }
    }
}

impl Bus for InterruptBus {
    fn read(&mut self, address: u16) -> u8 {
        if address == FEEDBACK_PORT {
            self.feedback
        } else {
            self.memory[usize::from(address)]
        }
    }

    fn write(&mut self, address: u16, value: u8) {
        if address == FEEDBACK_PORT {
            let nmi_was_asserted = self.feedback & NMI_BIT != 0;
            self.feedback = value;
            self.irq_asserted = value & IRQ_BIT != 0;
            if !nmi_was_asserted && value & NMI_BIT != 0 {
                self.nmi_pending = true;
            }
        } else {
            self.memory[usize::from(address)] = value;
        }
    }

    fn nmi_pending(&mut self) -> bool {
        std::mem::take(&mut self.nmi_pending)
    }

    fn irq_asserted(&self) -> bool {
        self.irq_asserted
    }
}

#[test]
fn klaus_interrupt_test_reaches_success_trap() {
    let image_path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/data/klaus-functional/6502_interrupt_test.hex");
    let hex = fs::read_to_string(&image_path).unwrap_or_else(|error| {
        panic!(
            "could not open {}: {error}; prepare the Klaus interrupt test first",
            image_path.display()
        )
    });
    let mut bus = InterruptBus::default();
    load_intel_hex(&mut bus.memory, &hex);
    let mut cpu = Cpu6502::new();
    cpu.pc = 0x0400;

    for _ in 0..20_000_000 {
        if cpu.pc == SUCCESS_TRAP {
            return;
        }
        cpu.step(&mut bus)
            .unwrap_or_else(|error| panic!("interrupt test failed: {error:?}"));
    }

    panic!(
        "interrupt test did not reach success trap; stopped at PC {:#06x}",
        cpu.pc
    );
}

fn load_intel_hex(memory: &mut [u8], source: &str) {
    let mut upper_address = 0_u32;
    for line in source.lines() {
        let record = line
            .strip_prefix(':')
            .unwrap_or_else(|| panic!("invalid Intel HEX record: {line}"));
        let bytes = record
            .as_bytes()
            .as_chunks::<2>()
            .0
            .iter()
            .map(|pair| {
                let text = std::str::from_utf8(pair).expect("record must be ASCII");
                u8::from_str_radix(text, 16).expect("record must contain hexadecimal bytes")
            })
            .collect::<Vec<_>>();
        let length = usize::from(bytes[0]);
        let address = u16::from_be_bytes([bytes[1], bytes[2]]);
        let record_type = bytes[3];
        assert_eq!(bytes.len(), length + 5, "invalid Intel HEX record length");

        match record_type {
            0x00 => {
                let start = upper_address + u32::from(address);
                for (offset, value) in bytes[4..4 + length].iter().enumerate() {
                    let destination =
                        usize::try_from(start + offset as u32).expect("address must fit in memory");
                    memory[destination] = *value;
                }
            }
            0x01 => break,
            0x04 => {
                upper_address = u32::from(u16::from_be_bytes([bytes[4], bytes[5]])) << 16;
            }
            other => panic!("unsupported Intel HEX record type {other:#04x}"),
        }
    }
}
