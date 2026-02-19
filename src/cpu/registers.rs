#[derive(Debug, Clone)]
pub struct Registers {
    pub a: u8,
    pub f: u8,
    pub b: u8,
    pub c: u8,
    pub d: u8,
    pub e: u8,
    pub h: u8,
    pub l: u8,
    pub sp: u16,
    pub pc: u16,
}

// Flag bit positions in F register
pub const FLAG_Z: u8 = 7; // Zero
pub const FLAG_N: u8 = 6; // Subtract
pub const FLAG_H: u8 = 5; // Half Carry
pub const FLAG_C: u8 = 4; // Carry

impl Registers {
    /// Create registers with post-boot DMG values
    pub fn new() -> Self {
        Registers {
            a: 0x01,
            f: 0xB0, // Z=1, N=0, H=1, C=1
            b: 0x00,
            c: 0x13,
            d: 0x00,
            e: 0xD8,
            h: 0x01,
            l: 0x4D,
            sp: 0xFFFE,
            pc: 0x0100, // Skip boot ROM
        }
    }

    // 16-bit register pair accessors
    pub fn af(&self) -> u16 {
        ((self.a as u16) << 8) | (self.f as u16)
    }

    pub fn set_af(&mut self, val: u16) {
        self.a = (val >> 8) as u8;
        self.f = (val & 0xF0) as u8; // Lower 4 bits of F are always 0
    }

    pub fn bc(&self) -> u16 {
        ((self.b as u16) << 8) | (self.c as u16)
    }

    pub fn set_bc(&mut self, val: u16) {
        self.b = (val >> 8) as u8;
        self.c = val as u8;
    }

    pub fn de(&self) -> u16 {
        ((self.d as u16) << 8) | (self.e as u16)
    }

    pub fn set_de(&mut self, val: u16) {
        self.d = (val >> 8) as u8;
        self.e = val as u8;
    }

    pub fn hl(&self) -> u16 {
        ((self.h as u16) << 8) | (self.l as u16)
    }

    pub fn set_hl(&mut self, val: u16) {
        self.h = (val >> 8) as u8;
        self.l = val as u8;
    }

    // Flag helpers
    pub fn get_flag(&self, bit: u8) -> bool {
        (self.f >> bit) & 1 != 0
    }

    pub fn set_flag(&mut self, bit: u8, val: bool) {
        if val {
            self.f |= 1 << bit;
        } else {
            self.f &= !(1 << bit);
        }
    }

    pub fn flag_z(&self) -> bool {
        self.get_flag(FLAG_Z)
    }
    pub fn flag_n(&self) -> bool {
        self.get_flag(FLAG_N)
    }
    pub fn flag_h(&self) -> bool {
        self.get_flag(FLAG_H)
    }
    pub fn flag_c(&self) -> bool {
        self.get_flag(FLAG_C)
    }
}
