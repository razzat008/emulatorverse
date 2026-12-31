#![doc = include_str!("../README.md")]

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::path::Path;

/// Bundled source shared by the generator, the CPU build and parser tests.
pub const SPEC_6502: &str = include_str!("../6502.spec");

/// A location in a source spec, using one-based line and column numbers.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct SourceLocation {
    /// Diagnostic filename or caller-supplied source label.
    pub source: String,
    /// One-based source line.
    pub line: usize,
    /// One-based position on the line.
    pub column: usize,
}

impl SourceLocation {
    fn new(source: &str, line: usize, column: usize) -> Self {
        Self {
            source: source.to_owned(),
            line,
            column,
        }
    }
}

/// A parser or model-validation diagnostic.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SpecError {
    /// Source position of the offending declaration or token.
    pub location: SourceLocation,
    /// Human-readable description of the problem.
    pub message: String,
}

impl fmt::Display for SpecError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "{}:{}:{}: {}",
            self.location.source, self.location.line, self.location.column, self.message
        )
    }
}

impl std::error::Error for SpecError {}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
/// Index register used for address calculation.
pub enum Register {
    /// X index.
    X,
    /// Y index.
    Y,
}

#[derive(Clone, Debug, PartialEq, Eq)]
/// How an instruction finds its operand.
pub enum AddressRule {
    /// No explicit operand.
    Implied,
    /// Operate directly on A.
    Accumulator,
    /// Literal byte following the opcode.
    Immediate,
    /// Eight-bit address.
    ZeroPage,
    /// Indexed address that wraps in page zero.
    ZeroPageIndex(Register),
    /// Little-endian 16-bit address.
    Absolute,
    /// Add an index to the absolute address.
    AbsoluteIndex(Register),
    /// Index the pointer before dereferencing it.
    IndexedIndirect,
    /// Add Y after dereferencing a zero-page pointer.
    IndirectIndexed,
    /// Dereference a zero-page pointer then apply the named index.
    ZeroPagePointerIndex(Register),
    /// Indirect addressing rule.
    Indirect,
    /// Signed displacement from the following instruction.
    Relative,
    /// Jump through the supplied pointer.
    Pointer,
}

#[derive(Clone, Debug, PartialEq, Eq)]
/// Bus sequence selected for an addressing mode and access category.
pub enum CycleProfile {
    /// This access is forbidden for the mode.
    Invalid,
    /// Ordinary access with no conditional penalty.
    Standard,
    /// Add a read when indexing crosses a page.
    PageCrossPenalty,
    /// Issue the intermediate read even without a page crossing.
    AlwaysDummy,
    /// Read, write the original byte, then write the result.
    ReadModifyWrite,
    /// Perform a zero-page indexing read before modification.
    IndexingDummyThenOldAndNewWrite,
    /// Perform an absolute indexing read before modification.
    AbsoluteIndexedDummyThenOldAndNewWrite,
    /// Branch timing depends on direction taken and page crossing.
    Branch,
    /// Special sequence identified by its source name.
    Named(String),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
/// Selects which mode profile or control sequence an operation needs.
pub enum AccessCategory {
    /// Fetch an operand.
    Read,
    /// Store one byte.
    Write,
    /// Update an operand in place.
    ReadModifyWrite,
    /// Conditional transfer of control.
    Branch,
    /// Special sequence such as stack access or a jump.
    Control,
}

#[derive(Clone, Debug, PartialEq, Eq)]
/// Named addressing rule with a timing profile for each access kind.
pub struct ModeDecl {
    /// Mode identifier used in opcode declarations.
    pub name: String,
    /// Operand calculation.
    pub address: AddressRule,
    /// Read timing.
    pub read: CycleProfile,
    /// Store timing.
    pub write: CycleProfile,
    /// Read-modify-write timing.
    pub rmw: CycleProfile,
    /// Declaration position.
    pub location: SourceLocation,
}

#[derive(Clone, Debug, PartialEq, Eq)]
/// Instruction semantics independent of an opcode or addressing mode.
pub struct OperationDecl {
    /// Mnemonic referenced by opcodes.
    pub name: String,
    /// Bus access required by the operation.
    pub category: AccessCategory,
    /// Identifier resolved by the Rust generator.
    pub semantics: String,
    /// Declared status flags affected by execution.
    pub flags: Vec<String>,
    /// Declaration position.
    pub location: SourceLocation,
}

#[derive(Clone, Debug, PartialEq, Eq)]
/// Binding between an instruction byte, operation and mode.
pub struct OpcodeDecl {
    /// Encoded instruction byte.
    pub byte: u8,
    /// Operation name.
    pub operation: String,
    /// Addressing mode name.
    pub mode: String,
    /// Declared base cycles before conditional penalties.
    pub cycles: u8,
    /// Declaration position.
    pub location: SourceLocation,
}

#[derive(Clone, Debug, PartialEq, Eq)]
/// One edit in a variant overlay.
pub enum OverlayChange {
    /// Introduce a previously unused byte.
    Add(OpcodeDecl),
    /// Substitute the binding for an existing byte.
    Replace(OpcodeDecl),
    /// Remove a binding.
    Remove {
        /// Byte to unbind.
        byte: u8,
        /// Position of the byte in the source.
        location: SourceLocation,
    },
    /// Override a CPU feature.
    SetFeature {
        /// Feature key.
        name: String,
        /// Feature value as written.
        value: String,
        /// Position of the feature name.
        location: SourceLocation,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
/// Named list of changes relative to a CPU profile.
pub struct VariantOverlay {
    /// Derived chip name.
    pub name: String,
    /// Parent chip name.
    pub base: String,
    /// Edits in declaration order.
    pub changes: Vec<OverlayChange>,
    /// Declaration position.
    pub location: SourceLocation,
}

#[derive(Clone, Debug, PartialEq, Eq, Default)]
/// Parsed CPU declarations used as generator input.
pub struct CpuSpec {
    /// Addressing modes.
    pub modes: Vec<ModeDecl>,
    /// Named operation semantics.
    pub operations: Vec<OperationDecl>,
    /// Documented opcode bindings.
    pub opcodes: Vec<OpcodeDecl>,
    /// Separate, opt-in bindings.
    pub undocumented_opcodes: Vec<OpcodeDecl>,
    /// Chip-specific edits.
    pub overlays: Vec<VariantOverlay>,
}

impl CpuSpec {
    /// Resolve feature overrides for a variant, inheriting its overlay base.
    /// The parser/validator is responsible for rejecting unknown bases and
    /// cycles; `None` is returned when the requested variant has no overlay.
    pub fn variant_features(&self, variant: &str) -> Option<BTreeMap<String, String>> {
        if variant == "6502" {
            return Some(BTreeMap::new());
        }

        fn collect(
            spec: &CpuSpec,
            variant: &str,
            visiting: &mut BTreeSet<String>,
            features: &mut BTreeMap<String, String>,
        ) -> bool {
            if variant == "6502" {
                return true;
            }
            if !visiting.insert(variant.to_owned()) {
                return false;
            }
            let Some(overlay) = spec.overlays.iter().find(|overlay| overlay.name == variant) else {
                visiting.remove(variant);
                return false;
            };
            if !collect(spec, &overlay.base, visiting, features) {
                visiting.remove(variant);
                return false;
            }
            for change in &overlay.changes {
                if let OverlayChange::SetFeature { name, value, .. } = change {
                    features.insert(name.clone(), value.clone());
                }
            }
            visiting.remove(variant);
            true
        }

        let mut features = BTreeMap::new();
        collect(self, variant, &mut BTreeSet::new(), &mut features).then_some(features)
    }
}

/// Parse a CPU spec using its path for diagnostic locations.
pub fn parse_file(path: impl AsRef<Path>) -> Result<CpuSpec, SpecError> {
    let path = path.as_ref();
    let text = std::fs::read_to_string(path).map_err(|error| SpecError {
        location: SourceLocation::new(&path.display().to_string(), 1, 1),
        message: format!("could not read spec: {error}"),
    })?;
    parse(&path.display().to_string(), &text)
}

/// Parse a CPU spec from source text.
pub fn parse(source: &str, text: &str) -> Result<CpuSpec, SpecError> {
    let (tokens, eof_location) = Lexer::new(source, text).lex()?;
    let mut parser = Parser {
        source,
        tokens,
        eof_location,
        cursor: 0,
        spec: CpuSpec::default(),
    };
    parser.parse_spec()?;
    validate(&parser.spec)?;
    Ok(parser.spec)
}

/// Stable, canonical representation of the parsed declarations.
pub fn pretty_print(spec: &CpuSpec) -> String {
    let mut output = String::new();
    for mode in &spec.modes {
        output.push_str(&format!(
            "mode {} = {} {{\n    read: {};\n    write: {};\n    rmw: {};\n}}\n\n",
            mode.name,
            format_address(&mode.address),
            format_profile(&mode.read),
            format_profile(&mode.write),
            format_profile(&mode.rmw)
        ));
    }
    for operation in &spec.operations {
        output.push_str(&format!(
            "op {} : {} {{\n    semantics: {};\n    flags: [{}];\n}}\n\n",
            operation.name,
            format_category(operation.category),
            operation.semantics,
            operation.flags.join(", ")
        ));
    }
    for opcode in &spec.opcodes {
        output.push_str(&format_opcode("", opcode));
    }
    if !spec.undocumented_opcodes.is_empty() {
        output.push_str("table undocumented {\n");
        for opcode in &spec.undocumented_opcodes {
            output.push_str(&format_opcode("    ", opcode));
        }
        output.push_str("}\n\n");
    }
    for overlay in &spec.overlays {
        output.push_str(&format!(
            "overlay {} on {} {{\n",
            overlay.name, overlay.base
        ));
        for change in &overlay.changes {
            match change {
                OverlayChange::Add(opcode) => {
                    output.push_str(&format!("    add {};\n", format_opcode_inline(opcode)));
                }
                OverlayChange::Replace(opcode) => {
                    output.push_str(&format!("    replace {};\n", format_opcode_inline(opcode)))
                }
                OverlayChange::Remove { byte, .. } => {
                    output.push_str(&format!("    remove opcode 0x{byte:02X};\n"));
                }
                OverlayChange::SetFeature { name, value, .. } => {
                    output.push_str(&format!("    set-feature {name} = {value};\n"));
                }
            }
        }
        output.push_str("}\n\n");
    }
    output
}

fn format_opcode(prefix: &str, opcode: &OpcodeDecl) -> String {
    format!(
        "{prefix}opcode 0x{:02X} = {} {} cycles {};\n",
        opcode.byte, opcode.operation, opcode.mode, opcode.cycles
    )
}

fn format_opcode_inline(opcode: &OpcodeDecl) -> String {
    format!(
        "opcode 0x{:02X} = {} {} cycles {}",
        opcode.byte, opcode.operation, opcode.mode, opcode.cycles
    )
}

fn format_address(address: &AddressRule) -> String {
    match address {
        AddressRule::Implied => "implied".into(),
        AddressRule::Accumulator => "accumulator".into(),
        AddressRule::Immediate => "immediate".into(),
        AddressRule::ZeroPage => "zero_page".into(),
        AddressRule::ZeroPageIndex(index) => format!("zero_page_index({})", register(*index)),
        AddressRule::Absolute => "absolute".into(),
        AddressRule::AbsoluteIndex(index) => format!("absolute_index({})", register(*index)),
        AddressRule::IndexedIndirect => "indexed_indirect".into(),
        AddressRule::IndirectIndexed => "indirect_indexed".into(),
        AddressRule::ZeroPagePointerIndex(index) => {
            format!("zero_page_pointer_index({})", register(*index))
        }
        AddressRule::Indirect => "indirect".into(),
        AddressRule::Relative => "relative".into(),
        AddressRule::Pointer => "pointer".into(),
    }
}

fn format_profile(profile: &CycleProfile) -> String {
    match profile {
        CycleProfile::Invalid => "invalid".into(),
        CycleProfile::Standard => "standard".into(),
        CycleProfile::PageCrossPenalty => "page_cross_penalty".into(),
        CycleProfile::AlwaysDummy => "always_dummy".into(),
        CycleProfile::ReadModifyWrite => "read_modify_write".into(),
        CycleProfile::IndexingDummyThenOldAndNewWrite => {
            "indexing_dummy_then_old_and_new_write".into()
        }
        CycleProfile::AbsoluteIndexedDummyThenOldAndNewWrite => {
            "absolute_indexed_dummy_then_old_and_new_write".into()
        }
        CycleProfile::Branch => "branch".into(),
        CycleProfile::Named(name) => name.clone(),
    }
}

fn format_category(category: AccessCategory) -> &'static str {
    match category {
        AccessCategory::Read => "read",
        AccessCategory::Write => "write",
        AccessCategory::ReadModifyWrite => "rmw",
        AccessCategory::Branch => "branch",
        AccessCategory::Control => "control",
    }
}

fn register(register: Register) -> &'static str {
    match register {
        Register::X => "X",
        Register::Y => "Y",
    }
}

fn validate(spec: &CpuSpec) -> Result<(), SpecError> {
    let mut modes = BTreeMap::new();
    for mode in &spec.modes {
        if modes.insert(mode.name.as_str(), mode).is_some() {
            return Err(error(
                &mode.location,
                format!("duplicate mode '{}'", mode.name),
            ));
        }
    }
    let mut operations = BTreeMap::new();
    for operation in &spec.operations {
        if operations
            .insert(operation.name.as_str(), operation)
            .is_some()
        {
            return Err(error(
                &operation.location,
                format!("duplicate operation '{}'", operation.name),
            ));
        }
        let mut flags = BTreeSet::new();
        for flag in &operation.flags {
            if !matches!(flag.as_str(), "N" | "V" | "B" | "D" | "I" | "Z" | "C") {
                return Err(error(
                    &operation.location,
                    format!("unknown status flag '{flag}'"),
                ));
            }
            if !flags.insert(flag) {
                return Err(error(
                    &operation.location,
                    format!("duplicate status flag '{flag}'"),
                ));
            }
        }
    }
    for opcode in spec.opcodes.iter().chain(&spec.undocumented_opcodes) {
        validate_opcode(opcode, &modes, &operations)?;
    }
    check_opcode_uniqueness(&spec.opcodes)?;
    check_opcode_uniqueness(&spec.undocumented_opcodes)?;
    let mut overlay_by_name = BTreeMap::new();
    for overlay in &spec.overlays {
        if overlay.name == "6502" {
            return Err(error(&overlay.location, "overlay name '6502' is reserved"));
        }
        if overlay_by_name
            .insert(overlay.name.as_str(), overlay)
            .is_some()
        {
            return Err(error(
                &overlay.location,
                format!("duplicate overlay '{}'", overlay.name),
            ));
        }
    }

    let mut resolved = BTreeMap::new();
    let mut resolving = BTreeSet::new();
    for overlay in &spec.overlays {
        resolve_overlay(
            overlay,
            &spec.opcodes,
            &overlay_by_name,
            &modes,
            &operations,
            &mut resolved,
            &mut resolving,
        )?;
    }
    Ok(())
}

fn resolve_overlay(
    overlay: &VariantOverlay,
    root_opcodes: &[OpcodeDecl],
    overlays: &BTreeMap<&str, &VariantOverlay>,
    modes: &BTreeMap<&str, &ModeDecl>,
    operations: &BTreeMap<&str, &OperationDecl>,
    resolved: &mut BTreeMap<String, BTreeMap<u8, OpcodeDecl>>,
    resolving: &mut BTreeSet<String>,
) -> Result<BTreeMap<u8, OpcodeDecl>, SpecError> {
    if let Some(opcodes) = resolved.get(&overlay.name) {
        return Ok(opcodes.clone());
    }
    if !resolving.insert(overlay.name.clone()) {
        return Err(error(
            &overlay.location,
            format!("cyclic variant inheritance involving '{}'", overlay.name),
        ));
    }

    let mut effective = if overlay.base == "6502" {
        root_opcodes
            .iter()
            .cloned()
            .map(|opcode| (opcode.byte, opcode))
            .collect()
    } else {
        let parent = overlays.get(overlay.base.as_str()).ok_or_else(|| {
            error(
                &overlay.location,
                format!("unknown base variant '{}'", overlay.base),
            )
        })?;
        resolve_overlay(
            parent,
            root_opcodes,
            overlays,
            modes,
            operations,
            resolved,
            resolving,
        )?
    };
    let mut changed_opcodes = BTreeSet::new();
    let mut local_features = BTreeSet::new();
    for change in &overlay.changes {
        match change {
            OverlayChange::Add(opcode) => {
                validate_opcode(opcode, modes, operations)?;
                if !changed_opcodes.insert(opcode.byte) {
                    return Err(error(
                        &opcode.location,
                        format!(
                            "overlay changes opcode 0x{:02X} more than once",
                            opcode.byte
                        ),
                    ));
                }
                if effective.contains_key(&opcode.byte) {
                    return Err(error(
                        &opcode.location,
                        format!("cannot add existing opcode 0x{:02X}", opcode.byte),
                    ));
                }
                effective.insert(opcode.byte, opcode.clone());
            }
            OverlayChange::Replace(opcode) => {
                validate_opcode(opcode, modes, operations)?;
                if !changed_opcodes.insert(opcode.byte) {
                    return Err(error(
                        &opcode.location,
                        format!(
                            "overlay changes opcode 0x{:02X} more than once",
                            opcode.byte
                        ),
                    ));
                }
                if !effective.contains_key(&opcode.byte) {
                    return Err(error(
                        &opcode.location,
                        format!("cannot replace missing opcode 0x{:02X}", opcode.byte),
                    ));
                }
                effective.insert(opcode.byte, opcode.clone());
            }
            OverlayChange::Remove { byte, location } => {
                if !changed_opcodes.insert(*byte) {
                    return Err(error(
                        location,
                        format!("overlay changes opcode 0x{byte:02X} more than once"),
                    ));
                }
                if effective.remove(byte).is_none() {
                    return Err(error(
                        location,
                        format!("cannot remove missing opcode 0x{byte:02X}"),
                    ));
                }
            }
            OverlayChange::SetFeature { name, location, .. } => {
                if !local_features.insert(name.as_str()) {
                    return Err(error(
                        location,
                        format!("overlay sets feature '{name}' more than once"),
                    ));
                }
            }
        }
    }

    resolving.remove(&overlay.name);
    resolved.insert(overlay.name.clone(), effective.clone());
    Ok(effective)
}

fn validate_opcode<'a>(
    opcode: &OpcodeDecl,
    modes: &BTreeMap<&'a str, &'a ModeDecl>,
    operations: &BTreeMap<&'a str, &'a OperationDecl>,
) -> Result<(), SpecError> {
    let mode = modes.get(opcode.mode.as_str()).ok_or_else(|| {
        error(
            &opcode.location,
            format!("unknown addressing mode '{}'", opcode.mode),
        )
    })?;
    let operation = operations.get(opcode.operation.as_str()).ok_or_else(|| {
        error(
            &opcode.location,
            format!("unknown operation '{}'", opcode.operation),
        )
    })?;
    let profile = match operation.category {
        AccessCategory::Read => &mode.read,
        AccessCategory::Write => &mode.write,
        AccessCategory::ReadModifyWrite => &mode.rmw,
        AccessCategory::Branch => &mode.read,
        AccessCategory::Control => &mode.read,
    };
    if *profile == CycleProfile::Invalid {
        return Err(error(
            &opcode.location,
            format!(
                "{} operation '{}' cannot use mode '{}'",
                format_category(operation.category),
                operation.name,
                mode.name
            ),
        ));
    }
    let valid_profile = match operation.category {
        AccessCategory::Read => matches!(
            profile,
            CycleProfile::Standard | CycleProfile::PageCrossPenalty | CycleProfile::Named(_)
        ),
        AccessCategory::Write => matches!(
            profile,
            CycleProfile::Standard
                | CycleProfile::PageCrossPenalty
                | CycleProfile::AlwaysDummy
                | CycleProfile::Named(_)
        ),
        AccessCategory::ReadModifyWrite => matches!(
            profile,
            CycleProfile::Standard
                | CycleProfile::ReadModifyWrite
                | CycleProfile::IndexingDummyThenOldAndNewWrite
                | CycleProfile::AbsoluteIndexedDummyThenOldAndNewWrite
                | CycleProfile::Named(_)
        ),
        AccessCategory::Branch => *profile == CycleProfile::Branch,
        AccessCategory::Control => {
            matches!(profile, CycleProfile::Standard | CycleProfile::Named(_))
        }
    };
    if !valid_profile {
        return Err(error(
            &opcode.location,
            format!(
                "cycle profile '{}' is not valid for {} operation '{}'",
                format_profile(profile),
                format_category(operation.category),
                operation.name
            ),
        ));
    }
    if operation.category == AccessCategory::Branch && mode.address != AddressRule::Relative {
        return Err(error(
            &opcode.location,
            format!(
                "branch '{}' must use a relative addressing mode",
                operation.name
            ),
        ));
    }
    if opcode.cycles == 0 {
        return Err(error(
            &opcode.location,
            "opcode cycle count must be positive",
        ));
    }
    Ok(())
}

fn check_opcode_uniqueness(opcodes: &[OpcodeDecl]) -> Result<(), SpecError> {
    let mut seen = BTreeSet::new();
    for opcode in opcodes {
        if !seen.insert(opcode.byte) {
            return Err(error(
                &opcode.location,
                format!("duplicate opcode byte 0x{:02X}", opcode.byte),
            ));
        }
    }
    Ok(())
}

fn error(location: &SourceLocation, message: impl Into<String>) -> SpecError {
    SpecError {
        location: location.clone(),
        message: message.into(),
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Token {
    text: String,
    location: SourceLocation,
}

struct Lexer<'a> {
    source: &'a str,
    text: &'a str,
    offset: usize,
    line: usize,
    column: usize,
}

impl<'a> Lexer<'a> {
    fn new(source: &'a str, text: &'a str) -> Self {
        Self {
            source,
            text,
            offset: 0,
            line: 1,
            column: 1,
        }
    }

    fn lex(mut self) -> Result<(Vec<Token>, SourceLocation), SpecError> {
        let mut tokens = Vec::new();
        while let Some(character) = self.peek() {
            if character.is_whitespace() {
                self.advance();
                continue;
            }
            if character == '#' {
                while self.peek().is_some_and(|value| value != '\n') {
                    self.advance();
                }
                continue;
            }
            let location = SourceLocation::new(self.source, self.line, self.column);
            if character.is_ascii_alphanumeric() || character == '_' {
                let start = self.offset;
                while self.peek().is_some_and(|value| {
                    value.is_ascii_alphanumeric() || value == '_' || value == '-'
                }) {
                    self.advance();
                }
                tokens.push(Token {
                    text: self.text[start..self.offset].to_owned(),
                    location,
                });
                continue;
            }
            if "{}():;,=[]".contains(character) {
                self.advance();
                tokens.push(Token {
                    text: character.to_string(),
                    location,
                });
                continue;
            }
            if character == '=' {
                self.advance();
                tokens.push(Token {
                    text: "=".into(),
                    location,
                });
                continue;
            }
            return Err(SpecError {
                location,
                message: format!("unexpected character '{character}'"),
            });
        }
        Ok((
            tokens,
            SourceLocation::new(self.source, self.line, self.column),
        ))
    }

    fn peek(&self) -> Option<char> {
        self.text[self.offset..].chars().next()
    }

    fn advance(&mut self) {
        if let Some(character) = self.peek() {
            self.offset += character.len_utf8();
            if character == '\n' {
                self.line += 1;
                self.column = 1;
            } else {
                self.column += 1;
            }
        }
    }
}

struct Parser<'a> {
    source: &'a str,
    tokens: Vec<Token>,
    eof_location: SourceLocation,
    cursor: usize,
    spec: CpuSpec,
}

impl Parser<'_> {
    fn parse_spec(&mut self) -> Result<(), SpecError> {
        while self.peek().is_some() {
            match self.take_word()?.as_str() {
                "mode" => self.parse_mode()?,
                "op" => self.parse_operation()?,
                "opcode" => {
                    let opcode = self.parse_opcode_after_keyword()?;
                    self.spec.opcodes.push(opcode);
                }
                "table" => self.parse_table()?,
                "overlay" => self.parse_overlay()?,
                keyword => {
                    return Err(self.previous_error(format!("unexpected declaration '{keyword}'")))
                }
            }
        }
        Ok(())
    }

    fn parse_mode(&mut self) -> Result<(), SpecError> {
        let name = self.take_word()?;
        let location = self.previous_location();
        self.expect("=")?;
        let address = self.parse_address()?;
        self.expect("{")?;
        let mut read = None;
        let mut write = None;
        let mut rmw = None;
        while !self.consume_if("}") {
            let field = self.take_word()?;
            self.expect(":")?;
            let profile = self.parse_profile()?;
            self.expect(";")?;
            let slot = match field.as_str() {
                "read" => &mut read,
                "write" => &mut write,
                "rmw" => &mut rmw,
                _ => return Err(self.previous_error(format!("unknown mode cycle field '{field}'"))),
            };
            if slot.replace(profile).is_some() {
                return Err(self.previous_error(format!("duplicate mode field '{field}'")));
            }
        }
        let mode = ModeDecl {
            name,
            address,
            read: read.ok_or_else(|| self.previous_error("mode is missing read profile"))?,
            write: write.ok_or_else(|| self.previous_error("mode is missing write profile"))?,
            rmw: rmw.ok_or_else(|| self.previous_error("mode is missing rmw profile"))?,
            location,
        };
        self.spec.modes.push(mode);
        Ok(())
    }

    fn parse_operation(&mut self) -> Result<(), SpecError> {
        let name = self.take_word()?;
        let location = self.previous_location();
        self.expect(":")?;
        let category_name = self.take_word()?;
        let category = match category_name.as_str() {
            "read" => AccessCategory::Read,
            "write" => AccessCategory::Write,
            "rmw" => AccessCategory::ReadModifyWrite,
            "branch" => AccessCategory::Branch,
            "control" => AccessCategory::Control,
            _ => {
                return Err(
                    self.previous_error(format!("unknown operation category '{category_name}'"))
                )
            }
        };
        self.expect("{")?;
        let mut semantics = None;
        let mut flags = None;
        while !self.consume_if("}") {
            let field = self.take_word()?;
            self.expect(":")?;
            match field.as_str() {
                "semantics" => {
                    if semantics.replace(self.take_word()?).is_some() {
                        return Err(self.previous_error("duplicate operation semantics"));
                    }
                }
                "flags" => {
                    self.expect("[")?;
                    let mut values = Vec::new();
                    if !self.consume_if("]") {
                        loop {
                            values.push(self.take_word()?);
                            if self.consume_if("]") {
                                break;
                            }
                            self.expect(",")?;
                        }
                    }
                    if flags.replace(values).is_some() {
                        return Err(self.previous_error("duplicate operation flags"));
                    }
                }
                _ => return Err(self.previous_error(format!("unknown operation field '{field}'"))),
            }
            self.expect(";")?;
        }
        self.spec.operations.push(OperationDecl {
            name,
            category,
            semantics: semantics
                .ok_or_else(|| self.previous_error("operation is missing semantics"))?,
            flags: flags.ok_or_else(|| self.previous_error("operation is missing flags"))?,
            location,
        });
        Ok(())
    }

    fn parse_table(&mut self) -> Result<(), SpecError> {
        let name = self.take_word()?;
        if name != "undocumented" {
            return Err(self.previous_error(format!("unknown opcode table '{name}'")));
        }
        self.expect("{")?;
        while !self.consume_if("}") {
            self.expect("opcode")?;
            let opcode = self.parse_opcode_after_keyword()?;
            self.spec.undocumented_opcodes.push(opcode);
        }
        Ok(())
    }

    fn parse_overlay(&mut self) -> Result<(), SpecError> {
        let name = self.take_word()?;
        let location = self.previous_location();
        self.expect("on")?;
        let base = self.take_word()?;
        self.expect("{")?;
        let mut changes = Vec::new();
        while !self.consume_if("}") {
            let action = self.take_word()?;
            match action.as_str() {
                "add" | "replace" => {
                    self.expect("opcode")?;
                    let opcode = self.parse_opcode_after_keyword()?;
                    changes.push(if action == "add" {
                        OverlayChange::Add(opcode)
                    } else {
                        OverlayChange::Replace(opcode)
                    });
                }
                "remove" => {
                    self.expect("opcode")?;
                    let (byte, byte_location) = self.parse_byte()?;
                    self.expect(";")?;
                    changes.push(OverlayChange::Remove {
                        byte,
                        location: byte_location,
                    });
                }
                "set-feature" => {
                    let feature = self.take_word()?;
                    let feature_location = self.previous_location();
                    self.expect("=")?;
                    let value = self.take_word()?;
                    self.expect(";")?;
                    changes.push(OverlayChange::SetFeature {
                        name: feature,
                        value,
                        location: feature_location,
                    });
                }
                _ => return Err(self.previous_error(format!("unknown overlay action '{action}'"))),
            }
        }
        self.spec.overlays.push(VariantOverlay {
            name,
            base,
            changes,
            location,
        });
        Ok(())
    }

    fn parse_opcode_after_keyword(&mut self) -> Result<OpcodeDecl, SpecError> {
        let location = self.current_location();
        let (byte, _) = self.parse_byte()?;
        self.expect("=")?;
        let operation = self.take_word()?;
        let mode = self.take_word()?;
        self.expect("cycles")?;
        let cycles = self.parse_decimal("cycle count")?;
        self.expect(";")?;
        let cycles = u8::try_from(cycles).map_err(|_| {
            error(
                &location,
                format!("cycle count {cycles} is outside the supported range 0..=255"),
            )
        })?;
        Ok(OpcodeDecl {
            byte,
            operation,
            mode,
            cycles,
            location,
        })
    }

    fn parse_address(&mut self) -> Result<AddressRule, SpecError> {
        let name = self.take_word()?;
        let plain = match name.as_str() {
            "implied" => Some(AddressRule::Implied),
            "accumulator" => Some(AddressRule::Accumulator),
            "immediate" => Some(AddressRule::Immediate),
            "zero_page" => Some(AddressRule::ZeroPage),
            "absolute" => Some(AddressRule::Absolute),
            "indexed_indirect" => Some(AddressRule::IndexedIndirect),
            "indirect_indexed" => Some(AddressRule::IndirectIndexed),
            "indirect" => Some(AddressRule::Indirect),
            "relative" => Some(AddressRule::Relative),
            "pointer" => Some(AddressRule::Pointer),
            _ => None,
        };
        if let Some(address) = plain {
            return Ok(address);
        }
        let indexed = match name.as_str() {
            "zero_page_index" => true,
            "absolute_index" => false,
            "zero_page_pointer_index" => {
                self.expect("(")?;
                let register = self.parse_register()?;
                self.expect(")")?;
                return Ok(AddressRule::ZeroPagePointerIndex(register));
            }
            _ => return Err(self.previous_error(format!("unknown addressing rule '{name}'"))),
        };
        self.expect("(")?;
        let register = self.parse_register()?;
        self.expect(")")?;
        Ok(if indexed {
            AddressRule::ZeroPageIndex(register)
        } else {
            AddressRule::AbsoluteIndex(register)
        })
    }

    fn parse_register(&mut self) -> Result<Register, SpecError> {
        match self.take_word()?.as_str() {
            "X" => Ok(Register::X),
            "Y" => Ok(Register::Y),
            value => Err(self.previous_error(format!("unknown index register '{value}'"))),
        }
    }

    fn parse_profile(&mut self) -> Result<CycleProfile, SpecError> {
        let name = self.take_word()?;
        Ok(match name.as_str() {
            "invalid" => CycleProfile::Invalid,
            "standard" => CycleProfile::Standard,
            "page_cross_penalty" => CycleProfile::PageCrossPenalty,
            "always_dummy" => CycleProfile::AlwaysDummy,
            "read_modify_write" => CycleProfile::ReadModifyWrite,
            "indexing_dummy_then_old_and_new_write" => {
                CycleProfile::IndexingDummyThenOldAndNewWrite
            }
            "absolute_indexed_dummy_then_old_and_new_write" => {
                CycleProfile::AbsoluteIndexedDummyThenOldAndNewWrite
            }
            "branch" => CycleProfile::Branch,
            name => CycleProfile::Named(name.to_owned()),
        })
    }

    fn parse_byte(&mut self) -> Result<(u8, SourceLocation), SpecError> {
        let token = self.take_token()?;
        let value = token
            .text
            .strip_prefix("0x")
            .or_else(|| token.text.strip_prefix("0X"))
            .ok_or_else(|| error(&token.location, "opcode byte must use hexadecimal notation"))?;
        let byte = u8::from_str_radix(value, 16).map_err(|_| {
            error(
                &token.location,
                format!("invalid opcode byte '{}'", token.text),
            )
        })?;
        Ok((byte, token.location))
    }

    fn parse_decimal(&mut self, description: &str) -> Result<u16, SpecError> {
        let token = self.take_token()?;
        token.text.parse().map_err(|_| {
            error(
                &token.location,
                format!("invalid {description} '{}'", token.text),
            )
        })
    }

    fn expect(&mut self, expected: &str) -> Result<(), SpecError> {
        let token = self.take_token()?;
        if token.text != expected {
            return Err(error(
                &token.location,
                format!("expected '{expected}', found '{}'", token.text),
            ));
        }
        Ok(())
    }

    fn take_word(&mut self) -> Result<String, SpecError> {
        let token = self.take_token()?;
        if token
            .text
            .chars()
            .all(|value| value.is_ascii_alphanumeric() || value == '_' || value == '-')
        {
            Ok(token.text)
        } else {
            Err(error(
                &token.location,
                format!("expected identifier, found '{}'", token.text),
            ))
        }
    }

    fn take_token(&mut self) -> Result<Token, SpecError> {
        if let Some(token) = self.tokens.get(self.cursor).cloned() {
            self.cursor += 1;
            Ok(token)
        } else {
            Err(SpecError {
                location: self.eof_location.clone(),
                message: "unexpected end of file".into(),
            })
        }
    }

    fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.cursor)
    }

    fn consume_if(&mut self, text: &str) -> bool {
        if self.peek().is_some_and(|token| token.text == text) {
            self.cursor += 1;
            true
        } else {
            false
        }
    }

    fn current_location(&self) -> SourceLocation {
        self.peek()
            .map_or_else(|| self.eof_location.clone(), |token| token.location.clone())
    }

    fn previous_location(&self) -> SourceLocation {
        self.cursor
            .checked_sub(1)
            .and_then(|index| self.tokens.get(index))
            .map_or_else(
                || SourceLocation::new(self.source, 1, 1),
                |token| token.location.clone(),
            )
    }

    fn previous_error(&self, message: impl Into<String>) -> SpecError {
        error(&self.previous_location(), message)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn variant_features_inherit_and_apply_overlay_values() {
        let spec = parse("6502.spec", SPEC_6502).unwrap();

        let two_a03 = spec.variant_features("2a03").unwrap();
        assert_eq!(two_a03.get("decimal").map(String::as_str), Some("false"));

        let atari = spec.variant_features("6507").unwrap();
        assert_eq!(atari.get("address_bits").map(String::as_str), Some("13"));
        assert_eq!(atari.get("irq_pin").map(String::as_str), Some("false"));
        assert_eq!(atari.get("nmi_pin").map(String::as_str), Some("false"));
    }

    const EXAMPLE: &str = r#"
mode abs_x_read = absolute_index(X) {
    read: page_cross_penalty;
    write: invalid;
    rmw: invalid;
}
mode indirect_y = zero_page_pointer_index(Y) {
    read: page_cross_penalty;
    write: always_dummy;
    rmw: invalid;
}
mode zp_x = zero_page_index(X) {
    read: standard;
    write: standard;
    rmw: indexing_dummy_then_old_and_new_write;
}
mode relative = relative {
    read: branch;
    write: invalid;
    rmw: invalid;
}
mode indirect = pointer {
    read: nmos_indirect_jmp_sequence;
    write: invalid;
    rmw: invalid;
}
op LDA : read {
    semantics: load_accumulator;
    flags: [N, Z];
}
op STA : write {
    semantics: store_accumulator;
    flags: [];
}
op INC : rmw {
    semantics: increment;
    flags: [N, Z];
}
op BNE : branch {
    semantics: branch_if_zero_clear;
    flags: [];
}
op JMP_IND : control {
    semantics: jump_indirect_nmos;
    flags: [];
}
opcode 0xBD = LDA abs_x_read cycles 4;
opcode 0x91 = STA indirect_y cycles 6;
opcode 0xF6 = INC zp_x cycles 6;
opcode 0xD0 = BNE relative cycles 2;
opcode 0x6C = JMP_IND indirect cycles 5;
table undocumented {
    opcode 0xA7 = LDA zp_x cycles 3;
}
overlay 2a03 on 6502 {
    set-feature decimal = false;
}
"#;

    #[test]
    fn parses_typed_declarations_and_optional_table() {
        let spec = parse("sample.cpu", EXAMPLE).unwrap();
        assert_eq!(spec.modes.len(), 5);
        assert_eq!(spec.operations.len(), 5);
        assert_eq!(spec.opcodes.len(), 5);
        assert_eq!(spec.undocumented_opcodes.len(), 1);
        assert_eq!(spec.overlays.len(), 1);
        assert_eq!(
            spec.modes[0].address,
            AddressRule::AbsoluteIndex(Register::X)
        );
        assert_eq!(spec.opcodes[0].location.source, "sample.cpu");
        assert_eq!(spec.overlays[0].name, "2a03");
    }

    #[test]
    fn checked_in_base_spec_parses() {
        let spec = parse("6502.spec", SPEC_6502).unwrap();
        assert_eq!(spec.opcodes.len(), 151);
        assert_eq!(spec.overlays.len(), 3);
        let indirect_y = spec
            .modes
            .iter()
            .find(|mode| mode.name == "indirect_y")
            .unwrap();
        assert_eq!(
            indirect_y.address,
            AddressRule::ZeroPagePointerIndex(Register::Y)
        );
    }

    #[test]
    fn pretty_print_is_stable_and_round_trips() {
        let parsed = parse("sample.cpu", EXAMPLE).unwrap();
        let printed = pretty_print(&parsed);
        assert_eq!(
            printed,
            pretty_print(&parse("canonical.cpu", &printed).unwrap())
        );
    }

    #[test]
    fn syntax_errors_include_file_line_and_column() {
        let error = parse("broken.cpu", "\nmode x = nope {").unwrap_err();
        assert_eq!(error.location.source, "broken.cpu");
        assert_eq!(error.location.line, 2);
        assert!(error.location.column > 1);
    }

    #[test]
    fn invalid_mode_and_operation_combinations_are_rejected() {
        let source = r#"
mode immediate = immediate { read: standard; write: invalid; rmw: invalid; }
op STA : write { semantics: store_accumulator; flags: []; }
opcode 0x85 = STA immediate cycles 2;
"#;
        let error = parse("invalid.cpu", source).unwrap_err();
        assert!(error.message.contains("cannot use mode"));
        assert_eq!(error.location.line, 4);
    }

    #[test]
    fn duplicate_opcodes_and_bad_overlays_are_rejected() {
        let source = r#"
mode zp = zero_page { read: standard; write: standard; rmw: standard; }
op LDA : read { semantics: load_accumulator; flags: [N, Z]; }
opcode 0xA5 = LDA zp cycles 3;
overlay variant on 6502 {
    replace opcode 0xA6 = LDA zp cycles 3;
}
"#;
        let error = parse("overlay.cpu", source).unwrap_err();
        assert!(error.message.contains("cannot replace missing opcode"));
    }

    #[test]
    fn overlays_apply_changes_against_the_declared_parent() {
        let source = r#"
mode zp = zero_page { read: standard; write: standard; rmw: standard; }
op LDA : read { semantics: load_accumulator; flags: [N, Z]; }
opcode 0xA5 = LDA zp cycles 3;
overlay child on parent {
    replace opcode 0xA6 = LDA zp cycles 4;
    add opcode 0xA5 = LDA zp cycles 3;
    remove opcode 0xA7;
}
overlay parent on 6502 {
    remove opcode 0xA5;
    add opcode 0xA6 = LDA zp cycles 3;
    add opcode 0xA7 = LDA zp cycles 3;
}
"#;
        let spec = parse("inheritance.cpu", source).unwrap();
        assert_eq!(spec.overlays.len(), 2);
    }

    #[test]
    fn overlay_cycles_and_duplicate_local_features_are_rejected() {
        let cyclic = r#"
overlay first on second {}
overlay second on first {}
"#;
        let error = parse("cycle.cpu", cyclic).unwrap_err();
        assert!(error.message.contains("cyclic variant inheritance"));

        let duplicate_feature = r#"
overlay child on 6502 {
    set-feature decimal = false;
    set-feature decimal = true;
}
"#;
        let error = parse("feature.cpu", duplicate_feature).unwrap_err();
        assert!(error
            .message
            .contains("sets feature 'decimal' more than once"));
    }
}
