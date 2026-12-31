# emulatorverse-codegen

Internal build tool for `emulatorverse-cpu6502`. It generates Rust dispatch
methods and variant feature lookups for the corresponding CPU implementation.
The generated methods depend on private CPU helpers. Keep the parser, generator,
and generated core on matching releases.

```rust
use emulatorverse_spec::{parse, SPEC_6502};
let model = parse("6502.spec", SPEC_6502).unwrap();
let rust = emulatorverse_codegen::generate_bootstrap(&model).unwrap();
assert!(rust.contains("0xa9 =>"));
```

License: MIT.
