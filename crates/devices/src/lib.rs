//! Reusable devices for 6502-family machines.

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
    pub fn read(&self, register: u8) -> u8 {
        match register & 1 {
            0 => self.data_direction,
            _ => {
                (self.output_latch & self.data_direction) | (self.input_pins & !self.data_direction)
            }
        }
    }

    pub fn write(&mut self, register: u8, value: u8) {
        match register & 1 {
            0 => self.data_direction = value,
            _ => self.output_latch = value,
        }
    }

    pub fn set_input_pins(&mut self, value: u8) {
        self.input_pins = value;
    }

    pub fn output_pins(&self) -> u8 {
        self.output_latch & self.data_direction
    }
}

#[cfg(test)]
mod tests {
    use super::Mos6510Port;

    #[test]
    fn port_reads_outputs_and_external_inputs_by_direction() {
        let mut port = Mos6510Port::default();
        port.set_input_pins(0b1010_0101);
        port.write(0, 0b0000_1111);
        port.write(1, 0b0000_1010);

        assert_eq!(port.read(1), 0b1010_1010);
        assert_eq!(port.output_pins(), 0b0000_1010);
    }
}
