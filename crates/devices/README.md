# emulatorverse-devices

Building blocks for 6502 machine buses. `Ram` and `Rom` map bytes into
inclusive windows and return `None` outside the selected address range.
`Mos6510Port` models the direction register and pin levels of a 6510 port.

```rust
use emulatorverse_devices::{AddressRange, Ram};
let mut ram = Ram::new(AddressRange::new(0, 0x1fff), 2048);
assert!(ram.write(0x0010, 42));
assert_eq!(ram.read(0x0810), Some(42));
assert_eq!(ram.read(0x2000), None);
```

License: MIT.
