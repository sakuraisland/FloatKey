use crate::config::ThemeId;

/// ARGB packed color (`0xAARRGGBB`) used by GDI+.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Color(pub u32);

impl Color {
    pub const fn argb(a: u8, r: u8, g: u8, b: u8) -> Self {
        Self(((a as u32) << 24) | ((r as u32) << 16) | ((g as u32) << 8) | (b as u32))
    }

    pub const fn a(self) -> u8 {
        ((self.0 >> 24) & 0xFF) as u8
    }

    pub const fn r(self) -> u8 {
        ((self.0 >> 16) & 0xFF) as u8
    }

    pub const fn g(self) -> u8 {
        ((self.0 >> 8) & 0xFF) as u8
    }

    pub const fn b(self) -> u8 {
        (self.0 & 0xFF) as u8
    }

    pub fn with_alpha_mul(self, factor: f32) -> u32 {
        let a = ((self.a() as f32) * factor.clamp(0.0, 1.0)).round() as u32;
        (a << 24) | (self.0 & 0x00FF_FFFF)
    }

    pub fn with_alpha(self, alpha: u8) -> Self {
        Self::argb(alpha, self.r(), self.g(), self.b())
    }

    pub fn lerp(self, other: Self, t: f32) -> Self {
        let t = t.clamp(0.0, 1.0);
        let inv = 1.0 - t;
        Self::argb(
            (self.a() as f32 * inv + other.a() as f32 * t).round() as u8,
            (self.r() as f32 * inv + other.r() as f32 * t).round() as u8,
            (self.g() as f32 * inv + other.g() as f32 * t).round() as u8,
            (self.b() as f32 * inv + other.b() as f32 * t).round() as u8,
        )
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Theme {
    pub shadow: Color,
    pub dock_bg: Color,
    pub dock_border: Color,

    // Standard keycap
    pub key_top: Color,
    pub key_bottom: Color,
    pub key_bevel: Color,
    pub key_border: Color,
    pub key_highlight: Color,
    pub key_text: Color,

    // Modifier keycap (Ctrl / Alt / Shift / Win / Enter / etc.)
    pub mod_top: Color,
    pub mod_bottom: Color,
    pub mod_bevel: Color,
    pub mod_border: Color,
    pub mod_text: Color,

    // Active / pressed accent (also used in mini keyboard glow)
    pub accent_top: Color,
    pub accent_bottom: Color,
    pub accent_bevel: Color,
    pub accent_border: Color,
    pub accent_glow: Color,
    pub accent_text: Color,

    // Mouse action badge
    pub mouse_top: Color,
    pub mouse_bottom: Color,
    pub mouse_bevel: Color,
    pub mouse_border: Color,
    pub mouse_text: Color,

    // Secondary elements (plus separator, repeat pill)
    pub plus_text: Color,
    pub badge_bg: Color,
    pub badge_text: Color,
}

impl Theme {
    pub fn from_id(id: ThemeId) -> Self {
        match id {
            ThemeId::Obsidian => Self {
                shadow: Color::argb(115, 0, 0, 0),
                dock_bg: Color::argb(226, 17, 19, 25),
                dock_border: Color::argb(95, 255, 255, 255),

                key_top: Color::argb(255, 45, 49, 60),
                key_bottom: Color::argb(255, 31, 34, 43),
                key_bevel: Color::argb(255, 16, 18, 24),
                key_border: Color::argb(80, 255, 255, 255),
                key_highlight: Color::argb(55, 255, 255, 255),
                key_text: Color::argb(255, 243, 245, 250),

                mod_top: Color::argb(255, 55, 65, 96),
                mod_bottom: Color::argb(255, 40, 48, 74),
                mod_bevel: Color::argb(255, 21, 26, 42),
                mod_border: Color::argb(115, 138, 168, 255),
                mod_text: Color::argb(255, 218, 229, 255),

                accent_top: Color::argb(255, 99, 132, 255),
                accent_bottom: Color::argb(255, 68, 99, 232),
                accent_bevel: Color::argb(255, 39, 59, 150),
                accent_border: Color::argb(200, 178, 196, 255),
                accent_glow: Color::argb(110, 96, 132, 255),
                accent_text: Color::argb(255, 255, 255, 255),

                mouse_top: Color::argb(255, 34, 78, 76),
                mouse_bottom: Color::argb(255, 24, 58, 57),
                mouse_bevel: Color::argb(255, 13, 33, 33),
                mouse_border: Color::argb(130, 94, 234, 212),
                mouse_text: Color::argb(255, 204, 251, 241),

                plus_text: Color::argb(225, 198, 208, 232),
                badge_bg: Color::argb(255, 99, 132, 255),
                badge_text: Color::argb(255, 255, 255, 255),
            },

            ThemeId::Frost => Self {
                shadow: Color::argb(72, 15, 23, 42),
                dock_bg: Color::argb(236, 238, 242, 248),
                dock_border: Color::argb(190, 255, 255, 255),

                key_top: Color::argb(255, 255, 255, 255),
                key_bottom: Color::argb(255, 241, 245, 249),
                key_bevel: Color::argb(255, 203, 213, 225),
                key_border: Color::argb(190, 203, 213, 225),
                key_highlight: Color::argb(210, 255, 255, 255),
                key_text: Color::argb(255, 15, 23, 42),

                mod_top: Color::argb(255, 224, 236, 255),
                mod_bottom: Color::argb(255, 206, 224, 252),
                mod_bevel: Color::argb(255, 165, 192, 235),
                mod_border: Color::argb(210, 147, 183, 240),
                mod_text: Color::argb(255, 30, 58, 138),

                accent_top: Color::argb(255, 37, 99, 235),
                accent_bottom: Color::argb(255, 29, 78, 216),
                accent_bevel: Color::argb(255, 30, 58, 138),
                accent_border: Color::argb(220, 147, 197, 253),
                accent_glow: Color::argb(90, 59, 130, 246),
                accent_text: Color::argb(255, 255, 255, 255),

                mouse_top: Color::argb(255, 220, 252, 241),
                mouse_bottom: Color::argb(255, 196, 245, 228),
                mouse_bevel: Color::argb(255, 140, 215, 190),
                mouse_border: Color::argb(210, 94, 204, 170),
                mouse_text: Color::argb(255, 17, 94, 89),

                plus_text: Color::argb(220, 71, 85, 105),
                badge_bg: Color::argb(255, 37, 99, 235),
                badge_text: Color::argb(255, 255, 255, 255),
            },

            ThemeId::Cyber => Self {
                shadow: Color::argb(135, 8, 2, 20),
                dock_bg: Color::argb(232, 14, 10, 28),
                dock_border: Color::argb(165, 34, 211, 238),

                key_top: Color::argb(255, 32, 23, 58),
                key_bottom: Color::argb(255, 22, 16, 42),
                key_bevel: Color::argb(255, 10, 6, 22),
                key_border: Color::argb(120, 129, 140, 248),
                key_highlight: Color::argb(70, 56, 189, 248),
                key_text: Color::argb(255, 224, 247, 255),

                mod_top: Color::argb(255, 82, 24, 92),
                mod_bottom: Color::argb(255, 58, 16, 68),
                mod_bevel: Color::argb(255, 30, 8, 38),
                mod_border: Color::argb(175, 232, 121, 249),
                mod_text: Color::argb(255, 250, 215, 255),

                accent_top: Color::argb(255, 6, 182, 212),
                accent_bottom: Color::argb(255, 8, 145, 178),
                accent_bevel: Color::argb(255, 14, 86, 108),
                accent_border: Color::argb(235, 165, 243, 252),
                accent_glow: Color::argb(130, 34, 211, 238),
                accent_text: Color::argb(255, 8, 20, 32),

                mouse_top: Color::argb(255, 20, 74, 86),
                mouse_bottom: Color::argb(255, 13, 52, 62),
                mouse_bevel: Color::argb(255, 7, 28, 35),
                mouse_border: Color::argb(190, 52, 211, 153),
                mouse_text: Color::argb(255, 167, 243, 208),

                plus_text: Color::argb(200, 232, 121, 249),
                badge_bg: Color::argb(255, 217, 70, 239),
                badge_text: Color::argb(255, 255, 255, 255),
            },

            ThemeId::Matcha => Self {
                shadow: Color::argb(86, 40, 34, 26),
                dock_bg: Color::argb(238, 224, 217, 201),
                dock_border: Color::argb(200, 248, 244, 234),

                key_top: Color::argb(255, 250, 246, 236),
                key_bottom: Color::argb(255, 239, 233, 219),
                key_bevel: Color::argb(255, 198, 190, 172),
                key_border: Color::argb(200, 202, 194, 176),
                key_highlight: Color::argb(200, 255, 253, 248),
                key_text: Color::argb(255, 58, 52, 43),

                mod_top: Color::argb(255, 158, 184, 147),
                mod_bottom: Color::argb(255, 136, 164, 125),
                mod_bevel: Color::argb(255, 102, 126, 93),
                mod_border: Color::argb(210, 114, 140, 104),
                mod_text: Color::argb(255, 36, 49, 32),

                accent_top: Color::argb(255, 92, 134, 80),
                accent_bottom: Color::argb(255, 72, 109, 62),
                accent_bevel: Color::argb(255, 48, 74, 41),
                accent_border: Color::argb(220, 195, 222, 184),
                accent_glow: Color::argb(95, 92, 134, 80),
                accent_text: Color::argb(255, 252, 250, 244),

                mouse_top: Color::argb(255, 214, 168, 138),
                mouse_bottom: Color::argb(255, 194, 146, 116),
                mouse_bevel: Color::argb(255, 152, 108, 82),
                mouse_border: Color::argb(210, 172, 126, 98),
                mouse_text: Color::argb(255, 62, 36, 22),

                plus_text: Color::argb(180, 118, 108, 92),
                badge_bg: Color::argb(255, 194, 118, 84),
                badge_text: Color::argb(255, 255, 251, 245),
            },
        }
    }
}
