//! Readable reference implementation of the 6502 CPU.

mod cpu;

pub use cpu::{
    Cpu6502, CpuError, StepResult, FLAG_BREAK, FLAG_CARRY, FLAG_DECIMAL, FLAG_INTERRUPT_DISABLE,
    FLAG_NEGATIVE, FLAG_OVERFLOW, FLAG_UNUSED, FLAG_ZERO,
};
