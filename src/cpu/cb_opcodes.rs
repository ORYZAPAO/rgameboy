use super::Cpu;
use super::registers::*;
use crate::bus::Bus;

/// Execute a CB-prefixed opcode and return T-cycles consumed
pub fn execute(cpu: &mut Cpu, bus: &mut Bus, opcode: u8) -> u32 {
    // Decode the CB opcode structure:
    // Bits 7-6: operation group (0=rotate/shift, 1=BIT, 2=RES, 3=SET)
    // Bits 5-3: bit number (for BIT/RES/SET) or sub-operation (for rotate/shift)
    // Bits 2-0: register operand (B=0, C=1, D=2, E=3, H=4, L=5, (HL)=6, A=7)

    let reg_idx = opcode & 0x07;
    let bit = (opcode >> 3) & 0x07;
    let group = opcode >> 6;

    // Read the operand
    let val = read_reg(cpu, bus, reg_idx);
    let is_hl = reg_idx == 6;

    let result = match group {
        0 => {
            // Rotate/shift operations
            match bit {
                0 => rlc(cpu, val),
                1 => rrc(cpu, val),
                2 => rl(cpu, val),
                3 => rr(cpu, val),
                4 => sla(cpu, val),
                5 => sra(cpu, val),
                6 => swap(cpu, val),
                7 => srl(cpu, val),
                _ => unreachable!(),
            }
        }
        1 => {
            // BIT - test bit
            let result = val & (1 << bit);
            cpu.regs.set_flag(FLAG_Z, result == 0);
            cpu.regs.set_flag(FLAG_N, false);
            cpu.regs.set_flag(FLAG_H, true);
            return if is_hl { 12 } else { 8 };
        }
        2 => {
            // RES - reset bit
            val & !(1 << bit)
        }
        3 => {
            // SET - set bit
            val | (1 << bit)
        }
        _ => unreachable!(),
    };

    write_reg(cpu, bus, reg_idx, result);
    if is_hl { 16 } else { 8 }
}

fn read_reg(cpu: &Cpu, bus: &Bus, idx: u8) -> u8 {
    match idx {
        0 => cpu.regs.b,
        1 => cpu.regs.c,
        2 => cpu.regs.d,
        3 => cpu.regs.e,
        4 => cpu.regs.h,
        5 => cpu.regs.l,
        6 => bus.read_byte(cpu.regs.hl()),
        7 => cpu.regs.a,
        _ => unreachable!(),
    }
}

fn write_reg(cpu: &mut Cpu, bus: &mut Bus, idx: u8, val: u8) {
    match idx {
        0 => cpu.regs.b = val,
        1 => cpu.regs.c = val,
        2 => cpu.regs.d = val,
        3 => cpu.regs.e = val,
        4 => cpu.regs.h = val,
        5 => cpu.regs.l = val,
        6 => bus.write_byte(cpu.regs.hl(), val),
        7 => cpu.regs.a = val,
        _ => unreachable!(),
    }
}

fn rlc(cpu: &mut Cpu, val: u8) -> u8 {
    let c = val >> 7;
    let result = (val << 1) | c;
    cpu.regs.set_flag(FLAG_Z, result == 0);
    cpu.regs.set_flag(FLAG_N, false);
    cpu.regs.set_flag(FLAG_H, false);
    cpu.regs.set_flag(FLAG_C, c != 0);
    result
}

fn rrc(cpu: &mut Cpu, val: u8) -> u8 {
    let c = val & 1;
    let result = (val >> 1) | (c << 7);
    cpu.regs.set_flag(FLAG_Z, result == 0);
    cpu.regs.set_flag(FLAG_N, false);
    cpu.regs.set_flag(FLAG_H, false);
    cpu.regs.set_flag(FLAG_C, c != 0);
    result
}

fn rl(cpu: &mut Cpu, val: u8) -> u8 {
    let old_c = if cpu.regs.flag_c() { 1u8 } else { 0 };
    let new_c = val >> 7;
    let result = (val << 1) | old_c;
    cpu.regs.set_flag(FLAG_Z, result == 0);
    cpu.regs.set_flag(FLAG_N, false);
    cpu.regs.set_flag(FLAG_H, false);
    cpu.regs.set_flag(FLAG_C, new_c != 0);
    result
}

fn rr(cpu: &mut Cpu, val: u8) -> u8 {
    let old_c = if cpu.regs.flag_c() { 1u8 } else { 0 };
    let new_c = val & 1;
    let result = (val >> 1) | (old_c << 7);
    cpu.regs.set_flag(FLAG_Z, result == 0);
    cpu.regs.set_flag(FLAG_N, false);
    cpu.regs.set_flag(FLAG_H, false);
    cpu.regs.set_flag(FLAG_C, new_c != 0);
    result
}

fn sla(cpu: &mut Cpu, val: u8) -> u8 {
    let c = val >> 7;
    let result = val << 1;
    cpu.regs.set_flag(FLAG_Z, result == 0);
    cpu.regs.set_flag(FLAG_N, false);
    cpu.regs.set_flag(FLAG_H, false);
    cpu.regs.set_flag(FLAG_C, c != 0);
    result
}

fn sra(cpu: &mut Cpu, val: u8) -> u8 {
    let c = val & 1;
    let result = (val & 0x80) | (val >> 1); // Preserve bit 7
    cpu.regs.set_flag(FLAG_Z, result == 0);
    cpu.regs.set_flag(FLAG_N, false);
    cpu.regs.set_flag(FLAG_H, false);
    cpu.regs.set_flag(FLAG_C, c != 0);
    result
}

fn swap(cpu: &mut Cpu, val: u8) -> u8 {
    let result = (val >> 4) | (val << 4);
    cpu.regs.set_flag(FLAG_Z, result == 0);
    cpu.regs.set_flag(FLAG_N, false);
    cpu.regs.set_flag(FLAG_H, false);
    cpu.regs.set_flag(FLAG_C, false);
    result
}

fn srl(cpu: &mut Cpu, val: u8) -> u8 {
    let c = val & 1;
    let result = val >> 1;
    cpu.regs.set_flag(FLAG_Z, result == 0);
    cpu.regs.set_flag(FLAG_N, false);
    cpu.regs.set_flag(FLAG_H, false);
    cpu.regs.set_flag(FLAG_C, c != 0);
    result
}
