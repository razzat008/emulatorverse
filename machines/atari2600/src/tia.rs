/// Visible color clocks per scanline.
pub const WIDTH: usize = 160;
/// Maximum active lines retained per frame.
pub const HEIGHT: usize = 192;
const BLANK: usize = 68;

pub(crate) struct Tia {
    pub frame: u64,
    pub front: Vec<u8>,
    back: Vec<u8>,
    beam: usize,
    row: usize,
    active_line: bool,
    synced: bool,
    sync: bool,
    blank: bool,
    pub waiting: bool,
    reflect: bool,
    field: [u8; 3],
    foreground: u8,
    background: u8,
}

impl Default for Tia {
    fn default() -> Self {
        Self {
            frame: 0,
            front: vec![0; WIDTH * HEIGHT],
            back: vec![0; WIDTH * HEIGHT],
            beam: 0,
            row: 0,
            active_line: false,
            synced: false,
            sync: false,
            blank: false,
            waiting: false,
            reflect: false,
            field: [0; 3],
            foreground: 0,
            background: 0,
        }
    }
}

impl Tia {
    pub fn write(&mut self, r: u16, b: u8) {
        match r {
            0 => {
                let sync = b & 2 != 0;
                if sync && !self.sync {
                    if self.synced {
                        std::mem::swap(&mut self.front, &mut self.back);
                        self.frame += 1;
                    }
                    self.synced = true;
                    self.back.fill(0);
                    self.row = 0;
                    self.active_line = false;
                }
                self.sync = sync;
            }
            1 => self.blank = b & 2 != 0,
            2 => self.waiting = true,
            8 => self.foreground = b & 0xfe,
            9 => self.background = b & 0xfe,
            10 => self.reflect = b & 1 != 0,
            13..=15 => self.field[usize::from(r - 13)] = b,
            _ => {}
        }
    }
    fn color(&self, x: usize) -> u8 {
        // PF0 shifts bits 4..7, PF1 shifts 7..0, PF2 shifts 0..7.
        let cell = x / 4;
        let i = if self.reflect && cell >= 20 {
            39 - cell
        } else {
            cell % 20
        };
        let set = match i {
            0..=3 => self.field[0] & (16 << i),
            4..=11 => self.field[1] & (128 >> (i - 4)),
            _ => self.field[2] & (1 << (i - 12)),
        };
        if set != 0 {
            self.foreground
        } else {
            self.background
        }
    }
    pub fn clock(&mut self) {
        if self.beam >= BLANK && !self.sync && !self.blank && self.row < HEIGHT {
            let x = self.beam - BLANK;
            self.back[self.row * WIDTH + x] = self.color(x);
            self.active_line = true;
        }
        self.beam += 1;
        if self.beam == BLANK + WIDTH {
            self.beam = 0;
            self.waiting = false;
            if self.active_line {
                self.row += 1;
            }
            self.active_line = false;
        }
    }
}
