//! Execute LDA #$2A on a two-byte repeating bus.
use emulatorverse_core::Bus;
use emulatorverse_cpu6502::GeneratedCpu;

struct Program;
impl Bus for Program {
    fn read(&mut self, address: u16) -> u8 {
        [0xa9, 0x2a][usize::from(address & 1)]
    }
    fn write(&mut self, _: u16, _: u8) {
        unreachable!("this program only reads")
    }
}

fn main() {
    let mut cpu = GeneratedCpu::new();
    let result = cpu.step(&mut Program).unwrap();
    assert_eq!((cpu.a, cpu.pc, result.cycles), (42, 2, 2));
    println!("A={} PC={} cycles={}", cpu.a, cpu.pc, result.cycles);
}
