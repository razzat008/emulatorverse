#![doc = include_str!("../README.md")]

mod machine;
pub use machine::{Clocked, Machine, Processor};

/// A machine bus used by a 6502 CPU.
///
/// Each read or write call advances one bus cycle. The bus returns the byte
/// visible to the CPU, including any machine-specific open-bus behavior.
/// During a read cycle, the CPU repeats the read at the same address while
/// [`Bus::rdy`] is false; write cycles are not stalled by RDY.
///
/// IRQ is level-sensitive and NMI is edge-sensitive on NMOS 6502 systems.
/// See Garth Wilson, <https://www.6502.org/tutorials/interrupts.html>.
pub trait Bus {
    /// Read one byte, advancing the machine by one bus cycle.
    fn read(&mut self, address: u16) -> u8;

    /// Write one byte, advancing the machine by one bus cycle.
    fn write(&mut self, address: u16, value: u8);

    /// Consume one latched NMI edge, if one is pending.
    fn nmi_pending(&mut self) -> bool {
        false
    }

    /// Return whether the IRQ line is currently asserted.
    fn irq_asserted(&self) -> bool {
        false
    }

    /// Return whether the CPU may complete its current read cycle.
    fn rdy(&self) -> bool {
        true
    }
}
