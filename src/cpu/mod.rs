pub mod registers;
pub mod opcodes;
pub mod cb_opcodes;

use registers::*;
use crate::bus::Bus;
use crate::interrupts::Interrupts;

pub struct Cpu {
    pub regs: Registers,
    pub ime: bool,      // Interrupt Master Enable
    pub halted: bool,
    ime_pending: bool,   // EI enables IME after the next instruction
}

impl Cpu {
    pub fn new() -> Self {
        Cpu {
            regs: Registers::new(),
            ime: false,
            halted: false,
            ime_pending: false,
        }
    }

    /// Execute one instruction and return T-cycles consumed
    pub fn step(&mut self, bus: &mut Bus) -> u32 {
        // Handle pending EI
        if self.ime_pending {
            self.ime = true;
            self.ime_pending = false;
        }

        // Handle interrupts
        if let Some(cycles) = self.handle_interrupts(bus) {
            return cycles;
        }

        if self.halted {
            return 4; // HALT consumes 4 cycles per step
        }

        let opcode = self.fetch_byte(bus);
        opcodes::execute(self, bus, opcode)
    }

    fn handle_interrupts(&mut self, bus: &mut Bus) -> Option<u32> {
        let pending = bus.interrupts.pending();
        if pending.is_none() {
            return None;
        }

        // Any pending interrupt exits HALT, even if IME is off
        if self.halted {
            self.halted = false;
        }

        if !self.ime {
            return None;
        }

        let interrupt = pending.unwrap();
        self.ime = false;
        bus.interrupts.acknowledge(interrupt);

        // Push PC onto stack
        self.regs.sp = self.regs.sp.wrapping_sub(2);
        bus.write_word(self.regs.sp, self.regs.pc);

        // Jump to interrupt vector
        self.regs.pc = Interrupts::vector(interrupt);

        Some(20) // Interrupt dispatch takes 20 cycles
    }

    // Helper: fetch byte at PC and increment PC
    pub fn fetch_byte(&mut self, bus: &Bus) -> u8 {
        let val = bus.read_byte(self.regs.pc);
        self.regs.pc = self.regs.pc.wrapping_add(1);
        val
    }

    // Helper: fetch word at PC and increment PC by 2
    pub fn fetch_word(&mut self, bus: &Bus) -> u16 {
        let lo = self.fetch_byte(bus) as u16;
        let hi = self.fetch_byte(bus) as u16;
        (hi << 8) | lo
    }

    // Stack operations
    pub fn push_word(&mut self, bus: &mut Bus, val: u16) {
        self.regs.sp = self.regs.sp.wrapping_sub(2);
        bus.write_word(self.regs.sp, val);
    }

    pub fn pop_word(&mut self, bus: &mut Bus) -> u16 {
        let val = bus.read_word(self.regs.sp);
        self.regs.sp = self.regs.sp.wrapping_add(2);
        val
    }

    // ALU operations
    pub fn alu_add(&mut self, val: u8) {
        let a = self.regs.a;
        let result = a as u16 + val as u16;
        self.regs.a = result as u8;
        self.regs.set_flag(FLAG_Z, self.regs.a == 0);
        self.regs.set_flag(FLAG_N, false);
        self.regs.set_flag(FLAG_H, (a & 0x0F) + (val & 0x0F) > 0x0F);
        self.regs.set_flag(FLAG_C, result > 0xFF);
    }

    pub fn alu_adc(&mut self, val: u8) {
        let a = self.regs.a;
        let c = if self.regs.flag_c() { 1u8 } else { 0 };
        let result = a as u16 + val as u16 + c as u16;
        self.regs.a = result as u8;
        self.regs.set_flag(FLAG_Z, self.regs.a == 0);
        self.regs.set_flag(FLAG_N, false);
        self.regs.set_flag(FLAG_H, (a & 0x0F) + (val & 0x0F) + c > 0x0F);
        self.regs.set_flag(FLAG_C, result > 0xFF);
    }

    pub fn alu_sub(&mut self, val: u8) {
        let a = self.regs.a;
        let result = a.wrapping_sub(val);
        self.regs.a = result;
        self.regs.set_flag(FLAG_Z, result == 0);
        self.regs.set_flag(FLAG_N, true);
        self.regs.set_flag(FLAG_H, (a & 0x0F) < (val & 0x0F));
        self.regs.set_flag(FLAG_C, (a as u16) < (val as u16));
    }

    pub fn alu_sbc(&mut self, val: u8) {
        let a = self.regs.a;
        let c = if self.regs.flag_c() { 1u8 } else { 0 };
        let result = a as i16 - val as i16 - c as i16;
        self.regs.a = result as u8;
        self.regs.set_flag(FLAG_Z, (result as u8) == 0);
        self.regs.set_flag(FLAG_N, true);
        self.regs.set_flag(FLAG_H, (a & 0x0F) < (val & 0x0F) + c);
        self.regs.set_flag(FLAG_C, result < 0);
    }

    pub fn alu_and(&mut self, val: u8) {
        self.regs.a &= val;
        self.regs.set_flag(FLAG_Z, self.regs.a == 0);
        self.regs.set_flag(FLAG_N, false);
        self.regs.set_flag(FLAG_H, true);
        self.regs.set_flag(FLAG_C, false);
    }

    pub fn alu_xor(&mut self, val: u8) {
        self.regs.a ^= val;
        self.regs.set_flag(FLAG_Z, self.regs.a == 0);
        self.regs.set_flag(FLAG_N, false);
        self.regs.set_flag(FLAG_H, false);
        self.regs.set_flag(FLAG_C, false);
    }

    pub fn alu_or(&mut self, val: u8) {
        self.regs.a |= val;
        self.regs.set_flag(FLAG_Z, self.regs.a == 0);
        self.regs.set_flag(FLAG_N, false);
        self.regs.set_flag(FLAG_H, false);
        self.regs.set_flag(FLAG_C, false);
    }

    pub fn alu_cp(&mut self, val: u8) {
        let a = self.regs.a;
        self.alu_sub(val);
        self.regs.a = a; // CP doesn't store result
    }

    pub fn alu_inc(&mut self, val: u8) -> u8 {
        let result = val.wrapping_add(1);
        self.regs.set_flag(FLAG_Z, result == 0);
        self.regs.set_flag(FLAG_N, false);
        self.regs.set_flag(FLAG_H, (val & 0x0F) + 1 > 0x0F);
        result
    }

    pub fn alu_dec(&mut self, val: u8) -> u8 {
        let result = val.wrapping_sub(1);
        self.regs.set_flag(FLAG_Z, result == 0);
        self.regs.set_flag(FLAG_N, true);
        self.regs.set_flag(FLAG_H, (val & 0x0F) == 0);
        result
    }

    pub fn enable_interrupts_delayed(&mut self) {
        self.ime_pending = true;
    }
}
