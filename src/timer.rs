pub struct Timer {
    /// Internal counter (incremented every T-cycle, DIV = upper 8 bits)
    div_counter: u16,
    /// TIMA - Timer counter (0xFF05)
    pub tima: u8,
    /// TMA - Timer modulo (0xFF06)
    pub tma: u8,
    /// TAC - Timer control (0xFF07)
    pub tac: u8,
}

impl Timer {
    pub fn new() -> Self {
        Timer {
            div_counter: 0xABCC, // Post-boot value
            tima: 0,
            tma: 0,
            tac: 0,
        }
    }

    pub fn read(&self, addr: u16) -> u8 {
        match addr {
            0xFF04 => (self.div_counter >> 8) as u8, // DIV
            0xFF05 => self.tima,
            0xFF06 => self.tma,
            0xFF07 => self.tac | 0xF8, // Upper bits read as 1
            _ => 0xFF,
        }
    }

    pub fn write(&mut self, addr: u16, val: u8) {
        match addr {
            0xFF04 => self.div_counter = 0, // Writing any value resets DIV
            0xFF05 => self.tima = val,
            0xFF06 => self.tma = val,
            0xFF07 => self.tac = val & 0x07,
            _ => {}
        }
    }

    /// Advance timer by the given number of T-cycles. Returns true if TIMER interrupt requested.
    pub fn tick(&mut self, cycles: u32) -> bool {
        let mut interrupt = false;
        for _ in 0..cycles {
            let old_div = self.div_counter;
            self.div_counter = self.div_counter.wrapping_add(1);

            if self.tac & 0x04 != 0 {
                // Timer enabled
                let bit = match self.tac & 0x03 {
                    0 => 9,  // 4096 Hz
                    1 => 3,  // 262144 Hz
                    2 => 5,  // 65536 Hz
                    3 => 7,  // 16384 Hz
                    _ => unreachable!(),
                };

                // Falling edge detection
                let old_bit = (old_div >> bit) & 1;
                let new_bit = (self.div_counter >> bit) & 1;
                if old_bit == 1 && new_bit == 0 {
                    let (new_tima, overflow) = self.tima.overflowing_add(1);
                    if overflow {
                        self.tima = self.tma;
                        interrupt = true;
                    } else {
                        self.tima = new_tima;
                    }
                }
            }
        }
        interrupt
    }
}
