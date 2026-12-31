#![doc = include_str!("../README.md")]

mod memory;
pub use memory::{AddressRange, Ram, Rom};

/// The on-chip I/O port of the MOS 6510, exposed as a small machine-mapped
/// device. A machine decides which addresses select this port and supplies
/// the externally driven input pins.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Mos6510Port {
    data_direction: u8,
    output_latch: u8,
    input_pins: u8,
}

impl Mos6510Port {
    /// Read direction bits (even register) or the combined pin state (odd).
    pub fn read(&self, register: u8) -> u8 {
        match register & 1 {
            0 => self.data_direction,
            _ => {
                (self.output_latch & self.data_direction) | (self.input_pins & !self.data_direction)
            }
        }
    }

    /// Write the direction mask (even) or output latch (odd).
    pub fn write(&mut self, register: u8, value: u8) {
        match register & 1 {
            0 => self.data_direction = value,
            _ => self.output_latch = value,
        }
    }

    /// Set the external levels sampled on pins configured as inputs.
    pub fn set_input_pins(&mut self, value: u8) {
        self.input_pins = value;
    }

    /// Return the high outputs, masking out all inputs.
    pub fn output_pins(&self) -> u8 {
        self.output_latch & self.data_direction
    }
}

#[cfg(test)]
mod tests {
    use super::Mos6510Port;
    use emulatorverse_core::Bus;
    use emulatorverse_cpu6502::{CpuVariant, GeneratedCpu};

    struct Mos6510MachineBus {
        ram: [u8; 65536],
        port: Mos6510Port,
    }

    impl Default for Mos6510MachineBus {
        fn default() -> Self {
            Self {
                ram: [0; 65536],
                port: Mos6510Port::default(),
            }
        }
    }

    impl Bus for Mos6510MachineBus {
        fn read(&mut self, address: u16) -> u8 {
            match address {
                0 => self.port.read(0),
                1 => self.port.read(1),
                _ => self.ram[address as usize],
            }
        }

        fn write(&mut self, address: u16, value: u8) {
            match address {
                0 => self.port.write(0, value),
                1 => self.port.write(1, value),
                _ => self.ram[address as usize] = value,
            }
        }
    }

    #[test]
    fn port_reads_outputs_and_external_inputs_by_direction() {
        let mut port = Mos6510Port::default();
        port.set_input_pins(0b1010_0101);
        port.write(0, 0b0000_1111);
        port.write(1, 0b0000_1010);

        assert_eq!(port.read(1), 0b1010_1010);
        assert_eq!(port.output_pins(), 0b0000_1010);
    }

    #[test]
    fn mos_6510_cpu_accesses_its_port_through_the_machine_bus() {
        let mut cpu = GeneratedCpu::with_variant(CpuVariant::Mos6510);
        let mut bus = Mos6510MachineBus::default();
        cpu.pc = 0x8000;
        bus.ram[0x8000..0x8007].copy_from_slice(&[0xa9, 0x0f, 0x8d, 0x00, 0x00, 0x8d, 0x01]);
        bus.ram[0x8007] = 0x00;

        cpu.step(&mut bus).unwrap(); // LDA #$0f
        cpu.step(&mut bus).unwrap(); // STA $0000: configure low nibble as output
        cpu.a = 0x05;
        cpu.step(&mut bus).unwrap(); // STA $0001

        assert_eq!(bus.port.output_pins(), 0x05);
    }
}
