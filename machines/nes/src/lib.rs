//! NTSC NES with a 2A03, scanline video and 44.1 kHz mono audio.
mod apu;
mod cartridge;
mod ppu;
mod scoop;
pub use cartridge::{Cartridge, LoadError};
use emulatorverse_core::{Bus, Clocked, Machine};
use emulatorverse_cpu6502::{CpuError, CpuVariant, GeneratedCpu};
use emulatorverse_devices::{AddressRange, Ram};
pub use ppu::{Ppu, HEIGHT, WIDTH};
pub use scoop::demo;

/// A scheduled 2A03 with the NTSC NES bus.
pub type Nes = Machine<GeneratedCpu, Devices>;

/// Load a supported iNES image and start at its reset vector.
pub fn boot(image: &[u8]) -> Result<Nes, LoadError> {
    let cart = Cartridge::load(image)?;
    let cpu = GeneratedCpu::with_variant_and_undocumented(CpuVariant::Ricoh2A03, true)
        .with_reset_vector(|a| cart.read(a));
    Ok(Machine::new(
        cpu,
        Devices {
            cart,
            ram: Ram::new(AddressRange::new(0, 0x1fff), 2048),
            ppu: Ppu::new(),
            apu: Default::default(),
            odd: true,
            controllers: [0; 2],
            shift: [0; 2],
            strobe: false,
            dma: None,
            stalled: false,
            open: 0,
        },
    ))
}

/// Execute through the start of the next vertical blank.
pub fn run_frame(nes: &mut Nes) -> Result<(), CpuError> {
    let frame = nes.devices.ppu.frame;
    while nes.devices.ppu.frame == frame {
        nes.step()?;
    }
    Ok(())
}

struct Dma {
    page: u16,
    left: u16,
    latch: u8,
}

/// NES memory, cartridge, video, audio, DMA and controllers.
pub struct Devices {
    cart: Cartridge,
    ram: Ram,
    /// Video timing and indexed framebuffer.
    pub ppu: Ppu,
    apu: apu::Apu,
    /// Controller bits, low to high: A B Select Start Up Down Left Right.
    pub controllers: [u8; 2],
    shift: [u8; 2],
    strobe: bool,
    odd: bool,
    dma: Option<Dma>,
    stalled: bool,
    open: u8,
}
impl Devices {
    /// Inspect CPU or cartridge RAM without driving the bus.
    pub fn peek_ram(&self, a: u16) -> u8 {
        self.ram.read(a).unwrap_or_else(|| self.cart.read(a))
    }
    /// Drain pending mono samples at 44.1 kHz.
    pub fn take_audio(&mut self) -> Vec<f32> {
        std::mem::take(&mut self.apu.samples)
    }
    fn mapped_read(&mut self, a: u16) -> u8 {
        match a {
            0..=0x1fff => self.ram.read(a).unwrap(),
            0x2000..=0x3fff => self.ppu.register(&self.cart, a & 7),
            0x4015 => self.apu.status(),
            0x4016 | 0x4017 => {
                let i = (a & 1) as usize;
                if self.strobe {
                    self.shift[i] = self.controllers[i];
                }
                let b = self.shift[i] & 1;
                self.shift[i] = (self.shift[i] >> 1) | 128;
                (self.open & 0xe0) | b
            }
            0x6000..=0xffff => self.cart.read(a),
            _ => self.open,
        }
    }
}
impl Bus for Devices {
    fn read(&mut self, a: u16) -> u8 {
        // RDY repeats the CPU read until the halt, optional alignment cycle
        // and 256 alternating source reads / OAM writes have completed.
        self.stalled = self.dma.is_some();
        if let Some(mut dma) = self.dma.take() {
            if dma.left <= 512 {
                if dma.left % 2 == 0 {
                    dma.latch = self.mapped_read(dma.page + (256 - dma.left / 2));
                } else {
                    self.ppu.write(&mut self.cart, 4, dma.latch);
                }
            }
            dma.left -= 1;
            if dma.left > 0 {
                self.dma = Some(dma);
            }
        } else {
            self.open = self.mapped_read(a);
        }
        self.open
    }
    fn write(&mut self, a: u16, b: u8) {
        self.open = b;
        match a {
            0..=0x1fff => {
                self.ram.write(a, b);
            }
            0x2000..=0x3fff => self.ppu.write(&mut self.cart, a & 7, b),
            0x4014 => {
                self.dma = Some(Dma {
                    page: u16::from(b) << 8,
                    left: 513 + u16::from(self.odd),
                    latch: 0,
                })
            }
            0x4016 => {
                if self.strobe || b & 1 != 0 {
                    self.shift = self.controllers;
                }
                self.strobe = b & 1 != 0;
            }
            0x4000..=0x4017 => self.apu.write((a & 31) as usize, b, self.odd),
            0x6000..=0xffff => self.cart.write(a, b),
            _ => {}
        }
    }
    fn rdy(&self) -> bool {
        !self.stalled
    }
    fn irq_asserted(&self) -> bool {
        self.apu.irq()
    }
    fn nmi_pending(&mut self) -> bool {
        std::mem::take(&mut self.ppu.nmi)
    }
}
impl Clocked for Devices {
    fn tick(&mut self) {
        self.odd = !self.odd;
        self.apu.tick(&self.cart);
        for _ in 0..3 {
            self.ppu.tick(&self.cart);
        }
    }
}
