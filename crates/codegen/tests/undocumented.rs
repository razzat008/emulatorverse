use std::path::PathBuf;

use emulatorverse_codegen::{generate_bootstrap, generate_bootstrap_with_undocumented};

fn spec() -> emulatorverse_spec::CpuSpec {
    let workspace = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    emulatorverse_spec::parse_file(workspace.join("specs/6502.spec")).unwrap()
}

#[test]
fn base_generator_excludes_undocumented_opcodes() {
    let generated = generate_bootstrap(&spec()).unwrap();

    assert!(!generated.contains("0xa7 =>"));
}

#[test]
fn undocumented_dispatch_requires_explicit_opt_in() {
    let generated = generate_bootstrap_with_undocumented(&spec(), true).unwrap();

    assert!(generated.contains("0xa7 =>"));
}
