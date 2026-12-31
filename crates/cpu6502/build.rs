use std::fs;
use std::path::PathBuf;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    let spec = emulatorverse_spec::parse("6502.spec", emulatorverse_spec::SPEC_6502)
        .unwrap_or_else(|error| panic!("failed to parse CPU spec: {error}"));
    let generated = emulatorverse_codegen::generate_bootstrap(&spec)
        .unwrap_or_else(|error| panic!("failed to generate CPU bootstrap: {error}"));
    let undocumented = emulatorverse_codegen::generate_bootstrap_with_undocumented(&spec, true)
        .unwrap_or_else(|error| panic!("failed to generate undocumented CPU table: {error}"));
    let features = emulatorverse_codegen::generate_variant_features(&spec);
    let output = PathBuf::from(std::env::var_os("OUT_DIR").unwrap());
    fs::write(output.join("bootstrap.rs"), generated)
        .expect("failed to write generated CPU bootstrap");
    fs::write(output.join("undocumented.rs"), undocumented)
        .expect("failed to write undocumented CPU table");
    fs::write(output.join("variant_features.rs"), features)
        .expect("failed to write CPU variant features");
}
