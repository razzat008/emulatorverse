use crate::Bus;

/// A processor that performs all its cycles through the supplied bus.
pub trait Processor {
    /// Failure reported by this CPU during execution.
    type Error;
    /// Execute one instruction or interrupt and return the number of bus accesses.
    fn step<B: Bus>(&mut self, bus: &mut B) -> Result<u64, Self::Error>;
}

/// A machine's device map. Implement bus accesses here and put periodic
/// work in `tick`, which the scheduler calls after each read or write.
pub trait Clocked: Bus {
    /// Advance peripherals by one CPU bus cycle, including repeated RDY reads.
    fn tick(&mut self);
}

/// A processor and its device map sharing a bus-cycle clock.
pub struct Machine<C, D> {
    /// CPU registers and execution state.
    pub cpu: C,
    /// Machine-specific memory, I/O and interrupt lines.
    pub devices: D,
    cycles: u64,
}

impl<C: Processor, D: Clocked> Machine<C, D> {
    /// Pair an initialized processor with a device map at cycle zero.
    pub fn new(cpu: C, devices: D) -> Self {
        Self {
            cpu,
            devices,
            cycles: 0,
        }
    }

    /// Number of scheduled bus cycles since construction.
    pub fn cycles(&self) -> u64 {
        self.cycles
    }

    /// Check a device condition before stepping and at instruction boundaries.
    /// Returns false when the cycle budget runs out. The final instruction
    /// may cross the budget; a device holding RDY must eventually release it.
    pub fn run_until(&mut self, budget: u64, done: impl Fn(&D) -> bool) -> Result<bool, C::Error> {
        let start = self.cycles;
        while !done(&self.devices) {
            if self.cycles - start >= budget {
                return Ok(false);
            }
            self.step()?;
        }
        Ok(true)
    }

    /// Execute one instruction or interrupt, including any stalled reads.
    pub fn step(&mut self) -> Result<u64, C::Error> {
        let start = self.cycles;
        let elapsed = self.cpu.step(&mut Scheduler {
            devices: &mut self.devices,
            cycles: &mut self.cycles,
        })?;
        debug_assert_eq!(self.cycles - start, elapsed);
        Ok(elapsed)
    }
}

struct Scheduler<'a, D> {
    devices: &'a mut D,
    cycles: &'a mut u64,
}

impl<D: Clocked> Scheduler<'_, D> {
    fn tick(&mut self) {
        self.devices.tick();
        *self.cycles += 1;
    }
}

impl<D: Clocked> Bus for Scheduler<'_, D> {
    fn read(&mut self, address: u16) -> u8 {
        let value = self.devices.read(address);
        self.tick();
        value
    }

    fn write(&mut self, address: u16, value: u8) {
        self.devices.write(address, value);
        self.tick();
    }

    fn nmi_pending(&mut self) -> bool {
        self.devices.nmi_pending()
    }

    fn irq_asserted(&self) -> bool {
        self.devices.irq_asserted()
    }

    fn rdy(&self) -> bool {
        self.devices.rdy()
    }
}
