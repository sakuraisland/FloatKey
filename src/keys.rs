/// Bitflags tracking active modifier keys.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Modifiers {
    pub ctrl: bool,
    pub shift: bool,
    pub alt: bool,
    pub win: bool,
}

impl Modifiers {
    pub fn has_command_mod(self) -> bool {
        self.ctrl || self.alt || self.win
    }

    pub fn any(self) -> bool {
        self.ctrl || self.shift || self.alt || self.win
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PawSide {
    Left,
    Right,
    Both,
}

/// Map a virtual-key code to the left, right, or both paws of the desktop pet.
pub fn paw_side_for_vk(vk: u32) -> PawSide {
    match vk {
        0x20 => PawSide::Both, // Space
        0x09 | 0x14 | 0x1B | 0xC0 | 0x31..=0x35 | 0x51 | 0x57 | 0x45 | 0x52 | 0x54 | 0x41
        | 0x53 | 0x44 | 0x46 | 0x47 | 0x5A | 0x58 | 0x43 | 0x56 | 0x42 | 0xA0 | 0xA2 | 0xA4
        | 0x5B | 0x70..=0x74 => PawSide::Left,
        _ => PawSide::Right,
    }
}

/// Return the normalized `(x, y)` center in `[0.0, 1.0]` of a key on the 60% ANSI keyboard
/// so the desktop pet's hand reaches toward the actual key pressed.
pub fn key_normalized_pos(vk: u32) -> (f32, f32) {
    let target = match vk {
        0x10 => 0xA0,
        0x11 => 0xA2,
        0x12 => 0xA4,
        0x5C => 0x5B,
        _ => vk,
    };
    let rows = MINI_KEYBOARD_ROWS.len() as f32;
    for (ri, row) in MINI_KEYBOARD_ROWS.iter().enumerate() {
        let mut u = 0.0_f32;
        for k in *row {
            if k.vk == target {
                let cx = (u + k.units * 0.5) / 15.0;
                let cy = (ri as f32 + 0.5) / rows;
                return (cx.clamp(0.05, 0.95), cy.clamp(0.08, 0.92));
            }
            u += k.units;
        }
    }
    match paw_side_for_vk(vk) {
        PawSide::Left => (0.28, 0.5),
        PawSide::Right => (0.72, 0.5),
        PawSide::Both => (0.5, 0.88),
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CapKind {
    Normal,
    Modifier,
    Mouse,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CapSpec {
    pub label: String,
    pub kind: CapKind,
    pub vk: u32,
}

pub fn is_modifier_vk(vk: u32) -> bool {
    matches!(
        vk,
        0x10 | 0x11 | 0x12 | 0xA0 | 0xA1 | 0xA2 | 0xA3 | 0xA4 | 0xA5 | 0x5B | 0x5C
    )
}

/// Normalize left/right generic modifier codes when highlighting mini-keyboard keys.
pub fn normalize_mod_for_combo(vk: u32) -> u32 {
    match vk {
        0xA0 | 0xA1 => 0x10,
        0xA2 | 0xA3 => 0x11,
        0xA4 | 0xA5 => 0x12,
        0x5C => 0x5B,
        _ => vk,
    }
}

pub fn modifier_label(vk: u32) -> Option<&'static str> {
    match vk {
        0x11 | 0xA2 | 0xA3 => Some("Ctrl"),
        0x10 | 0xA0 | 0xA1 => Some("Shift"),
        0x12 | 0xA4 | 0xA5 => Some("Alt"),
        0x5B | 0x5C => Some("Win"),
        _ => None,
    }
}

/// Convert a Windows virtual-key code into a crisp display label and kind.
pub fn format_vk(vk: u32, shift: bool, caps_lock: bool, is_combo: bool) -> (String, CapKind) {
    if let Some(m) = modifier_label(vk) {
        return (m.to_string(), CapKind::Modifier);
    }

    let special = match vk {
        0x08 => Some(("⌫ Back", CapKind::Modifier)),
        0x09 => Some(("⇥ Tab", CapKind::Modifier)),
        0x0D => Some(("↵ Enter", CapKind::Modifier)),
        0x13 => Some(("Pause", CapKind::Modifier)),
        0x14 => Some(("Caps", CapKind::Modifier)),
        0x1B => Some(("Esc", CapKind::Modifier)),
        0x20 => Some(("Space", CapKind::Normal)),
        0x21 => Some(("PgUp", CapKind::Modifier)),
        0x22 => Some(("PgDn", CapKind::Modifier)),
        0x23 => Some(("End", CapKind::Modifier)),
        0x24 => Some(("Home", CapKind::Modifier)),
        0x25 => Some(("←", CapKind::Normal)),
        0x26 => Some(("↑", CapKind::Normal)),
        0x27 => Some(("→", CapKind::Normal)),
        0x28 => Some(("↓", CapKind::Normal)),
        0x2C => Some(("PrtSc", CapKind::Modifier)),
        0x2D => Some(("Ins", CapKind::Modifier)),
        0x2E => Some(("Del", CapKind::Modifier)),
        0x5D => Some(("Menu", CapKind::Modifier)),
        0x90 => Some(("Num", CapKind::Modifier)),
        0x91 => Some(("ScrLk", CapKind::Modifier)),
        0xAD => Some(("Mute", CapKind::Modifier)),
        0xAE => Some(("Vol-", CapKind::Modifier)),
        0xAF => Some(("Vol+", CapKind::Modifier)),
        0xB0 => Some(("Next", CapKind::Modifier)),
        0xB1 => Some(("Prev", CapKind::Modifier)),
        0xB3 => Some(("Play", CapKind::Modifier)),
        0x6A => Some(("*", CapKind::Normal)),
        0x6B => Some(("+", CapKind::Normal)),
        0x6D => Some(("-", CapKind::Normal)),
        0x6E => Some((".", CapKind::Normal)),
        0x6F => Some(("/", CapKind::Normal)),
        _ => None,
    };
    if let Some((text, kind)) = special {
        return (text.to_string(), kind);
    }

    // Function keys F1..F24
    if (0x70..=0x87).contains(&vk) {
        return (format!("F{}", vk - 0x6F), CapKind::Modifier);
    }

    // Numpad 0..9
    if (0x60..=0x69).contains(&vk) {
        return (format!("Num{}", vk - 0x60), CapKind::Normal);
    }

    // Letters A..Z
    if (0x41..=0x5A).contains(&vk) {
        let ch = (vk as u8) as char;
        // Keycaps always read cleanest in uppercase inside combos or single caps;
        // when typing lowercase prose we can also keep crisp uppercase keycap legends
        // unless shift is distinct — actually uppercase letters match physical keycaps!
        let _ = (caps_lock, is_combo);
        let display = if !is_combo && !shift && !caps_lock {
            ch.to_ascii_lowercase()
        } else {
            ch
        };
        return (display.to_string(), CapKind::Normal);
    }

    // Top-row digits 0..9
    if (0x30..=0x39).contains(&vk) {
        let shifted = [')', '!', '@', '#', '$', '%', '^', '&', '*', '('];
        let idx = (vk - 0x30) as usize;
        let ch = if shift && !is_combo {
            shifted[idx]
        } else {
            (vk as u8) as char
        };
        return (ch.to_string(), CapKind::Normal);
    }

    // US OEM punctuation keys
    let oem = match vk {
        0xBA => Some((';', ':')),
        0xBB => Some(('=', '+')),
        0xBC => Some((',', '<')),
        0xBD => Some(('-', '_')),
        0xBE => Some(('.', '>')),
        0xBF => Some(('/', '?')),
        0xC0 => Some(('`', '~')),
        0xDB => Some(('[', '{')),
        0xDC => Some(('\\', '|')),
        0xDD => Some((']', '}')),
        0xDE => Some(('\'', '"')),
        _ => None,
    };
    if let Some((normal, shifted)) = oem {
        let ch = if shift && !is_combo { shifted } else { normal };
        return (ch.to_string(), CapKind::Normal);
    }

    (format!("K{:02X}", vk), CapKind::Normal)
}

#[derive(Debug, Clone, Copy)]
pub struct MiniKeyDef {
    pub vk: u32,
    pub label: &'static str,
    pub units: f32,
    pub is_mod: bool,
}

impl MiniKeyDef {
    const fn k(vk: u32, label: &'static str, units: f32) -> Self {
        Self {
            vk,
            label,
            units,
            is_mod: false,
        }
    }

    const fn m(vk: u32, label: &'static str, units: f32) -> Self {
        Self {
            vk,
            label,
            units,
            is_mod: true,
        }
    }
}

/// Compact 60% ANSI layout (15.0 units wide per row).
pub const MINI_KEYBOARD_ROWS: [&[MiniKeyDef]; 5] = [
    &[
        MiniKeyDef::k(0xC0, "`", 1.0),
        MiniKeyDef::k(0x31, "1", 1.0),
        MiniKeyDef::k(0x32, "2", 1.0),
        MiniKeyDef::k(0x33, "3", 1.0),
        MiniKeyDef::k(0x34, "4", 1.0),
        MiniKeyDef::k(0x35, "5", 1.0),
        MiniKeyDef::k(0x36, "6", 1.0),
        MiniKeyDef::k(0x37, "7", 1.0),
        MiniKeyDef::k(0x38, "8", 1.0),
        MiniKeyDef::k(0x39, "9", 1.0),
        MiniKeyDef::k(0x30, "0", 1.0),
        MiniKeyDef::k(0xBD, "-", 1.0),
        MiniKeyDef::k(0xBB, "=", 1.0),
        MiniKeyDef::m(0x08, "Bksp", 2.0),
    ],
    &[
        MiniKeyDef::m(0x09, "Tab", 1.5),
        MiniKeyDef::k(0x51, "Q", 1.0),
        MiniKeyDef::k(0x57, "W", 1.0),
        MiniKeyDef::k(0x45, "E", 1.0),
        MiniKeyDef::k(0x52, "R", 1.0),
        MiniKeyDef::k(0x54, "T", 1.0),
        MiniKeyDef::k(0x59, "Y", 1.0),
        MiniKeyDef::k(0x55, "U", 1.0),
        MiniKeyDef::k(0x49, "I", 1.0),
        MiniKeyDef::k(0x4F, "O", 1.0),
        MiniKeyDef::k(0x50, "P", 1.0),
        MiniKeyDef::k(0xDB, "[", 1.0),
        MiniKeyDef::k(0xDD, "]", 1.0),
        MiniKeyDef::k(0xDC, "\\", 1.5),
    ],
    &[
        MiniKeyDef::m(0x14, "Caps", 1.75),
        MiniKeyDef::k(0x41, "A", 1.0),
        MiniKeyDef::k(0x53, "S", 1.0),
        MiniKeyDef::k(0x44, "D", 1.0),
        MiniKeyDef::k(0x46, "F", 1.0),
        MiniKeyDef::k(0x47, "G", 1.0),
        MiniKeyDef::k(0x48, "H", 1.0),
        MiniKeyDef::k(0x4A, "J", 1.0),
        MiniKeyDef::k(0x4B, "K", 1.0),
        MiniKeyDef::k(0x4C, "L", 1.0),
        MiniKeyDef::k(0xBA, ";", 1.0),
        MiniKeyDef::k(0xDE, "'", 1.0),
        MiniKeyDef::m(0x0D, "Enter", 2.25),
    ],
    &[
        MiniKeyDef::m(0xA0, "Shift", 2.25),
        MiniKeyDef::k(0x5A, "Z", 1.0),
        MiniKeyDef::k(0x58, "X", 1.0),
        MiniKeyDef::k(0x43, "C", 1.0),
        MiniKeyDef::k(0x56, "V", 1.0),
        MiniKeyDef::k(0x42, "B", 1.0),
        MiniKeyDef::k(0x4E, "N", 1.0),
        MiniKeyDef::k(0x4D, "M", 1.0),
        MiniKeyDef::k(0xBC, ",", 1.0),
        MiniKeyDef::k(0xBE, ".", 1.0),
        MiniKeyDef::k(0xBF, "/", 1.0),
        MiniKeyDef::m(0xA1, "Shift", 2.75),
    ],
    &[
        MiniKeyDef::m(0xA2, "Ctrl", 1.25),
        MiniKeyDef::m(0x5B, "Win", 1.25),
        MiniKeyDef::m(0xA4, "Alt", 1.25),
        MiniKeyDef::k(0x20, "", 6.25),
        MiniKeyDef::m(0xA5, "Alt", 1.25),
        MiniKeyDef::m(0x1B, "Esc", 1.25),
        MiniKeyDef::m(0x2E, "Del", 1.25),
        MiniKeyDef::m(0xA3, "Ctrl", 1.25),
    ],
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mini_keyboard_rows_sum_to_15_units() {
        for (i, row) in MINI_KEYBOARD_ROWS.iter().enumerate() {
            let sum: f32 = row.iter().map(|k| k.units).sum();
            assert!((sum - 15.0).abs() < 1e-4, "row {i} summed to {sum}");
        }
    }

    #[test]
    fn format_keys_handles_shift_and_combos() {
        assert_eq!(format_vk(0x41, false, false, false).0, "a");
        assert_eq!(format_vk(0x41, true, false, false).0, "A");
        assert_eq!(format_vk(0x41, false, true, false).0, "A");
        assert_eq!(format_vk(0x43, false, false, true).0, "C");
        assert_eq!(format_vk(0x31, true, false, false).0, "!");
        assert_eq!(format_vk(0x31, true, false, true).0, "1");
    }

    #[test]
    fn paw_side_splits_keyboard_hands() {
        assert_eq!(paw_side_for_vk(0x41), PawSide::Left); // A
        assert_eq!(paw_side_for_vk(0x57), PawSide::Left); // W
        assert_eq!(paw_side_for_vk(0x4C), PawSide::Right); // L
        assert_eq!(paw_side_for_vk(0x0D), PawSide::Right); // Enter
        assert_eq!(paw_side_for_vk(0x20), PawSide::Both); // Space
        let (ax, _) = key_normalized_pos(0x41);
        let (lx, _) = key_normalized_pos(0x4C);
        assert!(ax < 0.35 && lx > 0.55);
    }
}
