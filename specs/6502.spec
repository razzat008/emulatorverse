# Initial base declarations; the complete opcode table is added in the codegen phase.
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
    # Opt-in examples only; this table is not merged into the base table.
    opcode 0xA7 = LDA zp_x cycles 3;
}

overlay 2a03 on 6502 {
    set-feature decimal = false;
}

overlay 6507 on 6502 {
    set-feature address_bits = 13;
    set-feature irq_pin = false;
    set-feature nmi_pin = false;
}

overlay 6510 on 6502 {
    set-feature external_port = machine_owned;
}
