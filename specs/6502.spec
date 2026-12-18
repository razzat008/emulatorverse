# Initial base declarations; the complete opcode table is added in the codegen phase.
mode abs_x_read = absolute_index(X) {
    read: page_cross_penalty;
    write: invalid;
    rmw: invalid;
}

mode immediate = immediate {
    read: standard;
    write: invalid;
    rmw: invalid;
}

mode accumulator = accumulator {
    read: invalid;
    write: invalid;
    rmw: standard;
}

mode zero_page = zero_page {
    read: standard;
    write: standard;
    rmw: read_modify_write;
}

mode zero_page_y = zero_page_index(Y) {
    read: standard;
    write: standard;
    rmw: indexing_dummy_then_old_and_new_write;
}

mode zero_page_x = zero_page_index(X) {
    read: standard;
    write: standard;
    rmw: indexing_dummy_then_old_and_new_write;
}

mode absolute = absolute {
    read: standard;
    write: standard;
    rmw: read_modify_write;
}

mode absolute_y = absolute_index(Y) {
    read: page_cross_penalty;
    write: always_dummy;
    rmw: absolute_indexed_dummy_then_old_and_new_write;
}

mode absolute_x = absolute_index(X) {
    read: page_cross_penalty;
    write: always_dummy;
    rmw: absolute_indexed_dummy_then_old_and_new_write;
}

mode indexed_indirect = indexed_indirect {
    read: standard;
    write: standard;
    rmw: invalid;
}

mode indirect_indexed = indirect_indexed {
    read: page_cross_penalty;
    write: always_dummy;
    rmw: invalid;
}

mode indirect_y = zero_page_pointer_index(Y) {
    read: page_cross_penalty;
    write: always_dummy;
    rmw: invalid;
}

mode implied = implied {
    read: standard;
    write: invalid;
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

op PHA : control {
    semantics: push_accumulator;
    flags: [];
}

op PLA : control {
    semantics: pull_accumulator;
    flags: [N, Z];
}

op ORA : read {
    semantics: or_accumulator;
    flags: [N, Z];
}
op AND : read { semantics: and_accumulator; flags: [N, Z]; }
op EOR : read { semantics: xor_accumulator; flags: [N, Z]; }
op ADC : read { semantics: add_with_carry; flags: [N, V, Z, C]; }
op SBC : read { semantics: subtract_with_carry; flags: [N, V, Z, C]; }
op CMP : read { semantics: compare_accumulator; flags: [N, Z, C]; }
op CPX : read { semantics: compare_x; flags: [N, Z, C]; }
op CPY : read { semantics: compare_y; flags: [N, Z, C]; }
op BIT : read { semantics: bit_test; flags: [N, V, Z]; }
op LDX : read { semantics: load_x; flags: [N, Z]; }
op LDY : read { semantics: load_y; flags: [N, Z]; }
op STX : write { semantics: store_x; flags: []; }
op STY : write { semantics: store_y; flags: []; }
op ASL : rmw { semantics: arithmetic_shift_left; flags: [N, Z, C]; }
op LSR : rmw { semantics: logical_shift_right; flags: [N, Z, C]; }
op ROL : rmw { semantics: rotate_left; flags: [N, Z, C]; }
op ROR : rmw { semantics: rotate_right; flags: [N, Z, C]; }
op DEC : rmw { semantics: decrement; flags: [N, Z]; }
op BPL : branch { semantics: branch_if_negative_clear; flags: []; }
op BMI : branch { semantics: branch_if_negative_set; flags: []; }
op BVC : branch { semantics: branch_if_overflow_clear; flags: []; }
op BVS : branch { semantics: branch_if_overflow_set; flags: []; }
op BCC : branch { semantics: branch_if_carry_clear; flags: []; }
op BCS : branch { semantics: branch_if_carry_set; flags: []; }
op BEQ : branch { semantics: branch_if_zero_set; flags: []; }
op BRK : control { semantics: software_interrupt; flags: []; }
op PHP : control { semantics: push_status; flags: []; }
op PLP : control { semantics: pull_status; flags: []; }
op JMP : control { semantics: jump_absolute; flags: []; }
op JSR : control { semantics: jump_subroutine; flags: []; }
op RTS : control { semantics: return_from_subroutine; flags: []; }
op RTI : control { semantics: return_from_interrupt; flags: []; }
op TAX : control { semantics: transfer_a_to_x; flags: [N, Z]; }
op TAY : control { semantics: transfer_a_to_y; flags: [N, Z]; }
op TXA : control { semantics: transfer_x_to_a; flags: [N, Z]; }
op TYA : control { semantics: transfer_y_to_a; flags: [N, Z]; }
op TXS : control { semantics: transfer_x_to_stack; flags: []; }
op TSX : control { semantics: transfer_stack_to_x; flags: [N, Z]; }
op INX : control { semantics: increment_x; flags: [N, Z]; }
op DEX : control { semantics: decrement_x; flags: [N, Z]; }
op INY : control { semantics: increment_y; flags: [N, Z]; }
op DEY : control { semantics: decrement_y; flags: [N, Z]; }
op CLC : control { semantics: clear_carry; flags: []; }
op SEC : control { semantics: set_carry; flags: []; }
op CLI : control { semantics: clear_interrupt_disable; flags: []; }
op SEI : control { semantics: set_interrupt_disable; flags: []; }
op CLV : control { semantics: clear_overflow; flags: []; }
op CLD : control { semantics: clear_decimal; flags: []; }
op SED : control { semantics: set_decimal; flags: []; }
op NOP : control { semantics: nop; flags: []; }

opcode 0x00 = BRK implied cycles 2;
opcode 0x01 = ORA indexed_indirect cycles 6;
opcode 0x05 = ORA zero_page cycles 3;
opcode 0x06 = ASL zero_page cycles 5;
opcode 0x08 = PHP implied cycles 3;
opcode 0x09 = ORA immediate cycles 2;
opcode 0x0A = ASL accumulator cycles 2;
opcode 0x0D = ORA absolute cycles 4;
opcode 0x0E = ASL absolute cycles 6;
opcode 0x10 = BPL relative cycles 2;
opcode 0x11 = ORA indirect_indexed cycles 5;
opcode 0x15 = ORA zero_page_x cycles 4;
opcode 0x16 = ASL zero_page_x cycles 6;
opcode 0x18 = CLC implied cycles 2;
opcode 0x19 = ORA absolute_y cycles 4;
opcode 0x1D = ORA abs_x_read cycles 4;
opcode 0x1E = ASL absolute_x cycles 7;
opcode 0x20 = JSR absolute cycles 6;
opcode 0x21 = AND indexed_indirect cycles 6;
opcode 0x24 = BIT zero_page cycles 3;
opcode 0x25 = AND zero_page cycles 3;
opcode 0x26 = ROL zero_page cycles 5;
opcode 0x28 = PLP implied cycles 4;
opcode 0x29 = AND immediate cycles 2;
opcode 0x2A = ROL accumulator cycles 2;
opcode 0x2C = BIT absolute cycles 4;
opcode 0x2D = AND absolute cycles 4;
opcode 0x2E = ROL absolute cycles 6;
opcode 0x30 = BMI relative cycles 2;
opcode 0x31 = AND indirect_indexed cycles 5;
opcode 0x35 = AND zero_page_x cycles 4;
opcode 0x36 = ROL zero_page_x cycles 6;
opcode 0x38 = SEC implied cycles 2;
opcode 0x39 = AND absolute_y cycles 4;
opcode 0x3D = AND abs_x_read cycles 4;
opcode 0x3E = ROL absolute_x cycles 7;
opcode 0x40 = RTI implied cycles 6;
opcode 0x41 = EOR indexed_indirect cycles 6;
opcode 0x45 = EOR zero_page cycles 3;
opcode 0x46 = LSR zero_page cycles 5;
opcode 0x48 = PHA implied cycles 3;
opcode 0x49 = EOR immediate cycles 2;
opcode 0x4A = LSR accumulator cycles 2;
opcode 0x4C = JMP absolute cycles 3;
opcode 0x4D = EOR absolute cycles 4;
opcode 0x4E = LSR absolute cycles 6;
opcode 0x50 = BVC relative cycles 2;
opcode 0x51 = EOR indirect_indexed cycles 5;
opcode 0x55 = EOR zero_page_x cycles 4;
opcode 0x56 = LSR zero_page_x cycles 6;
opcode 0x58 = CLI implied cycles 2;
opcode 0x59 = EOR absolute_y cycles 4;
opcode 0x5D = EOR abs_x_read cycles 4;
opcode 0x5E = LSR absolute_x cycles 7;
opcode 0x60 = RTS implied cycles 6;
opcode 0x61 = ADC indexed_indirect cycles 6;
opcode 0x65 = ADC zero_page cycles 3;
opcode 0x66 = ROR zero_page cycles 5;
opcode 0x68 = PLA implied cycles 4;
opcode 0x69 = ADC immediate cycles 2;
opcode 0x6A = ROR accumulator cycles 2;
opcode 0x6C = JMP_IND indirect cycles 5;
opcode 0x6D = ADC absolute cycles 4;
opcode 0x6E = ROR absolute cycles 6;
opcode 0x70 = BVS relative cycles 2;
opcode 0x71 = ADC indirect_indexed cycles 5;
opcode 0x75 = ADC zero_page_x cycles 4;
opcode 0x76 = ROR zero_page_x cycles 6;
opcode 0x78 = SEI implied cycles 2;
opcode 0x79 = ADC absolute_y cycles 4;
opcode 0x7D = ADC abs_x_read cycles 4;
opcode 0x7E = ROR absolute_x cycles 7;
opcode 0x81 = STA indexed_indirect cycles 6;
opcode 0x84 = STY zero_page cycles 3;
opcode 0x85 = STA zero_page cycles 3;
opcode 0x86 = STX zero_page cycles 3;
opcode 0x88 = DEY implied cycles 2;
opcode 0x8A = TXA implied cycles 2;
opcode 0x8C = STY absolute cycles 4;
opcode 0x8D = STA absolute cycles 4;
opcode 0x8E = STX absolute cycles 4;
opcode 0x90 = BCC relative cycles 2;
opcode 0x91 = STA indirect_y cycles 6;
opcode 0x94 = STY zero_page_x cycles 4;
opcode 0x95 = STA zero_page_x cycles 4;
opcode 0x96 = STX zero_page_y cycles 4;
opcode 0x98 = TYA implied cycles 2;
opcode 0x99 = STA absolute_y cycles 5;
opcode 0x9A = TXS implied cycles 2;
opcode 0x9D = STA absolute_x cycles 5;
opcode 0xA0 = LDY immediate cycles 2;
opcode 0xA1 = LDA indexed_indirect cycles 6;
opcode 0xA2 = LDX immediate cycles 2;
opcode 0xA4 = LDY zero_page cycles 3;
opcode 0xA5 = LDA zero_page cycles 3;
opcode 0xA6 = LDX zero_page cycles 3;
opcode 0xA8 = TAY implied cycles 2;
opcode 0xA9 = LDA immediate cycles 2;
opcode 0xAA = TAX implied cycles 2;
opcode 0xAC = LDY absolute cycles 4;
opcode 0xAD = LDA absolute cycles 4;
opcode 0xAE = LDX absolute cycles 4;
opcode 0xB0 = BCS relative cycles 2;
opcode 0xB1 = LDA indirect_indexed cycles 5;
opcode 0xB4 = LDY zero_page_x cycles 4;
opcode 0xB5 = LDA zero_page_x cycles 4;
opcode 0xB6 = LDX zero_page_y cycles 4;
opcode 0xB8 = CLV implied cycles 2;
opcode 0xB9 = LDA absolute_y cycles 4;
opcode 0xBA = TSX implied cycles 2;
opcode 0xBC = LDY abs_x_read cycles 4;
opcode 0xBD = LDA abs_x_read cycles 4;
opcode 0xBE = LDX absolute_y cycles 4;
opcode 0xC0 = CPY immediate cycles 2;
opcode 0xC1 = CMP indexed_indirect cycles 6;
opcode 0xC4 = CPY zero_page cycles 3;
opcode 0xC5 = CMP zero_page cycles 3;
opcode 0xC6 = DEC zero_page cycles 5;
opcode 0xC8 = INY implied cycles 2;
opcode 0xC9 = CMP immediate cycles 2;
opcode 0xCA = DEX implied cycles 2;
opcode 0xCC = CPY absolute cycles 4;
opcode 0xCD = CMP absolute cycles 4;
opcode 0xCE = DEC absolute cycles 6;
opcode 0xD0 = BNE relative cycles 2;
opcode 0xD1 = CMP indirect_indexed cycles 5;
opcode 0xD5 = CMP zero_page_x cycles 4;
opcode 0xD6 = DEC zero_page_x cycles 6;
opcode 0xD8 = CLD implied cycles 2;
opcode 0xD9 = CMP absolute_y cycles 4;
opcode 0xDD = CMP abs_x_read cycles 4;
opcode 0xDE = DEC absolute_x cycles 7;
opcode 0xE0 = CPX immediate cycles 2;
opcode 0xE1 = SBC indexed_indirect cycles 6;
opcode 0xE4 = CPX zero_page cycles 3;
opcode 0xE5 = SBC zero_page cycles 3;
opcode 0xE6 = INC zero_page cycles 5;
opcode 0xE8 = INX implied cycles 2;
opcode 0xE9 = SBC immediate cycles 2;
opcode 0xEA = NOP implied cycles 2;
opcode 0xEC = CPX absolute cycles 4;
opcode 0xED = SBC absolute cycles 4;
opcode 0xEE = INC absolute cycles 6;
opcode 0xF0 = BEQ relative cycles 2;
opcode 0xF1 = SBC indirect_indexed cycles 5;
opcode 0xF5 = SBC zero_page_x cycles 4;
opcode 0xF6 = INC zp_x cycles 6;
opcode 0xF8 = SED implied cycles 2;
opcode 0xF9 = SBC absolute_y cycles 4;
opcode 0xFD = SBC abs_x_read cycles 4;
opcode 0xFE = INC absolute_x cycles 7;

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
