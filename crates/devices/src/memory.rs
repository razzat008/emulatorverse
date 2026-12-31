/// Inclusive CPU address window. Devices can mirror inside a larger window.
#[derive(Clone, Copy)]
pub struct AddressRange {
    start: u16,
    end: u16,
    ignored: u16,
}

impl AddressRange {
    /// Select `start..=end`. Panics if `end` precedes `start`.
    pub const fn new(start: u16, end: u16) -> Self {
        assert!(start <= end);
        Self {
            start,
            end,
            ignored: 0,
        }
    }

    /// Ignore unconnected address lines before decoding the window.
    /// For example, ignoring A8 maps `$0180` to `$0080`.
    pub const fn ignoring(mut self, bits: u16) -> Self {
        self.ignored |= bits;
        self
    }

    /// Return the decoded byte offset or `None` for an unselected address.
    pub fn offset(self, address: u16) -> Option<usize> {
        let address = address & !self.ignored;
        (self.start..=self.end)
            .contains(&address)
            .then(|| usize::from(address - self.start))
    }
}

/// Zero-filled RAM, mirrored every `size` bytes within its window.
pub struct Ram {
    range: AddressRange,
    bytes: Box<[u8]>,
}

impl Ram {
    /// Allocate `size` zero bytes. Panics for a zero-sized device.
    pub fn new(range: AddressRange, size: usize) -> Self {
        assert!(size > 0);
        Self {
            range,
            bytes: vec![0; size].into_boxed_slice(),
        }
    }

    /// Read a mirrored byte or return `None` outside this device's window.
    pub fn read(&self, address: u16) -> Option<u8> {
        self.range
            .offset(address)
            .map(|i| self.bytes[i % self.bytes.len()])
    }

    /// Returns whether the address selected this RAM.
    pub fn write(&mut self, address: u16, value: u8) -> bool {
        let Some(i) = self.range.offset(address) else {
            return false;
        };
        let index = i % self.bytes.len();
        self.bytes[index] = value;
        true
    }
}

/// Read-only bytes mirrored across the selected window.
pub struct Rom {
    range: AddressRange,
    bytes: Box<[u8]>,
}

impl Rom {
    /// Map a nonempty image. Panics if the image is empty.
    pub fn new(range: AddressRange, image: impl Into<Box<[u8]>>) -> Self {
        let bytes = image.into();
        assert!(!bytes.is_empty());
        Self { range, bytes }
    }

    /// Read a mirrored byte or return `None` outside this device's window.
    pub fn read(&self, address: u16) -> Option<u8> {
        self.range
            .offset(address)
            .map(|i| self.bytes[i % self.bytes.len()])
    }
}
