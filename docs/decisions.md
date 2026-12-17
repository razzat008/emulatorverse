# Architecture decisions

## CPU spec and code generation

- **Status:** Accepted
- **Scope:** v1

The CPU specification format and its parser/code generator are internal,
unstable implementation tools in v1. Typical users select a supported CPU
variant; they are not expected to author specs or generate custom chips.

Keep the spec and code-generation crates separate from the public CPU API so
that public spec authoring can be added after v1 without redesigning those
boundaries. Generate CPU code at build time from checked-in specs, without
network access or an external runtime generator.

CPU variant behavior belongs in the CPU where it reflects CPU silicon
differences; machine/device behavior belongs in the machine layer. For
example, decimal-mode availability and address-bus masking are CPU concerns,
while peripherals and external I/O integration are machine/device concerns.

**Rationale:** v1 should offer a reliable, composable framework to machine
authors without making an unstable DSL part of the user-facing contract.

**Alternatives considered:** make spec authoring a first-class v1 workflow;
publish only pre-generated source; place all variant behavior in the machine
layer.

## Bus cycle, wait, and signal contract

- **Status:** Accepted
- **Scope:** Reference 6502 core and generated-core contract

Each `Bus::read` or `Bus::write` call represents one bus cycle. If RDY is low
during a read cycle, the CPU repeats the read at the same address until RDY
is high; the value returned on the completing read is used. Writes complete
even while RDY is low. This lets the bus advance machine devices once for each
stalled or completed cycle.

The bus implementation owns open-bus behavior. `Bus::read` returns the
resolved byte visible to the CPU; the CPU does not separately model or
override open-bus values.

The CPU samples interrupt lines on the penultimate bus cycle of an instruction
and latches the selected request for instruction-boundary entry. NMI is
edge-latched by the bus and `nmi_pending` consumes the pending edge when it
returns true. IRQ remains a level-sensitive line and is sampled only when the
interrupt-disable flag permits it. Instruction-specific polling exceptions
must be covered when those instructions are implemented.

**Rationale:** This keeps cycle advancement at the bus boundary, supports
read-cycle DMA/RDY stalls, and assigns electrical open-bus behavior to the
machine that owns the bus. IRQ is level-sensitive and NMI edge-sensitive on
NMOS 6502 systems.

**Sources:** Garth Wilson, [Investigating Interrupts](https://www.6502.org/tutorials/interrupts.html)
(IRQ/NMI line behavior); [Visual6502 interrupt recognition notes](https://www.nesdev.org/wiki/Visual6502wiki/6502_Interrupt_Recognition_Stages_and_Tolerances)
(interrupt polling timing); [NESdev DMA](https://www.nesdev.org/wiki/DMA)
(RDY/DMA bus behavior).

**Alternatives considered:** Stall without repeating bus reads; make the CPU
own open-bus state; treat IRQ as an edge; poll interrupts only between whole
instructions.

## CPU specification grammar

- **Status:** Accepted
- **Scope:** Internal parser and code generator in v1

Use the human-approved design in `docs/spec-design.md` as the parser/codegen
contract. Specs separate mode declarations (address formation and
access-specific cycle profiles), built-in operation declarations (category,
semantics, and flags), and opcode-to-operation/mode bindings. Keep the
grammar declarative with a fixed typed vocabulary; do not add general-purpose
expressions or arbitrary Rust blocks in the initial implementation.

Variant overlays explicitly add, replace, remove, or set supported features.
Undocumented opcodes remain in a separate opt-in table. The typed model
retains source spans so generated Rust can point to the originating spec
file and line. Rare behavior should use named built-in helpers; consider
embedded Rust only later if a real instruction cannot be expressed otherwise.

**Rationale:** The design is based on patterns observed in the completed
reference core, keeps mode timing reusable without turning the DSL into a
programming language, and preserves the v1 internal/unstable boundary.

**Alternatives considered:** A general-purpose expression/script language
for mode behavior; arbitrary Rust snippets for each special opcode; a single
opcode declaration that mixes mode, operation, and cycle behavior.
