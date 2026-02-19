pub const VBLANK: u8 = 0;
pub const LCD_STAT: u8 = 1;
pub const TIMER: u8 = 2;
pub const SERIAL: u8 = 3;
pub const JOYPAD: u8 = 4;

pub const VBLANK_VECTOR: u16 = 0x0040;
pub const LCD_STAT_VECTOR: u16 = 0x0048;
pub const TIMER_VECTOR: u16 = 0x0050;
pub const SERIAL_VECTOR: u16 = 0x0058;
pub const JOYPAD_VECTOR: u16 = 0x0060;

pub struct Interrupts {
    /// Interrupt Enable (0xFFFF)
    pub ie: u8,
    /// Interrupt Flag (0xFF0F)
    pub iflag: u8,
}

impl Interrupts {
    pub fn new() -> Self {
        Interrupts { ie: 0, iflag: 0xE1 }
    }

    pub fn request(&mut self, interrupt: u8) {
        self.iflag |= 1 << interrupt;
    }

    /// Returns the highest-priority pending interrupt (bit index), if any
    pub fn pending(&self) -> Option<u8> {
        let active = self.ie & self.iflag & 0x1F;
        if active == 0 {
            None
        } else {
            Some(active.trailing_zeros() as u8)
        }
    }

    pub fn acknowledge(&mut self, interrupt: u8) {
        self.iflag &= !(1 << interrupt);
    }

    pub fn vector(interrupt: u8) -> u16 {
        match interrupt {
            VBLANK => VBLANK_VECTOR,
            LCD_STAT => LCD_STAT_VECTOR,
            TIMER => TIMER_VECTOR,
            SERIAL => SERIAL_VECTOR,
            JOYPAD => JOYPAD_VECTOR,
            _ => 0x0000,
        }
    }
}
