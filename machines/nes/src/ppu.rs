use crate::Cartridge;

/// Visible pixels per row.
pub const WIDTH: usize = 256;
/// Visible scanlines per frame.
pub const HEIGHT: usize = 240;

/// Scanline renderer and CPU-visible PPU register state.
pub struct Ppu {
    /// Number of vertical blanks entered.
    pub frame: u64,
    /// Row-major palette indices, updated during visible scanlines.
    pub pixels: Vec<u8>,
    /// Current NTSC scanline (0 through 261).
    pub scanline: u16,
    /// Current horizontal PPU clock.
    pub dot: u16,
    ctrl: u8,
    mask: u8,
    status: u8,
    latch: u8,
    buffer: u8,
    oam: [u8; 256],
    oam_addr: u8,
    v: u16,
    t: u16,
    fine: u8,
    second: bool,
    names: [u8; 2048],
    palette: [u8; 32],
    hit: u16,
    suppress: bool,
    skip: bool,
    nmi_delay: u8,
    pub(crate) nmi: bool,
}

impl Ppu {
    pub(crate) fn new() -> Self {
        Self {
            frame: 0,
            pixels: vec![0; WIDTH * HEIGHT],
            scanline: 0,
            dot: 21,
            ctrl: 0,
            mask: 0,
            status: 0,
            latch: 0,
            buffer: 0,
            oam: [255; 256],
            oam_addr: 0,
            v: 0,
            t: 0,
            fine: 0,
            second: false,
            names: [0; 2048],
            palette: [0; 32],
            hit: 0,
            suppress: false,
            skip: false,
            nmi_delay: 0,
            nmi: false,
        }
    }
    fn palette_index(a: u16) -> usize {
        usize::from(if a & 3 == 0 { a & 15 } else { a & 31 })
    }
    fn read(&self, cart: &Cartridge, a: u16) -> u8 {
        match a {
            0..=0x1fff => cart.pattern(a),
            0x2000..=0x3eff => self.names[cart.nametable(a)],
            _ => self.palette[Self::palette_index(a)] & if self.mask & 1 == 0 { 63 } else { 0x30 },
        }
    }
    fn advance(&mut self) {
        self.v = (self.v + if self.ctrl & 4 == 0 { 1 } else { 32 }) & 0x7fff;
    }
    pub(crate) fn register(&mut self, cart: &Cartridge, r: u16) -> u8 {
        self.latch = match r {
            2 => {
                let status = self.status | (self.latch & 31);
                if self.scanline == 241 && self.dot == 0 {
                    self.suppress = true;
                }
                self.status &= !128;
                self.second = false;
                status
            }
            4 => self.oam[self.oam_addr as usize],
            7 => {
                let a = self.v & 0x3fff;
                let value = if a >= 0x3f00 {
                    self.read(cart, a) | (self.latch & 0xc0)
                } else {
                    self.buffer
                };
                self.buffer = self.read(cart, if a >= 0x3f00 { a - 4096 } else { a });
                self.advance();
                value
            }
            _ => self.latch,
        };
        self.latch
    }
    pub(crate) fn write(&mut self, cart: &mut Cartridge, r: u16, b: u8) {
        self.latch = b;
        let value = u16::from(b);
        match r {
            0 => {
                if b & !self.ctrl & self.status & 128 != 0 {
                    self.nmi_delay = 1;
                }
                self.ctrl = b;
                self.t = (self.t & !0xc00) | ((value & 3) << 10);
            }
            1 => self.mask = b,
            3 => self.oam_addr = b,
            4 => {
                self.oam[self.oam_addr as usize] = b;
                self.oam_addr = self.oam_addr.wrapping_add(1);
            }
            5 => {
                if self.second {
                    self.t = (self.t & 0xc1f) | ((value & 248) << 2) | ((value & 7) << 12);
                } else {
                    self.t = (self.t & !31) | (value >> 3);
                    self.fine = b & 7;
                }
                self.second = !self.second;
            }
            6 => {
                if self.second {
                    self.t = (self.t & 0x7f00) | value;
                    self.v = self.t;
                } else {
                    self.t = (self.t & 255) | ((value & 63) << 8);
                }
                self.second = !self.second;
            }
            7 => {
                let a = self.v & 0x3fff;
                match a {
                    0..=0x1fff => cart.write_pattern(a, b),
                    0x2000..=0x3eff => self.names[cart.nametable(a)] = b,
                    _ => self.palette[Self::palette_index(a)] = b & 63,
                }
                self.advance();
            }
            _ => {}
        }
    }
    pub(crate) fn tick(&mut self, cart: &Cartridge) {
        self.dot += 1;
        let rendering = self.mask & 24 != 0;
        if self.scanline == 261 && self.dot == 338 {
            self.skip = self.frame % 2 == 1 && rendering;
        }
        if self.dot == 341 || (self.scanline == 261 && self.skip && self.dot == 340) {
            self.dot = 0;
            self.scanline = (self.scanline + 1) % 262;
        }
        match (self.scanline, self.dot) {
            (241, 1) => {
                self.frame += 1;
                if !self.suppress {
                    self.status |= 128;
                    if self.ctrl & 128 != 0 {
                        self.nmi_delay = 3;
                    }
                }
                self.suppress = false;
            }
            (261, 1) => self.status = 0,
            (261, 280..=304) if rendering => self.v = self.t,
            (0..=239, 1) => self.render(cart),
            (0..=239, 256) if rendering => self.increment_y(),
            (0..=239, 257) if rendering => self.v = (self.v & !0x41f) | (self.t & 0x41f),
            _ => {}
        }
        if self.nmi_delay > 0 {
            self.nmi_delay -= 1;
            if self.nmi_delay == 0 && self.status & self.ctrl & 128 != 0 {
                self.nmi = true;
            }
        }
        if self.scanline < 240 && self.hit != 0 && self.hit == self.dot {
            self.status |= 64;
        }
    }
    fn increment_y(&mut self) {
        if self.v & 0x7000 != 0x7000 {
            self.v += 4096;
            return;
        }
        self.v &= 0xfff;
        match (self.v >> 5) & 31 {
            29 => self.v = (self.v & !0x3e0) ^ 0x800,
            31 => self.v &= !0x3e0,
            _ => self.v += 32,
        }
    }
    fn pattern(cart: &Cartridge, addr: u16, x: u8) -> u8 {
        let shift = 7 - x;
        ((cart.pattern(addr) >> shift) & 1) | (((cart.pattern(addr + 8) >> shift) & 1) << 1)
    }
    fn render(&mut self, cart: &Cartridge) {
        self.hit = 0;
        let y = self.scanline as usize;
        let mut bg = [0u8; WIDTH];
        let mut line = [0u8; WIDTH];
        for x in 0..WIDTH {
            if self.mask & 8 != 0 && (x >= 8 || self.mask & 2 != 0) {
                let px = x as u16 + u16::from(self.fine);
                let col = (self.v & 31) + (px >> 3);
                let v = ((self.v & !31) | (col & 31)) ^ ((col & 32) << 5);
                let tile = self.read(cart, 0x2000 | (v & 0xfff));
                let attr = self.read(
                    cart,
                    0x23c0 | (v & 0xc00) | ((v >> 4) & 56) | ((v >> 2) & 7),
                );
                let group = (attr >> (((v >> 4) & 4) | (v & 2))) & 3;
                let addr = (u16::from(self.ctrl & 16) << 8) + u16::from(tile) * 16 + (v >> 12);
                let color = Self::pattern(cart, addr, (px & 7) as u8);
                if color != 0 {
                    bg[x] = group * 4 + color;
                }
            }
            line[x] = self.read(cart, 0x3f00 + u16::from(bg[x]));
        }
        if self.mask & 16 != 0 {
            let height = if self.ctrl & 32 == 0 { 8 } else { 16 };
            let mut count = 0;
            let mut occupied = [false; WIDTH];
            for (index, sprite) in self.oam.as_chunks::<4>().0.iter().enumerate() {
                let top = usize::from(sprite[0]) + 1;
                if !(top..top + height).contains(&y) {
                    continue;
                }
                count += 1;
                if count > 8 {
                    self.status |= 32;
                    break;
                }
                let attr = sprite[2];
                let mut row = y - top;
                if attr & 128 != 0 {
                    row = height - 1 - row;
                }
                let tile = u16::from(sprite[1]);
                let base = if height == 16 {
                    (tile & 1) * 4096 + (tile & 254) * 16
                } else {
                    u16::from(self.ctrl & 8) * 512 + tile * 16
                };
                let addr = base + (row % 8 + row / 8 * 16) as u16;
                for col in 0..8 {
                    let x = usize::from(sprite[3]) + col;
                    if x >= WIDTH || occupied[x] || x < 8 && self.mask & 4 == 0 {
                        continue;
                    }
                    let color =
                        Self::pattern(cart, addr, if attr & 64 == 0 { col } else { 7 - col } as u8);
                    if color == 0 {
                        continue;
                    }
                    occupied[x] = true;
                    if index == 0 && bg[x] != 0 && x < 255 && self.hit == 0 {
                        self.hit = x as u16 + 1;
                    }
                    if attr & 32 == 0 || bg[x] == 0 {
                        line[x] = self.read(cart, 0x3f10 + u16::from((attr & 3) * 4 + color));
                    }
                }
            }
        }
        self.pixels[y * WIDTH..(y + 1) * WIDTH].copy_from_slice(&line);
    }
}
