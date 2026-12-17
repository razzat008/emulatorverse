# Reference 6502 core

The reference core is the readable behavior baseline for the generated core.
`Cpu6502::step` executes one instruction, or the pending interrupt-entry
sequence, and reports the number of bus cycles issued. Register and status
fields are public for debugger and test-harness inspection. `Cpu6502::new`
provides a deterministic state for loading a test program; it is not a model
of every chip's power-on or reset-pin sequence.

## Bus-cycle patterns

- Every read and write goes through `Bus`; each call advances one bus cycle.
- A read repeats at the same address while RDY is low. Writes proceed while
  RDY is low.
- The bus supplies the resolved read byte, including any open-bus behavior.
- Addressing-mode helpers issue dummy reads where hardware does so. These are
  observable bus activity, not internal cycle counters.
- Page-crossing reads add a read from the intermediate address formed from
  the original high byte and effective low byte. Indexed stores always issue
  their intermediate-address read.
- Memory read-modify-write instructions read the value, write the old value,
  then write the modified value.

## Repeated instruction structure

The documented instruction implementations reuse several patterns:

- **Addressing modes** fetch operands, compute effective addresses, wrap
  zero-page pointer reads, and issue page-crossing or indexing dummy reads.
- **Read operations** consume a value from an addressing mode before applying
  an accumulator, compare, bit-test, or load operation.
- **Stores** resolve a writable address, perform the mode-specific dummy
  cycles, then write the selected register.
- **Read-modify-write operations** preserve their old-value write cycle and
  then update flags from the new value.
- **Flag helpers** centralize zero/negative updates and individual status-bit
  changes. The break bit is represented only in pushed status values; the
  unused bit is kept set in the visible status register.
- **Branches** take a relative signed offset, issue a dummy read when taken,
  and issue an additional intermediate-page read when crossing a page.

The current instruction-by-addressing-mode combinations are deliberately
implemented directly in Rust. These observed patterns are input to the later
CPU-spec design; they do not make the v1 spec format a public API.

## Interrupt and variant boundaries

The bus latches NMI edges and exposes IRQ as a level. The CPU samples lines on
the penultimate bus cycle and enters a selected interrupt at the following
instruction boundary. IRQ is masked by the interrupt-disable flag at the poll
point; NMI has priority. CLI, SEI, and status pulls are tested for their
poll-point behavior.

The reference core models NMOS 6502 decimal arithmetic. Non-obvious behavior,
including decimal flags and the indirect-JMP page-wrap bug, has source
citations next to the implementation. Variant differences such as 2A03
decimal disablement remain outside this base reference core until the
variant phase.

## Validation

The core is checked through its public `step` and `Bus` behavior:

- focused tests assert registers, memory, and ordered bus cycles;
- Tom Harte SingleStepTests compare final state and every bus cycle for all
  documented opcode values;
- Klaus Dormann functional and interrupt programs run to their success traps.

External test data is downloaded locally at pinned revisions. It is not
committed to the repository.
