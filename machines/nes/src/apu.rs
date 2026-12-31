use crate::Cartridge;

const LENGTH: [u8; 32] = [
    10, 254, 20, 2, 40, 4, 80, 6, 160, 8, 60, 10, 14, 12, 26, 14, 12, 16, 24, 18, 48, 20, 96, 22,
    192, 24, 72, 26, 16, 28, 32, 30,
];
const NOISE: [u16; 16] = [
    4, 8, 16, 32, 64, 96, 128, 160, 202, 254, 380, 508, 762, 1016, 2034, 4068,
];
const RATE: [u16; 16] = [
    428, 380, 340, 320, 286, 254, 226, 214, 190, 160, 142, 128, 106, 84, 72, 54,
];

#[derive(Default)]
struct Dmc {
    remaining: u16,
    address: u16,
    buffer: Option<u8>,
    shift: u8,
    bits: u8,
    silent: bool,
    output: u8,
    timer: u16,
    irq: bool,
}
impl Dmc {
    fn restart(&mut self, r: &[u8]) {
        self.address = 0xc000 + u16::from(r[18]) * 64;
        self.remaining = u16::from(r[19]) * 16 + 1;
    }
    fn tick(&mut self, r: &[u8], cart: &Cartridge) {
        if self.timer == 0 {
            self.timer = RATE[(r[16] & 15) as usize];
            if self.bits == 0 {
                self.bits = 8;
                self.silent = self.buffer.is_none();
                self.shift = self.buffer.take().unwrap_or(0);
            }
            if !self.silent {
                if self.shift & 1 == 1 && self.output <= 125 {
                    self.output += 2;
                }
                if self.shift & 1 == 0 && self.output >= 2 {
                    self.output -= 2;
                }
            }
            self.shift >>= 1;
            self.bits -= 1;
        }
        self.timer -= 1;
        if self.remaining > 0 && self.buffer.is_none() {
            self.buffer = Some(cart.read(self.address));
            self.address = self.address.wrapping_add(1) | 0x8000;
            self.remaining -= 1;
            if self.remaining == 0 {
                if r[16] & 64 != 0 {
                    self.restart(r);
                } else if r[16] & 128 != 0 {
                    self.irq = true;
                }
            }
        }
    }
}

#[derive(Default)]
pub(crate) struct Apu {
    regs: [u8; 24],
    length: [u8; 4],
    phase: [u8; 4],
    timer: [u16; 4],
    noise: u16,
    linear: u8,
    reload: bool,
    envelope: [u8; 4],
    divider: [u8; 4],
    start: [bool; 4],
    dmc: Dmc,
    frame: u32,
    reset: u8,
    five: bool,
    irq: bool,
    sample_clock: u32,
    pub samples: Vec<f32>,
}

impl Apu {
    pub fn irq(&self) -> bool {
        self.irq || self.dmc.irq
    }
    pub fn status(&mut self) -> u8 {
        let mut b = (u8::from(self.irq) << 6)
            | (u8::from(self.dmc.irq) << 7)
            | (u8::from(self.dmc.remaining > 0) << 4);
        self.irq = false;
        for (i, n) in self.length.iter().enumerate() {
            b |= u8::from(*n != 0) << i;
        }
        b
    }
    pub fn write(&mut self, r: usize, b: u8, odd: bool) {
        self.regs[r] = b;
        match r {
            3 | 7 | 11 | 15 => {
                let i = r / 4;
                if self.regs[21] & (1 << i) != 0 {
                    self.length[i] = LENGTH[(b >> 3) as usize];
                }
                if i < 2 {
                    self.phase[i] = 0;
                }
                if i == 2 {
                    self.reload = true;
                }
                self.start[i] = true;
            }
            16 if b & 128 == 0 => self.dmc.irq = false,
            17 => self.dmc.output = b & 127,
            21 => {
                for (i, n) in self.length.iter_mut().enumerate() {
                    if b & (1 << i) == 0 {
                        *n = 0;
                    }
                }
                if b & 16 == 0 {
                    self.dmc.remaining = 0;
                } else if self.dmc.remaining == 0 {
                    self.dmc.restart(&self.regs);
                }
                self.dmc.irq = false;
            }
            23 => {
                if b & 64 != 0 {
                    self.irq = false;
                }
                self.reset = if odd { 4 } else { 3 };
            }
            _ => {}
        }
    }
    fn quarter(&mut self) {
        if self.reload {
            self.linear = self.regs[8] & 127;
        } else {
            self.linear = self.linear.saturating_sub(1);
        }
        if self.regs[8] & 128 == 0 {
            self.reload = false;
        }
        for i in [0, 1, 3] {
            let control = self.regs[4 * i];
            if self.start[i] {
                self.start[i] = false;
                self.envelope[i] = 15;
                self.divider[i] = control & 15;
            } else if self.divider[i] == 0 {
                self.divider[i] = control & 15;
                if self.envelope[i] > 0 {
                    self.envelope[i] -= 1;
                } else if control & 32 != 0 {
                    self.envelope[i] = 15;
                }
            } else {
                self.divider[i] -= 1;
            }
        }
    }
    fn half(&mut self) {
        for i in 0..4 {
            if self.regs[4 * i] & if i == 2 { 128 } else { 32 } == 0 {
                self.length[i] = self.length[i].saturating_sub(1);
            }
        }
    }
    fn period(&self, i: usize) -> u16 {
        u16::from(self.regs[4 * i + 2]) + 256 * u16::from(self.regs[4 * i + 3] & 7)
    }
    fn volume(&self, i: usize) -> f32 {
        let c = self.regs[i * 4];
        f32::from(if self.length[i] == 0 {
            0
        } else if c & 16 != 0 {
            c & 15
        } else {
            self.envelope[i]
        })
    }
    fn mix(&self) -> f32 {
        let mut result = f32::from(self.dmc.output) * 0.002;
        for i in 0..2 {
            let duty = [1, 2, 4, 6][(self.regs[i * 4] >> 6) as usize];
            if self.period(i) >= 8 && self.phase[i] < duty {
                result += self.volume(i) * 0.012;
            }
        }
        if self.length[2] != 0 && self.linear != 0 {
            result += f32::from(self.phase[2].min(31 - self.phase[2])) * 0.012;
        }
        if self.noise & 1 == 0 {
            result += self.volume(3) * 0.008;
        }
        result
    }
    pub fn tick(&mut self, cart: &Cartridge) {
        self.frame += 1;
        if self.reset > 0 {
            self.reset -= 1;
            if self.reset == 0 {
                self.frame = 0;
                self.five = self.regs[23] & 128 != 0;
                if self.five {
                    self.quarter();
                    self.half();
                }
            }
        }
        let last = if self.five { 37281 } else { 29829 };
        if !self.five && (29828..=29830).contains(&self.frame) && self.regs[23] & 64 == 0 {
            self.irq = true;
        }
        if matches!(self.frame, 7457 | 14913 | 22371) || self.frame == last {
            self.quarter();
        }
        if self.frame == 14913 || self.frame == last {
            self.half();
        }
        if self.frame > last {
            self.frame = 0;
        }
        for i in 0..4 {
            if self.timer[i] == 0 {
                if i == 3 {
                    self.timer[i] = NOISE[(self.regs[14] & 15) as usize];
                    if self.noise == 0 {
                        self.noise = 1;
                    }
                    let tap = if self.regs[14] & 128 == 0 { 1 } else { 6 };
                    self.noise =
                        (self.noise >> 1) | (((self.noise ^ (self.noise >> tap)) & 1) << 14);
                } else {
                    self.timer[i] = (self.period(i) + 1) * if i == 2 { 1 } else { 2 };
                    if i != 2 || self.linear > 0 && self.length[2] != 0 {
                        self.phase[i] = (self.phase[i] + 1) % if i == 2 { 32 } else { 8 };
                    }
                }
            }
            self.timer[i] -= 1;
        }
        self.dmc.tick(&self.regs, cart);
        self.sample_clock += 44100;
        if self.sample_clock >= 1789773 {
            self.sample_clock -= 1789773;
            self.samples.push(self.mix());
        }
    }
}
