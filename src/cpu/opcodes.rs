use super::Cpu;
use super::registers::*;
use super::cb_opcodes;
use crate::bus::Bus;

/// Execute a single opcode and return T-cycles consumed
pub fn execute(cpu: &mut Cpu, bus: &mut Bus, opcode: u8) -> u32 {
    match opcode {
        // NOP
        0x00 => 4,

        // LD BC,d16
        0x01 => { let v = cpu.fetch_word(bus); cpu.regs.set_bc(v); 12 }
        // LD (BC),A
        0x02 => { bus.write_byte(cpu.regs.bc(), cpu.regs.a); 8 }
        // INC BC
        0x03 => { cpu.regs.set_bc(cpu.regs.bc().wrapping_add(1)); 8 }
        // INC B
        0x04 => { cpu.regs.b = cpu.alu_inc(cpu.regs.b); 4 }
        // DEC B
        0x05 => { cpu.regs.b = cpu.alu_dec(cpu.regs.b); 4 }
        // LD B,d8
        0x06 => { cpu.regs.b = cpu.fetch_byte(bus); 8 }
        // RLCA
        0x07 => {
            let c = cpu.regs.a >> 7;
            cpu.regs.a = (cpu.regs.a << 1) | c;
            cpu.regs.set_flag(FLAG_Z, false);
            cpu.regs.set_flag(FLAG_N, false);
            cpu.regs.set_flag(FLAG_H, false);
            cpu.regs.set_flag(FLAG_C, c != 0);
            4
        }
        // LD (a16),SP
        0x08 => { let addr = cpu.fetch_word(bus); bus.write_word(addr, cpu.regs.sp); 20 }
        // ADD HL,BC
        0x09 => { add_hl(cpu, cpu.regs.bc()); 8 }
        // LD A,(BC)
        0x0A => { cpu.regs.a = bus.read_byte(cpu.regs.bc()); 8 }
        // DEC BC
        0x0B => { cpu.regs.set_bc(cpu.regs.bc().wrapping_sub(1)); 8 }
        // INC C
        0x0C => { cpu.regs.c = cpu.alu_inc(cpu.regs.c); 4 }
        // DEC C
        0x0D => { cpu.regs.c = cpu.alu_dec(cpu.regs.c); 4 }
        // LD C,d8
        0x0E => { cpu.regs.c = cpu.fetch_byte(bus); 8 }
        // RRCA
        0x0F => {
            let c = cpu.regs.a & 1;
            cpu.regs.a = (cpu.regs.a >> 1) | (c << 7);
            cpu.regs.set_flag(FLAG_Z, false);
            cpu.regs.set_flag(FLAG_N, false);
            cpu.regs.set_flag(FLAG_H, false);
            cpu.regs.set_flag(FLAG_C, c != 0);
            4
        }

        // STOP
        0x10 => { cpu.fetch_byte(bus); 4 }

        // LD DE,d16
        0x11 => { let v = cpu.fetch_word(bus); cpu.regs.set_de(v); 12 }
        // LD (DE),A
        0x12 => { bus.write_byte(cpu.regs.de(), cpu.regs.a); 8 }
        // INC DE
        0x13 => { cpu.regs.set_de(cpu.regs.de().wrapping_add(1)); 8 }
        // INC D
        0x14 => { cpu.regs.d = cpu.alu_inc(cpu.regs.d); 4 }
        // DEC D
        0x15 => { cpu.regs.d = cpu.alu_dec(cpu.regs.d); 4 }
        // LD D,d8
        0x16 => { cpu.regs.d = cpu.fetch_byte(bus); 8 }
        // RLA
        0x17 => {
            let old_c = if cpu.regs.flag_c() { 1u8 } else { 0 };
            let new_c = cpu.regs.a >> 7;
            cpu.regs.a = (cpu.regs.a << 1) | old_c;
            cpu.regs.set_flag(FLAG_Z, false);
            cpu.regs.set_flag(FLAG_N, false);
            cpu.regs.set_flag(FLAG_H, false);
            cpu.regs.set_flag(FLAG_C, new_c != 0);
            4
        }
        // JR r8
        0x18 => { jr(cpu, bus, true) }
        // ADD HL,DE
        0x19 => { add_hl(cpu, cpu.regs.de()); 8 }
        // LD A,(DE)
        0x1A => { cpu.regs.a = bus.read_byte(cpu.regs.de()); 8 }
        // DEC DE
        0x1B => { cpu.regs.set_de(cpu.regs.de().wrapping_sub(1)); 8 }
        // INC E
        0x1C => { cpu.regs.e = cpu.alu_inc(cpu.regs.e); 4 }
        // DEC E
        0x1D => { cpu.regs.e = cpu.alu_dec(cpu.regs.e); 4 }
        // LD E,d8
        0x1E => { cpu.regs.e = cpu.fetch_byte(bus); 8 }
        // RRA
        0x1F => {
            let old_c = if cpu.regs.flag_c() { 1u8 } else { 0 };
            let new_c = cpu.regs.a & 1;
            cpu.regs.a = (cpu.regs.a >> 1) | (old_c << 7);
            cpu.regs.set_flag(FLAG_Z, false);
            cpu.regs.set_flag(FLAG_N, false);
            cpu.regs.set_flag(FLAG_H, false);
            cpu.regs.set_flag(FLAG_C, new_c != 0);
            4
        }

        // JR NZ,r8
        0x20 => { jr(cpu, bus, !cpu.regs.flag_z()) }
        // LD HL,d16
        0x21 => { let v = cpu.fetch_word(bus); cpu.regs.set_hl(v); 12 }
        // LD (HL+),A
        0x22 => { let hl = cpu.regs.hl(); bus.write_byte(hl, cpu.regs.a); cpu.regs.set_hl(hl.wrapping_add(1)); 8 }
        // INC HL
        0x23 => { cpu.regs.set_hl(cpu.regs.hl().wrapping_add(1)); 8 }
        // INC H
        0x24 => { cpu.regs.h = cpu.alu_inc(cpu.regs.h); 4 }
        // DEC H
        0x25 => { cpu.regs.h = cpu.alu_dec(cpu.regs.h); 4 }
        // LD H,d8
        0x26 => { cpu.regs.h = cpu.fetch_byte(bus); 8 }
        // DAA
        0x27 => { daa(cpu); 4 }
        // JR Z,r8
        0x28 => { jr(cpu, bus, cpu.regs.flag_z()) }
        // ADD HL,HL
        0x29 => { add_hl(cpu, cpu.regs.hl()); 8 }
        // LD A,(HL+)
        0x2A => { let hl = cpu.regs.hl(); cpu.regs.a = bus.read_byte(hl); cpu.regs.set_hl(hl.wrapping_add(1)); 8 }
        // DEC HL
        0x2B => { cpu.regs.set_hl(cpu.regs.hl().wrapping_sub(1)); 8 }
        // INC L
        0x2C => { cpu.regs.l = cpu.alu_inc(cpu.regs.l); 4 }
        // DEC L
        0x2D => { cpu.regs.l = cpu.alu_dec(cpu.regs.l); 4 }
        // LD L,d8
        0x2E => { cpu.regs.l = cpu.fetch_byte(bus); 8 }
        // CPL
        0x2F => {
            cpu.regs.a = !cpu.regs.a;
            cpu.regs.set_flag(FLAG_N, true);
            cpu.regs.set_flag(FLAG_H, true);
            4
        }

        // JR NC,r8
        0x30 => { jr(cpu, bus, !cpu.regs.flag_c()) }
        // LD SP,d16
        0x31 => { cpu.regs.sp = cpu.fetch_word(bus); 12 }
        // LD (HL-),A
        0x32 => { let hl = cpu.regs.hl(); bus.write_byte(hl, cpu.regs.a); cpu.regs.set_hl(hl.wrapping_sub(1)); 8 }
        // INC SP
        0x33 => { cpu.regs.sp = cpu.regs.sp.wrapping_add(1); 8 }
        // INC (HL)
        0x34 => { let addr = cpu.regs.hl(); let v = bus.read_byte(addr); let r = cpu.alu_inc(v); bus.write_byte(addr, r); 12 }
        // DEC (HL)
        0x35 => { let addr = cpu.regs.hl(); let v = bus.read_byte(addr); let r = cpu.alu_dec(v); bus.write_byte(addr, r); 12 }
        // LD (HL),d8
        0x36 => { let v = cpu.fetch_byte(bus); bus.write_byte(cpu.regs.hl(), v); 12 }
        // SCF
        0x37 => {
            cpu.regs.set_flag(FLAG_N, false);
            cpu.regs.set_flag(FLAG_H, false);
            cpu.regs.set_flag(FLAG_C, true);
            4
        }
        // JR C,r8
        0x38 => { jr(cpu, bus, cpu.regs.flag_c()) }
        // ADD HL,SP
        0x39 => { add_hl(cpu, cpu.regs.sp); 8 }
        // LD A,(HL-)
        0x3A => { let hl = cpu.regs.hl(); cpu.regs.a = bus.read_byte(hl); cpu.regs.set_hl(hl.wrapping_sub(1)); 8 }
        // DEC SP
        0x3B => { cpu.regs.sp = cpu.regs.sp.wrapping_sub(1); 8 }
        // INC A
        0x3C => { cpu.regs.a = cpu.alu_inc(cpu.regs.a); 4 }
        // DEC A
        0x3D => { cpu.regs.a = cpu.alu_dec(cpu.regs.a); 4 }
        // LD A,d8
        0x3E => { cpu.regs.a = cpu.fetch_byte(bus); 8 }
        // CCF
        0x3F => {
            let c = cpu.regs.flag_c();
            cpu.regs.set_flag(FLAG_N, false);
            cpu.regs.set_flag(FLAG_H, false);
            cpu.regs.set_flag(FLAG_C, !c);
            4
        }

        // LD B,B..L / (HL)
        0x40 => 4, // LD B,B
        0x41 => { cpu.regs.b = cpu.regs.c; 4 }
        0x42 => { cpu.regs.b = cpu.regs.d; 4 }
        0x43 => { cpu.regs.b = cpu.regs.e; 4 }
        0x44 => { cpu.regs.b = cpu.regs.h; 4 }
        0x45 => { cpu.regs.b = cpu.regs.l; 4 }
        0x46 => { cpu.regs.b = bus.read_byte(cpu.regs.hl()); 8 }
        0x47 => { cpu.regs.b = cpu.regs.a; 4 }

        // LD C,B..L / (HL) / A
        0x48 => { cpu.regs.c = cpu.regs.b; 4 }
        0x49 => 4, // LD C,C
        0x4A => { cpu.regs.c = cpu.regs.d; 4 }
        0x4B => { cpu.regs.c = cpu.regs.e; 4 }
        0x4C => { cpu.regs.c = cpu.regs.h; 4 }
        0x4D => { cpu.regs.c = cpu.regs.l; 4 }
        0x4E => { cpu.regs.c = bus.read_byte(cpu.regs.hl()); 8 }
        0x4F => { cpu.regs.c = cpu.regs.a; 4 }

        // LD D,*
        0x50 => { cpu.regs.d = cpu.regs.b; 4 }
        0x51 => { cpu.regs.d = cpu.regs.c; 4 }
        0x52 => 4, // LD D,D
        0x53 => { cpu.regs.d = cpu.regs.e; 4 }
        0x54 => { cpu.regs.d = cpu.regs.h; 4 }
        0x55 => { cpu.regs.d = cpu.regs.l; 4 }
        0x56 => { cpu.regs.d = bus.read_byte(cpu.regs.hl()); 8 }
        0x57 => { cpu.regs.d = cpu.regs.a; 4 }

        // LD E,*
        0x58 => { cpu.regs.e = cpu.regs.b; 4 }
        0x59 => { cpu.regs.e = cpu.regs.c; 4 }
        0x5A => { cpu.regs.e = cpu.regs.d; 4 }
        0x5B => 4, // LD E,E
        0x5C => { cpu.regs.e = cpu.regs.h; 4 }
        0x5D => { cpu.regs.e = cpu.regs.l; 4 }
        0x5E => { cpu.regs.e = bus.read_byte(cpu.regs.hl()); 8 }
        0x5F => { cpu.regs.e = cpu.regs.a; 4 }

        // LD H,*
        0x60 => { cpu.regs.h = cpu.regs.b; 4 }
        0x61 => { cpu.regs.h = cpu.regs.c; 4 }
        0x62 => { cpu.regs.h = cpu.regs.d; 4 }
        0x63 => { cpu.regs.h = cpu.regs.e; 4 }
        0x64 => 4, // LD H,H
        0x65 => { cpu.regs.h = cpu.regs.l; 4 }
        0x66 => { cpu.regs.h = bus.read_byte(cpu.regs.hl()); 8 }
        0x67 => { cpu.regs.h = cpu.regs.a; 4 }

        // LD L,*
        0x68 => { cpu.regs.l = cpu.regs.b; 4 }
        0x69 => { cpu.regs.l = cpu.regs.c; 4 }
        0x6A => { cpu.regs.l = cpu.regs.d; 4 }
        0x6B => { cpu.regs.l = cpu.regs.e; 4 }
        0x6C => { cpu.regs.l = cpu.regs.h; 4 }
        0x6D => 4, // LD L,L
        0x6E => { cpu.regs.l = bus.read_byte(cpu.regs.hl()); 8 }
        0x6F => { cpu.regs.l = cpu.regs.a; 4 }

        // LD (HL),*
        0x70 => { bus.write_byte(cpu.regs.hl(), cpu.regs.b); 8 }
        0x71 => { bus.write_byte(cpu.regs.hl(), cpu.regs.c); 8 }
        0x72 => { bus.write_byte(cpu.regs.hl(), cpu.regs.d); 8 }
        0x73 => { bus.write_byte(cpu.regs.hl(), cpu.regs.e); 8 }
        0x74 => { bus.write_byte(cpu.regs.hl(), cpu.regs.h); 8 }
        0x75 => { bus.write_byte(cpu.regs.hl(), cpu.regs.l); 8 }
        // HALT
        0x76 => { cpu.halted = true; 4 }
        0x77 => { bus.write_byte(cpu.regs.hl(), cpu.regs.a); 8 }

        // LD A,*
        0x78 => { cpu.regs.a = cpu.regs.b; 4 }
        0x79 => { cpu.regs.a = cpu.regs.c; 4 }
        0x7A => { cpu.regs.a = cpu.regs.d; 4 }
        0x7B => { cpu.regs.a = cpu.regs.e; 4 }
        0x7C => { cpu.regs.a = cpu.regs.h; 4 }
        0x7D => { cpu.regs.a = cpu.regs.l; 4 }
        0x7E => { cpu.regs.a = bus.read_byte(cpu.regs.hl()); 8 }
        0x7F => 4, // LD A,A

        // ADD A,*
        0x80 => { cpu.alu_add(cpu.regs.b); 4 }
        0x81 => { cpu.alu_add(cpu.regs.c); 4 }
        0x82 => { cpu.alu_add(cpu.regs.d); 4 }
        0x83 => { cpu.alu_add(cpu.regs.e); 4 }
        0x84 => { cpu.alu_add(cpu.regs.h); 4 }
        0x85 => { cpu.alu_add(cpu.regs.l); 4 }
        0x86 => { let v = bus.read_byte(cpu.regs.hl()); cpu.alu_add(v); 8 }
        0x87 => { cpu.alu_add(cpu.regs.a); 4 }

        // ADC A,*
        0x88 => { cpu.alu_adc(cpu.regs.b); 4 }
        0x89 => { cpu.alu_adc(cpu.regs.c); 4 }
        0x8A => { cpu.alu_adc(cpu.regs.d); 4 }
        0x8B => { cpu.alu_adc(cpu.regs.e); 4 }
        0x8C => { cpu.alu_adc(cpu.regs.h); 4 }
        0x8D => { cpu.alu_adc(cpu.regs.l); 4 }
        0x8E => { let v = bus.read_byte(cpu.regs.hl()); cpu.alu_adc(v); 8 }
        0x8F => { cpu.alu_adc(cpu.regs.a); 4 }

        // SUB *
        0x90 => { cpu.alu_sub(cpu.regs.b); 4 }
        0x91 => { cpu.alu_sub(cpu.regs.c); 4 }
        0x92 => { cpu.alu_sub(cpu.regs.d); 4 }
        0x93 => { cpu.alu_sub(cpu.regs.e); 4 }
        0x94 => { cpu.alu_sub(cpu.regs.h); 4 }
        0x95 => { cpu.alu_sub(cpu.regs.l); 4 }
        0x96 => { let v = bus.read_byte(cpu.regs.hl()); cpu.alu_sub(v); 8 }
        0x97 => { cpu.alu_sub(cpu.regs.a); 4 }

        // SBC A,*
        0x98 => { cpu.alu_sbc(cpu.regs.b); 4 }
        0x99 => { cpu.alu_sbc(cpu.regs.c); 4 }
        0x9A => { cpu.alu_sbc(cpu.regs.d); 4 }
        0x9B => { cpu.alu_sbc(cpu.regs.e); 4 }
        0x9C => { cpu.alu_sbc(cpu.regs.h); 4 }
        0x9D => { cpu.alu_sbc(cpu.regs.l); 4 }
        0x9E => { let v = bus.read_byte(cpu.regs.hl()); cpu.alu_sbc(v); 8 }
        0x9F => { cpu.alu_sbc(cpu.regs.a); 4 }

        // AND *
        0xA0 => { cpu.alu_and(cpu.regs.b); 4 }
        0xA1 => { cpu.alu_and(cpu.regs.c); 4 }
        0xA2 => { cpu.alu_and(cpu.regs.d); 4 }
        0xA3 => { cpu.alu_and(cpu.regs.e); 4 }
        0xA4 => { cpu.alu_and(cpu.regs.h); 4 }
        0xA5 => { cpu.alu_and(cpu.regs.l); 4 }
        0xA6 => { let v = bus.read_byte(cpu.regs.hl()); cpu.alu_and(v); 8 }
        0xA7 => { cpu.alu_and(cpu.regs.a); 4 }

        // XOR *
        0xA8 => { cpu.alu_xor(cpu.regs.b); 4 }
        0xA9 => { cpu.alu_xor(cpu.regs.c); 4 }
        0xAA => { cpu.alu_xor(cpu.regs.d); 4 }
        0xAB => { cpu.alu_xor(cpu.regs.e); 4 }
        0xAC => { cpu.alu_xor(cpu.regs.h); 4 }
        0xAD => { cpu.alu_xor(cpu.regs.l); 4 }
        0xAE => { let v = bus.read_byte(cpu.regs.hl()); cpu.alu_xor(v); 8 }
        0xAF => { cpu.alu_xor(cpu.regs.a); 4 }

        // OR *
        0xB0 => { cpu.alu_or(cpu.regs.b); 4 }
        0xB1 => { cpu.alu_or(cpu.regs.c); 4 }
        0xB2 => { cpu.alu_or(cpu.regs.d); 4 }
        0xB3 => { cpu.alu_or(cpu.regs.e); 4 }
        0xB4 => { cpu.alu_or(cpu.regs.h); 4 }
        0xB5 => { cpu.alu_or(cpu.regs.l); 4 }
        0xB6 => { let v = bus.read_byte(cpu.regs.hl()); cpu.alu_or(v); 8 }
        0xB7 => { cpu.alu_or(cpu.regs.a); 4 }

        // CP *
        0xB8 => { cpu.alu_cp(cpu.regs.b); 4 }
        0xB9 => { cpu.alu_cp(cpu.regs.c); 4 }
        0xBA => { cpu.alu_cp(cpu.regs.d); 4 }
        0xBB => { cpu.alu_cp(cpu.regs.e); 4 }
        0xBC => { cpu.alu_cp(cpu.regs.h); 4 }
        0xBD => { cpu.alu_cp(cpu.regs.l); 4 }
        0xBE => { let v = bus.read_byte(cpu.regs.hl()); cpu.alu_cp(v); 8 }
        0xBF => { cpu.alu_cp(cpu.regs.a); 4 }

        // RET NZ
        0xC0 => { if !cpu.regs.flag_z() { cpu.regs.pc = cpu.pop_word(bus); 20 } else { 8 } }
        // POP BC
        0xC1 => { let v = cpu.pop_word(bus); cpu.regs.set_bc(v); 12 }
        // JP NZ,a16
        0xC2 => { let addr = cpu.fetch_word(bus); if !cpu.regs.flag_z() { cpu.regs.pc = addr; 16 } else { 12 } }
        // JP a16
        0xC3 => { cpu.regs.pc = cpu.fetch_word(bus); 16 }
        // CALL NZ,a16
        0xC4 => { let addr = cpu.fetch_word(bus); if !cpu.regs.flag_z() { cpu.push_word(bus, cpu.regs.pc); cpu.regs.pc = addr; 24 } else { 12 } }
        // PUSH BC
        0xC5 => { cpu.push_word(bus, cpu.regs.bc()); 16 }
        // ADD A,d8
        0xC6 => { let v = cpu.fetch_byte(bus); cpu.alu_add(v); 8 }
        // RST 00H
        0xC7 => { cpu.push_word(bus, cpu.regs.pc); cpu.regs.pc = 0x00; 16 }
        // RET Z
        0xC8 => { if cpu.regs.flag_z() { cpu.regs.pc = cpu.pop_word(bus); 20 } else { 8 } }
        // RET
        0xC9 => { cpu.regs.pc = cpu.pop_word(bus); 16 }
        // JP Z,a16
        0xCA => { let addr = cpu.fetch_word(bus); if cpu.regs.flag_z() { cpu.regs.pc = addr; 16 } else { 12 } }
        // CB prefix
        0xCB => { let cb_op = cpu.fetch_byte(bus); cb_opcodes::execute(cpu, bus, cb_op) }
        // CALL Z,a16
        0xCC => { let addr = cpu.fetch_word(bus); if cpu.regs.flag_z() { cpu.push_word(bus, cpu.regs.pc); cpu.regs.pc = addr; 24 } else { 12 } }
        // CALL a16
        0xCD => { let addr = cpu.fetch_word(bus); cpu.push_word(bus, cpu.regs.pc); cpu.regs.pc = addr; 24 }
        // ADC A,d8
        0xCE => { let v = cpu.fetch_byte(bus); cpu.alu_adc(v); 8 }
        // RST 08H
        0xCF => { cpu.push_word(bus, cpu.regs.pc); cpu.regs.pc = 0x08; 16 }

        // RET NC
        0xD0 => { if !cpu.regs.flag_c() { cpu.regs.pc = cpu.pop_word(bus); 20 } else { 8 } }
        // POP DE
        0xD1 => { let v = cpu.pop_word(bus); cpu.regs.set_de(v); 12 }
        // JP NC,a16
        0xD2 => { let addr = cpu.fetch_word(bus); if !cpu.regs.flag_c() { cpu.regs.pc = addr; 16 } else { 12 } }
        // (unused 0xD3)
        0xD3 => 4,
        // CALL NC,a16
        0xD4 => { let addr = cpu.fetch_word(bus); if !cpu.regs.flag_c() { cpu.push_word(bus, cpu.regs.pc); cpu.regs.pc = addr; 24 } else { 12 } }
        // PUSH DE
        0xD5 => { cpu.push_word(bus, cpu.regs.de()); 16 }
        // SUB d8
        0xD6 => { let v = cpu.fetch_byte(bus); cpu.alu_sub(v); 8 }
        // RST 10H
        0xD7 => { cpu.push_word(bus, cpu.regs.pc); cpu.regs.pc = 0x10; 16 }
        // RET C
        0xD8 => { if cpu.regs.flag_c() { cpu.regs.pc = cpu.pop_word(bus); 20 } else { 8 } }
        // RETI
        0xD9 => { cpu.regs.pc = cpu.pop_word(bus); cpu.ime = true; 16 }
        // JP C,a16
        0xDA => { let addr = cpu.fetch_word(bus); if cpu.regs.flag_c() { cpu.regs.pc = addr; 16 } else { 12 } }
        // (unused 0xDB)
        0xDB => 4,
        // CALL C,a16
        0xDC => { let addr = cpu.fetch_word(bus); if cpu.regs.flag_c() { cpu.push_word(bus, cpu.regs.pc); cpu.regs.pc = addr; 24 } else { 12 } }
        // (unused 0xDD)
        0xDD => 4,
        // SBC A,d8
        0xDE => { let v = cpu.fetch_byte(bus); cpu.alu_sbc(v); 8 }
        // RST 18H
        0xDF => { cpu.push_word(bus, cpu.regs.pc); cpu.regs.pc = 0x18; 16 }

        // LDH (a8),A
        0xE0 => { let offset = cpu.fetch_byte(bus) as u16; bus.write_byte(0xFF00 + offset, cpu.regs.a); 12 }
        // POP HL
        0xE1 => { let v = cpu.pop_word(bus); cpu.regs.set_hl(v); 12 }
        // LD (C),A
        0xE2 => { bus.write_byte(0xFF00 + cpu.regs.c as u16, cpu.regs.a); 8 }
        // (unused 0xE3, 0xE4)
        0xE3 => 4,
        0xE4 => 4,
        // PUSH HL
        0xE5 => { cpu.push_word(bus, cpu.regs.hl()); 16 }
        // AND d8
        0xE6 => { let v = cpu.fetch_byte(bus); cpu.alu_and(v); 8 }
        // RST 20H
        0xE7 => { cpu.push_word(bus, cpu.regs.pc); cpu.regs.pc = 0x20; 16 }
        // ADD SP,r8
        0xE8 => {
            let offset = cpu.fetch_byte(bus) as i8 as i16 as u16;
            let sp = cpu.regs.sp;
            cpu.regs.set_flag(FLAG_Z, false);
            cpu.regs.set_flag(FLAG_N, false);
            cpu.regs.set_flag(FLAG_H, (sp & 0x0F) + (offset & 0x0F) > 0x0F);
            cpu.regs.set_flag(FLAG_C, (sp & 0xFF) + (offset & 0xFF) > 0xFF);
            cpu.regs.sp = sp.wrapping_add(offset);
            16
        }
        // JP (HL)
        0xE9 => { cpu.regs.pc = cpu.regs.hl(); 4 }
        // LD (a16),A
        0xEA => { let addr = cpu.fetch_word(bus); bus.write_byte(addr, cpu.regs.a); 16 }
        // (unused 0xEB, 0xEC, 0xED)
        0xEB => 4,
        0xEC => 4,
        0xED => 4,
        // XOR d8
        0xEE => { let v = cpu.fetch_byte(bus); cpu.alu_xor(v); 8 }
        // RST 28H
        0xEF => { cpu.push_word(bus, cpu.regs.pc); cpu.regs.pc = 0x28; 16 }

        // LDH A,(a8)
        0xF0 => { let offset = cpu.fetch_byte(bus) as u16; cpu.regs.a = bus.read_byte(0xFF00 + offset); 12 }
        // POP AF
        0xF1 => { let v = cpu.pop_word(bus); cpu.regs.set_af(v); 12 }
        // LD A,(C)
        0xF2 => { cpu.regs.a = bus.read_byte(0xFF00 + cpu.regs.c as u16); 8 }
        // DI
        0xF3 => { cpu.ime = false; 4 }
        // (unused 0xF4)
        0xF4 => 4,
        // PUSH AF
        0xF5 => { cpu.push_word(bus, cpu.regs.af()); 16 }
        // OR d8
        0xF6 => { let v = cpu.fetch_byte(bus); cpu.alu_or(v); 8 }
        // RST 30H
        0xF7 => { cpu.push_word(bus, cpu.regs.pc); cpu.regs.pc = 0x30; 16 }
        // LD HL,SP+r8
        0xF8 => {
            let offset = cpu.fetch_byte(bus) as i8 as i16 as u16;
            let sp = cpu.regs.sp;
            cpu.regs.set_flag(FLAG_Z, false);
            cpu.regs.set_flag(FLAG_N, false);
            cpu.regs.set_flag(FLAG_H, (sp & 0x0F) + (offset & 0x0F) > 0x0F);
            cpu.regs.set_flag(FLAG_C, (sp & 0xFF) + (offset & 0xFF) > 0xFF);
            cpu.regs.set_hl(sp.wrapping_add(offset));
            12
        }
        // LD SP,HL
        0xF9 => { cpu.regs.sp = cpu.regs.hl(); 8 }
        // LD A,(a16)
        0xFA => { let addr = cpu.fetch_word(bus); cpu.regs.a = bus.read_byte(addr); 16 }
        // EI
        0xFB => { cpu.enable_interrupts_delayed(); 4 }
        // (unused 0xFC, 0xFD)
        0xFC => 4,
        0xFD => 4,
        // CP d8
        0xFE => { let v = cpu.fetch_byte(bus); cpu.alu_cp(v); 8 }
        // RST 38H
        0xFF => { cpu.push_word(bus, cpu.regs.pc); cpu.regs.pc = 0x38; 16 }
    }
}

fn add_hl(cpu: &mut Cpu, val: u16) {
    let hl = cpu.regs.hl();
    let result = hl as u32 + val as u32;
    cpu.regs.set_hl(result as u16);
    cpu.regs.set_flag(FLAG_N, false);
    cpu.regs.set_flag(FLAG_H, (hl & 0x0FFF) + (val & 0x0FFF) > 0x0FFF);
    cpu.regs.set_flag(FLAG_C, result > 0xFFFF);
}

fn jr(cpu: &mut Cpu, bus: &Bus, condition: bool) -> u32 {
    let offset = cpu.fetch_byte(bus) as i8;
    if condition {
        cpu.regs.pc = (cpu.regs.pc as i32 + offset as i32) as u16;
        12
    } else {
        8
    }
}

fn daa(cpu: &mut Cpu) {
    let mut a = cpu.regs.a;
    let mut adjust = 0u8;

    if cpu.regs.flag_n() {
        // After subtraction
        if cpu.regs.flag_h() {
            adjust |= 0x06;
        }
        if cpu.regs.flag_c() {
            adjust |= 0x60;
        }
        a = a.wrapping_sub(adjust);
    } else {
        // After addition
        if cpu.regs.flag_h() || (a & 0x0F) > 9 {
            adjust |= 0x06;
        }
        if cpu.regs.flag_c() || a > 0x99 {
            adjust |= 0x60;
        }
        a = a.wrapping_add(adjust);
    }

    cpu.regs.a = a;
    cpu.regs.set_flag(FLAG_Z, a == 0);
    cpu.regs.set_flag(FLAG_H, false);
    if adjust & 0x60 != 0 {
        cpu.regs.set_flag(FLAG_C, true);
    }
}
