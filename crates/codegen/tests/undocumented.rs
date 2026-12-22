use std::path::PathBuf;

use emulatorverse_codegen::{
    generate_bootstrap, generate_bootstrap_with_undocumented, generate_variant_features,
};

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

#[test]
fn overlay_features_are_emitted_for_cpu_profiles() {
    let generated = generate_variant_features(&spec());

    assert!(generated.contains("(\"2a03\", \"decimal\") => Some(\"false\")"));
    assert!(generated.contains("(\"6507\", \"address_bits\") => Some(\"13\")"));
    assert!(generated.contains("(\"6510\", \"external_port\") => Some(\"machine_owned\")"));
}
