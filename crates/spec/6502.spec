# NMOS 6502 base declarations, optional opcodes and variant overlays.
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
    rmw: read_modify_write;
}

mode indirect_indexed = indirect_indexed {
    read: page_cross_penalty;
    write: always_dummy;
    rmw: read_modify_write;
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

op ANC : read { semantics: anc; flags: [N,Z,C]; }
op ALR : read { semantics: alr; flags: [N,Z,C]; }
op ARR : read { semantics: arr; flags: [N,Z,C,V]; }
op AXS : read { semantics: axs; flags: [N,Z,C]; }
op SHX : write { semantics: shx; flags: []; }
op SHY : write { semantics: shy; flags: []; }
op LAX : read { semantics: lax; flags: [N,Z]; }
op SAX : write { semantics: sax; flags: []; }
op SKIP : read { semantics: discard; flags: []; }
op SLO : rmw { semantics: slo; flags: [N,Z,C]; }
op RLA : rmw { semantics: rla; flags: [N,Z,C]; }
op SRE : rmw { semantics: sre; flags: [N,Z,C]; }
op RRA : rmw { semantics: rra; flags: [N,V,Z,C]; }
op DCP : rmw { semantics: dcp; flags: [N,Z,C]; }
op ISC : rmw { semantics: isc; flags: [N,V,Z,C]; }

table undocumented {
    opcode 0x0B = ANC immediate cycles 2;
    opcode 0x2B = ANC immediate cycles 2;
    opcode 0x4B = ALR immediate cycles 2;
    opcode 0x6B = ARR immediate cycles 2;
    opcode 0xAB = LAX immediate cycles 2;
    opcode 0xCB = AXS immediate cycles 2;
    opcode 0x9C = SHY absolute_x cycles 5;
    opcode 0x9E = SHX absolute_y cycles 5;
    opcode 0xA3 = LAX indexed_indirect cycles 6;
    opcode 0xA7 = LAX zero_page cycles 3;
    opcode 0xAF = LAX absolute cycles 4;
    opcode 0xB3 = LAX indirect_indexed cycles 5;
    opcode 0xB7 = LAX zero_page_y cycles 4;
    opcode 0xBF = LAX absolute_y cycles 4;
    opcode 0x83 = SAX indexed_indirect cycles 6;
    opcode 0x87 = SAX zero_page cycles 3;
    opcode 0x8F = SAX absolute cycles 4;
    opcode 0x97 = SAX zero_page_y cycles 4;
    opcode 0xEB = SBC immediate cycles 2;
    opcode 0x1A = NOP implied cycles 2;
    opcode 0x3A = NOP implied cycles 2;
    opcode 0x5A = NOP implied cycles 2;
    opcode 0x7A = NOP implied cycles 2;
    opcode 0xDA = NOP implied cycles 2;
    opcode 0xFA = NOP implied cycles 2;
    opcode 0x80 = SKIP immediate cycles 2;
    opcode 0x82 = SKIP immediate cycles 2;
    opcode 0x89 = SKIP immediate cycles 2;
    opcode 0xC2 = SKIP immediate cycles 2;
    opcode 0xE2 = SKIP immediate cycles 2;
    opcode 0x04 = SKIP zero_page cycles 3;
    opcode 0x44 = SKIP zero_page cycles 3;
    opcode 0x64 = SKIP zero_page cycles 3;
    opcode 0x14 = SKIP zp_x cycles 4;
    opcode 0x34 = SKIP zp_x cycles 4;
    opcode 0x54 = SKIP zp_x cycles 4;
    opcode 0x74 = SKIP zp_x cycles 4;
    opcode 0xD4 = SKIP zp_x cycles 4;
    opcode 0xF4 = SKIP zp_x cycles 4;
    opcode 0x0C = SKIP absolute cycles 4;
    opcode 0x1C = SKIP absolute_x cycles 4;
    opcode 0x3C = SKIP absolute_x cycles 4;
    opcode 0x5C = SKIP absolute_x cycles 4;
    opcode 0x7C = SKIP absolute_x cycles 4;
    opcode 0xDC = SKIP absolute_x cycles 4;
    opcode 0xFC = SKIP absolute_x cycles 4;
    opcode 0x03 = SLO indexed_indirect cycles 8;
    opcode 0x07 = SLO zero_page cycles 5;
    opcode 0x0F = SLO absolute cycles 6;
    opcode 0x13 = SLO indirect_indexed cycles 8;
    opcode 0x17 = SLO zp_x cycles 6;
    opcode 0x1B = SLO absolute_y cycles 7;
    opcode 0x1F = SLO absolute_x cycles 7;
    opcode 0x23 = RLA indexed_indirect cycles 8;
    opcode 0x27 = RLA zero_page cycles 5;
    opcode 0x2F = RLA absolute cycles 6;
    opcode 0x33 = RLA indirect_indexed cycles 8;
    opcode 0x37 = RLA zp_x cycles 6;
    opcode 0x3B = RLA absolute_y cycles 7;
    opcode 0x3F = RLA absolute_x cycles 7;
    opcode 0x43 = SRE indexed_indirect cycles 8;
    opcode 0x47 = SRE zero_page cycles 5;
    opcode 0x4F = SRE absolute cycles 6;
    opcode 0x53 = SRE indirect_indexed cycles 8;
    opcode 0x57 = SRE zp_x cycles 6;
    opcode 0x5B = SRE absolute_y cycles 7;
    opcode 0x5F = SRE absolute_x cycles 7;
    opcode 0x63 = RRA indexed_indirect cycles 8;
    opcode 0x67 = RRA zero_page cycles 5;
    opcode 0x6F = RRA absolute cycles 6;
    opcode 0x73 = RRA indirect_indexed cycles 8;
    opcode 0x77 = RRA zp_x cycles 6;
    opcode 0x7B = RRA absolute_y cycles 7;
    opcode 0x7F = RRA absolute_x cycles 7;
    opcode 0xC3 = DCP indexed_indirect cycles 8;
    opcode 0xC7 = DCP zero_page cycles 5;
    opcode 0xCF = DCP absolute cycles 6;
    opcode 0xD3 = DCP indirect_indexed cycles 8;
    opcode 0xD7 = DCP zp_x cycles 6;
    opcode 0xDB = DCP absolute_y cycles 7;
    opcode 0xDF = DCP absolute_x cycles 7;
    opcode 0xE3 = ISC indexed_indirect cycles 8;
    opcode 0xE7 = ISC zero_page cycles 5;
    opcode 0xEF = ISC absolute cycles 6;
    opcode 0xF3 = ISC indirect_indexed cycles 8;
    opcode 0xF7 = ISC zp_x cycles 6;
    opcode 0xFB = ISC absolute_y cycles 7;
    opcode 0xFF = ISC absolute_x cycles 7;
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
