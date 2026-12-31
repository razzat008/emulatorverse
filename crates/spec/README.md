# emulatorverse-spec

Internal build-time parser for the Emulatorverse CPU description language.
`SPEC_6502` contains the source distributed with this crate. Parse errors
include the source name, line and column. The text format and model may
change between releases.

```rust
use emulatorverse_spec::{parse, SPEC_6502};
let cpu = parse("6502.spec", SPEC_6502).unwrap();
assert_eq!(cpu.opcodes.len(), 151);
assert_eq!(cpu.variant_features("2a03").unwrap()["decimal"], "false");
```

See the [format reference](https://github.com/razzat008/emulatorverse/blob/master/docs/spec-format.md).

License: MIT.
