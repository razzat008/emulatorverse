use std::fs;
use std::path::PathBuf;

fn main() {
    let workspace = PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").unwrap()).join("../..");
    let spec_path = workspace.join("specs/6502.spec");
    println!("cargo:rerun-if-changed={}", spec_path.display());

    let spec = emulatorverse_spec::parse_file(&spec_path)
        .unwrap_or_else(|error| panic!("failed to parse CPU spec: {error}"));
    let generated = emulatorverse_codegen::generate_bootstrap(&spec)
        .unwrap_or_else(|error| panic!("failed to generate CPU bootstrap: {error}"));
    let output = PathBuf::from(std::env::var_os("OUT_DIR").unwrap()).join("bootstrap.rs");
    fs::write(output, generated).expect("failed to write generated CPU bootstrap");
}
