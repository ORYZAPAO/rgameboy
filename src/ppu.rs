use crate::interrupts;

pub const SCREEN_W: usize = 160;
pub const SCREEN_H: usize = 144;
const SCANLINES_PER_FRAME: u8 = 154;
const CYCLES_PER_SCANLINE: u32 = 456;

// PPU modes
const MODE_HBLANK: u8 = 0;
const MODE_VBLANK: u8 = 1;
const MODE_OAM: u8 = 2;
const MODE_TRANSFER: u8 = 3;

// LCDC bits
const LCDC_ENABLE: u8 = 7;
const LCDC_WIN_TILEMAP: u8 = 6;
const LCDC_WIN_ENABLE: u8 = 5;
const LCDC_TILE_DATA: u8 = 4;
const LCDC_BG_TILEMAP: u8 = 3;
const LCDC_OBJ_SIZE: u8 = 2;
const LCDC_OBJ_ENABLE: u8 = 1;
const LCDC_BG_ENABLE: u8 = 0;

// DMG palette colors (shades of green-ish grey)
const COLORS: [[u8; 3]; 4] = [
    [224, 248, 208], // White
    [136, 192, 112], // Light gray
    [52, 104, 86],   // Dark gray
    [8, 24, 32],     // Black
];

pub struct Ppu {
    pub vram: [u8; 0x2000],
    pub oam: [u8; 0xA0],

    // Registers
    pub lcdc: u8, // 0xFF40
    pub stat: u8, // 0xFF41
    pub scy: u8,  // 0xFF42
    pub scx: u8,  // 0xFF43
    pub ly: u8,   // 0xFF44
    pub lyc: u8,  // 0xFF45
    pub bgp: u8,  // 0xFF47
    pub obp0: u8, // 0xFF48
    pub obp1: u8, // 0xFF49
    pub wy: u8,   // 0xFF4A
    pub wx: u8,   // 0xFF4B

    // Internal state
    mode: u8,
    cycle_count: u32,
    pub frame_buffer: [u8; SCREEN_W * SCREEN_H * 3],
    pub frame_ready: bool,
}

impl Ppu {
    pub fn new() -> Self {
        Ppu {
            vram: [0; 0x2000],
            oam: [0; 0xA0],
            lcdc: 0x91,
            stat: 0x85,
            scy: 0,
            scx: 0,
            ly: 0,
            lyc: 0,
            bgp: 0xFC,
            obp0: 0xFF,
            obp1: 0xFF,
            wy: 0,
            wx: 0,
            mode: MODE_OAM,
            cycle_count: 0,
            frame_buffer: [0; SCREEN_W * SCREEN_H * 3],
            frame_ready: false,
        }
    }

    pub fn read_register(&self, addr: u16) -> u8 {
        match addr {
            0xFF40 => self.lcdc,
            0xFF41 => self.stat | 0x80, // Bit 7 always 1
            0xFF42 => self.scy,
            0xFF43 => self.scx,
            0xFF44 => self.ly,
            0xFF45 => self.lyc,
            0xFF47 => self.bgp,
            0xFF48 => self.obp0,
            0xFF49 => self.obp1,
            0xFF4A => self.wy,
            0xFF4B => self.wx,
            _ => 0xFF,
        }
    }

    pub fn write_register(&mut self, addr: u16, val: u8) {
        match addr {
            0xFF40 => {
                let was_on = self.lcdc & (1 << LCDC_ENABLE) != 0;
                self.lcdc = val;
                let is_on = self.lcdc & (1 << LCDC_ENABLE) != 0;
                if was_on && !is_on {
                    // LCD turned off
                    self.ly = 0;
                    self.cycle_count = 0;
                    self.mode = MODE_HBLANK;
                    self.stat = (self.stat & 0xFC) | MODE_HBLANK;
                }
            }
            0xFF41 => self.stat = (val & 0x78) | (self.stat & 0x07), // Bits 0-2 read-only
            0xFF42 => self.scy = val,
            0xFF43 => self.scx = val,
            0xFF44 => {} // LY is read-only
            0xFF45 => self.lyc = val,
            0xFF47 => self.bgp = val,
            0xFF48 => self.obp0 = val,
            0xFF49 => self.obp1 = val,
            0xFF4A => self.wy = val,
            0xFF4B => self.wx = val,
            _ => {}
        }
    }

    pub fn read_vram(&self, addr: u16) -> u8 {
        self.vram[(addr & 0x1FFF) as usize]
    }

    pub fn write_vram(&mut self, addr: u16, val: u8) {
        self.vram[(addr & 0x1FFF) as usize] = val;
    }

    pub fn read_oam(&self, addr: u16) -> u8 {
        self.oam[(addr & 0xFF) as usize]
    }

    pub fn write_oam(&mut self, addr: u16, val: u8) {
        self.oam[(addr & 0xFF) as usize] = val;
    }

    /// Advance PPU by given T-cycles
    pub fn tick(&mut self, cycles: u32, interrupts: &mut crate::interrupts::Interrupts) {
        if self.lcdc & (1 << LCDC_ENABLE) == 0 {
            return;
        }

        self.cycle_count += cycles;

        match self.mode {
            MODE_OAM => {
                if self.cycle_count >= 80 {
                    self.cycle_count -= 80;
                    self.set_mode(MODE_TRANSFER, interrupts);
                }
            }
            MODE_TRANSFER => {
                if self.cycle_count >= 172 {
                    self.cycle_count -= 172;
                    self.render_scanline();
                    self.set_mode(MODE_HBLANK, interrupts);
                }
            }
            MODE_HBLANK => {
                if self.cycle_count >= 204 {
                    self.cycle_count -= 204;
                    self.ly += 1;
                    self.check_lyc(interrupts);

                    if self.ly >= 144 {
                        self.set_mode(MODE_VBLANK, interrupts);
                        interrupts.request(interrupts::VBLANK);
                        self.frame_ready = true;
                    } else {
                        self.set_mode(MODE_OAM, interrupts);
                    }
                }
            }
            MODE_VBLANK => {
                if self.cycle_count >= CYCLES_PER_SCANLINE {
                    self.cycle_count -= CYCLES_PER_SCANLINE;
                    self.ly += 1;
                    self.check_lyc(interrupts);

                    if self.ly >= SCANLINES_PER_FRAME {
                        self.ly = 0;
                        self.check_lyc(interrupts);
                        self.set_mode(MODE_OAM, interrupts);
                    }
                }
            }
            _ => {}
        }
    }

    fn set_mode(&mut self, mode: u8, interrupts: &mut crate::interrupts::Interrupts) {
        self.mode = mode;
        self.stat = (self.stat & 0xFC) | mode;

        // STAT interrupt sources
        let stat_irq = match mode {
            MODE_HBLANK => self.stat & 0x08 != 0,
            MODE_VBLANK => self.stat & 0x10 != 0,
            MODE_OAM => self.stat & 0x20 != 0,
            _ => false,
        };
        if stat_irq {
            interrupts.request(interrupts::LCD_STAT);
        }
    }

    fn check_lyc(&mut self, interrupts: &mut crate::interrupts::Interrupts) {
        if self.ly == self.lyc {
            self.stat |= 0x04; // LYC=LY coincidence flag
            if self.stat & 0x40 != 0 {
                interrupts.request(interrupts::LCD_STAT);
            }
        } else {
            self.stat &= !0x04;
        }
    }

    fn render_scanline(&mut self) {
        if self.lcdc & (1 << LCDC_BG_ENABLE) != 0 {
            self.render_bg_scanline();
        }
        if self.lcdc & (1 << LCDC_WIN_ENABLE) != 0 {
            self.render_window_scanline();
        }
        if self.lcdc & (1 << LCDC_OBJ_ENABLE) != 0 {
            self.render_sprites_scanline();
        }
    }

    fn render_bg_scanline(&mut self) {
        let tile_data_base: u16 = if self.lcdc & (1 << LCDC_TILE_DATA) != 0 {
            0x8000
        } else {
            0x8800
        };
        let tile_map_base: u16 = if self.lcdc & (1 << LCDC_BG_TILEMAP) != 0 {
            0x9C00
        } else {
            0x9800
        };
        let signed_tile_id = tile_data_base == 0x8800;

        let y = self.ly.wrapping_add(self.scy);
        let tile_row = (y / 8) as u16;
        let pixel_row = (y % 8) as u16;

        for x_screen in 0..SCREEN_W {
            let x = (x_screen as u8).wrapping_add(self.scx);
            let tile_col = (x / 8) as u16;
            let pixel_col = 7 - (x % 8);

            let tile_map_addr = tile_map_base + tile_row * 32 + tile_col;
            let tile_id = self.vram[(tile_map_addr - 0x8000) as usize];

            let tile_addr = if signed_tile_id {
                let signed_id = tile_id as i8 as i16;
                (0x9000u16 as i32 + signed_id as i32 * 16) as u16
            } else {
                tile_data_base + tile_id as u16 * 16
            };

            let line_addr = tile_addr + pixel_row * 2;
            let byte1 = self.vram[(line_addr - 0x8000) as usize];
            let byte2 = self.vram[(line_addr + 1 - 0x8000) as usize];

            let color_bit1 = (byte1 >> pixel_col) & 1;
            let color_bit2 = (byte2 >> pixel_col) & 1;
            let color_id = (color_bit2 << 1) | color_bit1;

            let palette_color = (self.bgp >> (color_id * 2)) & 0x03;
            let rgb = COLORS[palette_color as usize];

            let offset = (self.ly as usize * SCREEN_W + x_screen) * 3;
            self.frame_buffer[offset] = rgb[0];
            self.frame_buffer[offset + 1] = rgb[1];
            self.frame_buffer[offset + 2] = rgb[2];
        }
    }

    fn render_window_scanline(&mut self) {
        if self.ly < self.wy {
            return;
        }
        let wx = self.wx.wrapping_sub(7);

        let tile_data_base: u16 = if self.lcdc & (1 << LCDC_TILE_DATA) != 0 {
            0x8000
        } else {
            0x8800
        };
        let tile_map_base: u16 = if self.lcdc & (1 << LCDC_WIN_TILEMAP) != 0 {
            0x9C00
        } else {
            0x9800
        };
        let signed_tile_id = tile_data_base == 0x8800;

        let y = self.ly - self.wy;
        let tile_row = (y / 8) as u16;
        let pixel_row = (y % 8) as u16;

        for x_screen in (wx as usize)..SCREEN_W {
            let x = (x_screen as u8).wrapping_sub(wx);
            let tile_col = (x / 8) as u16;
            let pixel_col = 7 - (x % 8);

            let tile_map_addr = tile_map_base + tile_row * 32 + tile_col;
            let tile_id = self.vram[(tile_map_addr - 0x8000) as usize];

            let tile_addr = if signed_tile_id {
                let signed_id = tile_id as i8 as i16;
                (0x9000u16 as i32 + signed_id as i32 * 16) as u16
            } else {
                tile_data_base + tile_id as u16 * 16
            };

            let line_addr = tile_addr + pixel_row * 2;
            let byte1 = self.vram[(line_addr - 0x8000) as usize];
            let byte2 = self.vram[(line_addr + 1 - 0x8000) as usize];

            let color_bit1 = (byte1 >> pixel_col) & 1;
            let color_bit2 = (byte2 >> pixel_col) & 1;
            let color_id = (color_bit2 << 1) | color_bit1;

            let palette_color = (self.bgp >> (color_id * 2)) & 0x03;
            let rgb = COLORS[palette_color as usize];

            let offset = (self.ly as usize * SCREEN_W + x_screen) * 3;
            self.frame_buffer[offset] = rgb[0];
            self.frame_buffer[offset + 1] = rgb[1];
            self.frame_buffer[offset + 2] = rgb[2];
        }
    }

    fn render_sprites_scanline(&mut self) {
        let sprite_height: u8 = if self.lcdc & (1 << LCDC_OBJ_SIZE) != 0 {
            16
        } else {
            8
        };

        // Collect sprites on this scanline (max 10)
        let mut sprites: Vec<(u8, u8, u8, u8)> = Vec::new(); // (y, x, tile, flags)
        for i in 0..40 {
            let base = i * 4;
            let sy = self.oam[base].wrapping_sub(16);
            let sx = self.oam[base + 1].wrapping_sub(8);
            let tile = self.oam[base + 2];
            let flags = self.oam[base + 3];

            let line = self.ly as i16 - sy as i16;
            if line >= 0 && line < sprite_height as i16 {
                sprites.push((sy, sx, tile, flags));
                if sprites.len() >= 10 {
                    break;
                }
            }
        }

        // Draw in reverse order (lower OAM index = higher priority, drawn last)
        for &(sy, sx, tile, flags) in sprites.iter().rev() {
            let palette = if flags & 0x10 != 0 {
                self.obp1
            } else {
                self.obp0
            };
            let flip_x = flags & 0x20 != 0;
            let flip_y = flags & 0x40 != 0;
            let behind_bg = flags & 0x80 != 0;

            let mut line = self.ly.wrapping_sub(sy) as u16;
            if flip_y {
                line = (sprite_height as u16 - 1) - line;
            }

            let tile_id = if sprite_height == 16 {
                (tile & 0xFE) + if line >= 8 { 1 } else { 0 }
            } else {
                tile
            };
            let tile_line = line % 8;

            let addr = 0x8000u16 + tile_id as u16 * 16 + tile_line * 2;
            let byte1 = self.vram[(addr - 0x8000) as usize];
            let byte2 = self.vram[(addr + 1 - 0x8000) as usize];

            for pixel in 0..8u8 {
                let x_pos = sx.wrapping_add(pixel) as usize;
                if x_pos >= SCREEN_W {
                    continue;
                }

                let bit = if flip_x { pixel } else { 7 - pixel };
                let color_bit1 = (byte1 >> bit) & 1;
                let color_bit2 = (byte2 >> bit) & 1;
                let color_id = (color_bit2 << 1) | color_bit1;

                if color_id == 0 {
                    continue; // Transparent
                }

                if behind_bg {
                    // Check if BG pixel is non-zero
                    let offset = (self.ly as usize * SCREEN_W + x_pos) * 3;
                    if self.frame_buffer[offset] != COLORS[0][0]
                        || self.frame_buffer[offset + 1] != COLORS[0][1]
                        || self.frame_buffer[offset + 2] != COLORS[0][2]
                    {
                        continue;
                    }
                }

                let palette_color = (palette >> (color_id * 2)) & 0x03;
                let rgb = COLORS[palette_color as usize];

                let offset = (self.ly as usize * SCREEN_W + x_pos) * 3;
                self.frame_buffer[offset] = rgb[0];
                self.frame_buffer[offset + 1] = rgb[1];
                self.frame_buffer[offset + 2] = rgb[2];
            }
        }
    }
}
