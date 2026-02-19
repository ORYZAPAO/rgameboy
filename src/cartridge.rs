use std::fs;
use std::path::Path;

pub struct Cartridge {
    rom: Vec<u8>,
}

impl Cartridge {
    pub fn new() -> Self {
        Cartridge {
            rom: vec![0; 0x8000], // 32KB empty ROM
        }
    }

    pub fn load<P: AsRef<Path>>(path: P) -> Result<Self, String> {
        let data = fs::read(path).map_err(|e| format!("Failed to load ROM: {}", e))?;
        if data.len() < 0x150 {
            return Err("ROM too small".to_string());
        }
        Ok(Cartridge { rom: data })
    }

    pub fn read(&self, addr: u16) -> u8 {
        let addr = addr as usize;
        if addr < self.rom.len() {
            self.rom[addr]
        } else {
            0xFF
        }
    }

    pub fn write(&mut self, _addr: u16, _val: u8) {
        // ROM-only cartridge: writes are ignored (MBC handling for future)
    }

    pub fn title(&self) -> String {
        let bytes: Vec<u8> = self.rom[0x0134..0x0143]
            .iter()
            .take_while(|&&b| b != 0)
            .copied()
            .collect();
        String::from_utf8_lossy(&bytes).to_string()
    }
}
