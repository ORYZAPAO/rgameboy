use crate::cartridge::Cartridge;
use crate::interrupts::Interrupts;
use crate::ppu::Ppu;
use crate::timer::Timer;

pub struct Bus {
    pub cartridge: Cartridge,
    pub ppu: Ppu,
    pub timer: Timer,
    pub interrupts: Interrupts,
    wram: [u8; 0x2000],
    hram: [u8; 0x7F],
    /// Serial output buffer (for test ROM output)
    pub serial_data: u8,
    pub serial_control: u8,
    pub serial_output: Vec<u8>,
    /// Joypad (stub)
    pub joypad: u8,
    /// DMA
    pub dma: u8,
}

impl Bus {
    pub fn new(cartridge: Cartridge) -> Self {
        Bus {
            cartridge,
            ppu: Ppu::new(),
            timer: Timer::new(),
            interrupts: Interrupts::new(),
            wram: [0; 0x2000],
            hram: [0; 0x7F],
            serial_data: 0,
            serial_control: 0,
            serial_output: Vec::new(),
            joypad: 0xCF,
            dma: 0,
        }
    }

    pub fn read_byte(&self, addr: u16) -> u8 {
        match addr {
            0x0000..=0x7FFF => self.cartridge.read(addr),
            0x8000..=0x9FFF => self.ppu.read_vram(addr),
            0xA000..=0xBFFF => 0xFF, // External RAM (not implemented for ROM-only)
            0xC000..=0xDFFF => self.wram[(addr - 0xC000) as usize],
            0xE000..=0xFDFF => self.wram[(addr - 0xE000) as usize], // Echo RAM
            0xFE00..=0xFE9F => self.ppu.read_oam(addr - 0xFE00),
            0xFEA0..=0xFEFF => 0xFF, // Unusable
            0xFF00 => self.joypad,
            0xFF01 => self.serial_data,
            0xFF02 => self.serial_control,
            0xFF03 => 0xFF,
            0xFF04..=0xFF07 => self.timer.read(addr),
            0xFF08..=0xFF0E => 0xFF,
            0xFF0F => self.interrupts.iflag | 0xE0,
            0xFF10..=0xFF3F => 0xFF, // Sound (stub)
            0xFF46 => self.dma,
            0xFF40..=0xFF4B => self.ppu.read_register(addr),
            0xFF4C..=0xFF7F => 0xFF, // Unused I/O
            0xFF80..=0xFFFE => self.hram[(addr - 0xFF80) as usize],
            0xFFFF => self.interrupts.ie,
        }
    }

    pub fn write_byte(&mut self, addr: u16, val: u8) {
        match addr {
            0x0000..=0x7FFF => self.cartridge.write(addr, val),
            0x8000..=0x9FFF => self.ppu.write_vram(addr, val),
            0xA000..=0xBFFF => {} // External RAM (not implemented)
            0xC000..=0xDFFF => self.wram[(addr - 0xC000) as usize] = val,
            0xE000..=0xFDFF => self.wram[(addr - 0xE000) as usize] = val,
            0xFE00..=0xFE9F => self.ppu.write_oam(addr - 0xFE00, val),
            0xFEA0..=0xFEFF => {} // Unusable
            0xFF00 => self.joypad = (self.joypad & 0xCF) | (val & 0x30),
            0xFF01 => self.serial_data = val,
            0xFF02 => {
                self.serial_control = val;
                if val == 0x81 {
                    // Transfer requested - capture serial output
                    self.serial_output.push(self.serial_data);
                }
            }
            0xFF03 => {}
            0xFF04..=0xFF07 => self.timer.write(addr, val),
            0xFF08..=0xFF0E => {}
            0xFF0F => self.interrupts.iflag = val & 0x1F,
            0xFF10..=0xFF3F => {} // Sound (stub)
            0xFF40..=0xFF45 | 0xFF47..=0xFF4B => self.ppu.write_register(addr, val),
            0xFF46 => {
                self.dma = val;
                self.dma_transfer(val);
            }
            0xFF4C..=0xFF7F => {} // Unused I/O
            0xFF80..=0xFFFE => self.hram[(addr - 0xFF80) as usize] = val,
            0xFFFF => self.interrupts.ie = val,
        }
    }

    pub fn read_word(&self, addr: u16) -> u16 {
        let lo = self.read_byte(addr) as u16;
        let hi = self.read_byte(addr.wrapping_add(1)) as u16;
        (hi << 8) | lo
    }

    pub fn write_word(&mut self, addr: u16, val: u16) {
        self.write_byte(addr, val as u8);
        self.write_byte(addr.wrapping_add(1), (val >> 8) as u8);
    }

    fn dma_transfer(&mut self, source: u8) {
        let base = (source as u16) << 8;
        for i in 0..0xA0u16 {
            let val = self.read_byte(base + i);
            self.ppu.write_oam(i, val);
        }
    }
}
