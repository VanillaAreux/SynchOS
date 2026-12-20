//! SynchOS's first framebuffer desktop shell.
//! This is a visual shell prototype; input, compositing and GPU acceleration are future work.

use font8x8::{BASIC_FONTS, UnicodeFonts};

pub struct Display {
    pub pixels: *mut u32,
    pub width: usize,
    pub height: usize,
    pub pitch: usize,
    pub red_shift: u8,
    pub red_bits: u8,
    pub green_shift: u8,
    pub green_bits: u8,
    pub blue_shift: u8,
    pub blue_bits: u8,
}

impl Display {
    #[inline]
    fn color(&self, r: u8, g: u8, b: u8) -> u32 {
        channel(r, self.red_bits, self.red_shift)
            | channel(g, self.green_bits, self.green_shift)
            | channel(b, self.blue_bits, self.blue_shift)
    }

    pub fn clear(&self, r: u8, g: u8, b: u8) {
        let color = self.color(r, g, b);
        for y in 0..self.height {
            for x in 0..self.width {
                unsafe { self.pixels.add(y * self.pitch + x).write_volatile(color) };
            }
        }
    }

    pub fn rect(&self, x: usize, y: usize, w: usize, h: usize, rgb: (u8, u8, u8)) {
        let x0 = x.min(self.width);
        let y0 = y.min(self.height);
        let x1 = x.saturating_add(w).min(self.width);
        let y1 = y.saturating_add(h).min(self.height);
        let color = self.color(rgb.0, rgb.1, rgb.2);
        for row in y0..y1 {
            for col in x0..x1 {
                unsafe { self.pixels.add(row * self.pitch + col).write_volatile(color) };
            }
        }
    }

    pub fn rounded_panel(&self, x: usize, y: usize, w: usize, h: usize, radius: usize, rgb: (u8, u8, u8)) {
        self.rect(x + radius, y, w.saturating_sub(radius * 2), h, rgb);
        self.rect(x, y + radius, w, h.saturating_sub(radius * 2), rgb);
        for dy in 0..radius {
            for dx in 0..radius {
                if dx * dx + dy * dy <= radius * radius {
                    self.rect(x + radius - dx, y + radius - dy, 1, 1, rgb);
                    self.rect(x + w.saturating_sub(radius) + dx, y + radius - dy, 1, 1, rgb);
                    self.rect(x + radius - dx, y + h.saturating_sub(radius) + dy, 1, 1, rgb);
                    self.rect(x + w.saturating_sub(radius) + dx, y + h.saturating_sub(radius) + dy, 1, 1, rgb);
                }
            }
        }
    }

    pub fn text(&self, mut x: usize, y: usize, value: &str, scale: usize, rgb: (u8, u8, u8)) {
        let color = self.color(rgb.0, rgb.1, rgb.2);
        for ch in value.chars() {
            if let Some(glyph) = BASIC_FONTS.get(ch) {
                for (row, bits) in glyph.iter().enumerate() {
                    for col in 0..8 {
                        if bits & (1 << col) != 0 {
                            self.rect(x + col * scale, y + row * scale, scale, scale, rgb);
                        }
                    }
                }
            }
            x = x.saturating_add(9 * scale);
            if x >= self.width { break; }
        }
        let _ = color;
    }

    pub fn line(&self, x: usize, y: usize, w: usize, h: usize, rgb: (u8, u8, u8)) {
        self.rect(x, y, w, h, rgb);
    }
}

fn channel(value: u8, bits: u8, shift: u8) -> u32 {
    if bits == 0 { return 0; }
    let max = if bits >= 8 { 255u32 } else { (1u32 << bits) - 1 };
    (((value as u32 * max + 127) / 255) << shift)
}

pub fn draw_desktop(display: &Display, nvidia_detected: bool) {
    let w = display.width;
    let h = display.height;
    if w < 640 || h < 480 { 
        display.clear(13, 18, 29);
        display.text(24, 24, "SYNCHOS", 2, (100, 225, 210));
        display.text(24, 52, "DISPLAY TOO SMALL FOR DESKTOP", 1, (235, 240, 248));
        return;
    }

    // Scale UI dimensions from a 1920x1080 reference canvas. Never assume 1080p.
    let sx = (w / 1920).max(1);
    let sy = (h / 1080).max(1);
    let scale = sx.min(sy).max(1);
    let px = |v: usize| v.saturating_mul(scale);

    // Atmospheric dark wallpaper.
    display.clear(12, 17, 29);
    for y in 0..h {
        let t = (y * 18 / h.max(1)) as u8;
        display.rect(0, y, w, 1, (12 + t / 5, 17 + t / 4, 29 + t / 2));
    }
    display.rounded_panel(px(56), px(48), px(420), px(150), px(18), (22, 31, 48));
    display.text(px(84), px(78), "SYNCHOS", px(3), (103, 226, 211));
    display.text(px(86), px(122), "A DESKTOP BUILT FROM THE KERNEL UP", px(1), (190, 202, 218));

    // Desktop shortcuts.
    let icons = [
        ("FILES", (77, 157, 208)),
        ("SETTINGS", (150, 129, 221)),
        ("TERMINAL", (77, 190, 151)),
        ("ABOUT", (220, 164, 91)),
    ];
    for (i, (label, color)) in icons.iter().enumerate() {
        let x = px(76);
        let y = px(250 + i * 112);
        display.rounded_panel(x, y, px(54), px(54), px(13), *color);
        display.text(x + px(70), y + px(20), label, px(2), (230, 236, 245));
    }

    // Main welcome surface.
    let card_w = w.saturating_sub(px(650)).min(px(980));
    let card_x = (w.saturating_sub(card_w)) / 2;
    let card_y = h / 2 - px(190);
    display.rounded_panel(card_x, card_y, card_w, px(330), px(22), (25, 35, 52));
    display.text(card_x + px(42), card_y + px(42), "WELCOME TO SYNCHOS", px(3), (241, 245, 251));
    display.text(card_x + px(44), card_y + px(100), "YOUR COMPUTER. YOUR OS. YOUR RULES.", px(2), (103, 226, 211));
    display.text(card_x + px(44), card_y + px(170), "GRAPHICAL FRAMEBUFFER DESKTOP", px(1), (190, 202, 218));
    display.text(card_x + px(44), card_y + px(198), "INPUT, WINDOWS AND GPU ACCELERATION ARE IN DEVELOPMENT.", px(1), (190, 202, 218));
    let gpu_status = if nvidia_detected { "NVIDIA GPU DETECTED - USING FIRMWARE DISPLAY" } else { "GPU DISPLAY: FIRMWARE FRAMEBUFFER" };
    display.text(card_x + px(44), card_y + px(222), gpu_status, px(1), (190, 202, 218));
    display.rect(card_x + px(44), card_y + px(252), card_w.saturating_sub(px(88)), px(2), (65, 82, 105));
    display.text(card_x + px(44), card_y + px(275), "SYSTEM ONLINE  |  EARLY DEVELOPMENT", px(1), (103, 226, 211));

    // Translucency is approximated with opaque surfaces until a compositor exists.
    let bar_h = px(64).min(h);
    display.rounded_panel(px(24), h.saturating_sub(bar_h + px(18)), w.saturating_sub(px(48)), bar_h, px(18), (29, 40, 59));
    display.rounded_panel(px(42), h.saturating_sub(bar_h + px(4)), px(42), px(36), px(10), (103, 226, 211));
    display.text(px(96), h.saturating_sub(bar_h) + px(22), "SYNCHOS", px(2), (239, 244, 250));
    display.text(w.saturating_sub(px(260)), h.saturating_sub(bar_h) + px(24), "FRAMEBUFFER MODE", px(1), (177, 191, 210));
}
