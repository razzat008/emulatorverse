use emulatorverse_devices::{AddressRange, Ram};

#[derive(Debug, PartialEq, Eq)]
/// Reason an iNES image could not be loaded.
pub enum LoadError {
    /// Missing iNES signature.
    InvalidHeader,
    /// Unsupported header variant, timing or mirroring.
    UnsupportedFormat,
    /// Mapper number has no implementation.
    UnsupportedMapper(u8),
    /// Bank counts do not fit the board.
    InvalidSize,
    /// Header or declared payload is incomplete.
    Truncated,
}

/// Validated board with PRG, CHR and mapper state.
pub struct Cartridge {
    mapper: u8,
    vertical: bool,
    prg: Vec<u8>,
    ram: Ram,
    chr: Vec<u8>,
    writable: bool,
    bank: usize,
}

impl Cartridge {
    /// Decode a complete NTSC iNES image for mapper 0, 2 or 3.
    pub fn load(data: &[u8]) -> Result<Self, LoadError> {
        let h = data.get(..16).ok_or(LoadError::Truncated)?;
        if &h[..4] != b"NES\x1a" {
            return Err(LoadError::InvalidHeader);
        }
        if h[7] & 15 != 0 || h[6] & 8 != 0 || h[9] & 1 != 0 {
            return Err(LoadError::UnsupportedFormat);
        }
        let mapper = (h[6] >> 4) | (h[7] & 0xf0);
        let valid = match mapper {
            0 => matches!(h[4], 1 | 2) && h[5] <= 1,
            2 => matches!(h[4], 2 | 4 | 8 | 16) && h[5] <= 1,
            3 => matches!(h[4], 1 | 2) && matches!(h[5], 1 | 2 | 4),
            _ => return Err(LoadError::UnsupportedMapper(mapper)),
        };
        if !valid || h[8] > 1 {
            return Err(LoadError::InvalidSize);
        }
        let mut ram = Ram::new(AddressRange::new(0x6000, 0x7fff), 8192);
        let mut start = 16;
        if h[6] & 4 != 0 {
            for (i, &byte) in data
                .get(16..528)
                .ok_or(LoadError::Truncated)?
                .iter()
                .enumerate()
            {
                ram.write(0x7000 + i as u16, byte);
            }
            start = 528;
        }
        let end = start + usize::from(h[4]) * 16384;
        let prg = data.get(start..end).ok_or(LoadError::Truncated)?.to_vec();
        let writable = h[5] == 0;
        let chr = if writable {
            vec![0; 8192]
        } else {
            data.get(end..end + usize::from(h[5]) * 8192)
                .ok_or(LoadError::Truncated)?
                .to_vec()
        };
        Ok(Self {
            mapper,
            vertical: h[6] & 1 != 0,
            prg,
            ram,
            chr,
            writable,
            bank: 0,
        })
    }

    pub(crate) fn read(&self, a: u16) -> u8 {
        if a < 0x8000 {
            return self.ram.read(a).unwrap_or(0);
        }
        let bank = if self.mapper == 2 {
            if a < 0xc000 {
                self.bank
            } else {
                self.prg.len() / 16384 - 1
            }
        } else {
            usize::from(a >= 0xc000)
        };
        self.prg[(bank * 16384 + usize::from(a & 0x3fff)) % self.prg.len()]
    }
    pub(crate) fn write(&mut self, a: u16, v: u8) {
        if a < 0x8000 {
            self.ram.write(a, v);
        } else if self.mapper != 0 {
            self.bank = usize::from(v);
        }
    }
    pub(crate) fn pattern(&self, a: u16) -> u8 {
        let bank = if self.mapper == 3 { self.bank } else { 0 };
        self.chr[(bank * 8192 + usize::from(a)) % self.chr.len()]
    }
    pub(crate) fn write_pattern(&mut self, a: u16, v: u8) {
        if self.writable {
            self.chr[usize::from(a)] = v;
        }
    }
    pub(crate) fn nametable(&self, a: u16) -> usize {
        let page = if self.vertical { a >> 10 } else { a >> 11 };
        usize::from((page & 1) * 1024 + (a & 1023))
    }
}
