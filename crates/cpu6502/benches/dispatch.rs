//! Compare the two interpreters with identical instructions and RAM.
use emulatorverse_core::Bus;
use emulatorverse_cpu6502::GeneratedCpu;
use emulatorverse_cpu6502_reference::Cpu6502;
use std::{hint::black_box, time::Instant};

struct Memory([u8; 65536]);
impl Bus for Memory {
    fn read(&mut self, a: u16) -> u8 {
        self.0[a as usize]
    }
    fn write(&mut self, a: u16, v: u8) {
        self.0[a as usize] = v;
    }
}

fn sample(mut step: impl FnMut(&mut Memory) -> u64, loops: u64) -> f64 {
    let mut ram = Memory([0; 65536]);
    // INX; STX $10; LDA $10; EOR #$55; JMP $0000
    ram.0[..10].copy_from_slice(&[0xe8, 0x86, 0x10, 0xa5, 0x10, 0x49, 0x55, 0x4c, 0, 0]);
    let start = Instant::now();
    let mut cycles = 0;
    for _ in 0..loops * 5 {
        cycles += step(black_box(&mut ram));
    }
    let elapsed = start.elapsed().as_secs_f64();
    assert_eq!(cycles, 13 * loops);
    assert_eq!(ram.0[16], loops as u8);
    elapsed
}

fn generated(loops: u64) -> f64 {
    let mut cpu = GeneratedCpu::new();
    sample(|ram| cpu.step(ram).unwrap().cycles, loops)
}
fn reference(loops: u64) -> f64 {
    let mut cpu = Cpu6502::new();
    sample(|ram| cpu.step(ram).unwrap().cycles, loops)
}

fn main() {
    const LOOPS: u64 = 1_000_000;
    generated(100_000);
    reference(100_000);
    let mut samples = [Vec::with_capacity(9), Vec::with_capacity(9)];
    for i in 0..9 {
        for j in [i % 2, 1 - i % 2] {
            samples[j].push([generated, reference][j](LOOPS));
        }
    }
    for (name, mut times) in ["generated", "reference"].into_iter().zip(samples) {
        times.sort_by(f64::total_cmp);
        println!(
            "{name}: median {:.3} ms (range {:.3}–{:.3}), {:.2} M instructions/s, {:.2} M cycles/s",
            times[4] * 1000.,
            times[0] * 1000.,
            times[8] * 1000.,
            5. / times[4],
            13. / times[4]
        );
    }
}
