use crate::bus::Bus;
use crate::cartridge::Cartridge;
use crate::cpu::Cpu;

const CYCLES_PER_FRAME: u32 = 70224;

pub struct GameBoy {
    pub cpu: Cpu,
    pub bus: Bus,
}

impl GameBoy {
    pub fn new(cartridge: Cartridge) -> Self {
        GameBoy {
            cpu: Cpu::new(),
            bus: Bus::new(cartridge),
        }
    }

    /// Run one frame worth of cycles
    pub fn run_frame(&mut self) {
        let mut cycles_this_frame: u32 = 0;

        while cycles_this_frame < CYCLES_PER_FRAME {
            let cycles = self.cpu.step(&mut self.bus);

            // Advance timer
            if self.bus.timer.tick(cycles) {
                self.bus.interrupts.request(crate::interrupts::TIMER);
            }

            // Advance PPU
            self.bus.ppu.tick(cycles, &mut self.bus.interrupts);

            cycles_this_frame += cycles;
        }
    }

    pub fn frame_buffer(&self) -> &[u8] {
        &self.bus.ppu.frame_buffer
    }

    pub fn frame_ready(&self) -> bool {
        self.bus.ppu.frame_ready
    }

    pub fn clear_frame_ready(&mut self) {
        self.bus.ppu.frame_ready = false;
    }

    /// Get serial output as string (for test ROMs)
    pub fn serial_output(&self) -> String {
        String::from_utf8_lossy(&self.bus.serial_output).to_string()
    }
}
