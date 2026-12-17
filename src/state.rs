use std::collections::{HashMap, HashSet, VecDeque};

use crate::config::{Config, DisplayMode, Language, PositionMode};
use crate::keys::{
    format_vk, is_modifier_vk, key_normalized_pos, modifier_label, paw_side_for_vk, CapKind,
    CapSpec, Modifiers, PawSide,
};

pub const MAX_TOKENS: usize = 8;
pub const FADE_OUT_MS: f32 = 340.0;
pub const POP_IN_MS: f32 = 130.0;
pub const KEY_GLOW_DECAY_MS: f32 = 340.0;
pub const PAW_TAP_MS: f32 = 155.0;
pub const BOUNCE_MS: f32 = 160.0;
pub const RIGHT_HAND_RETURN_MS: f32 = 480.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rect {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

impl Rect {
    pub fn width(self) -> i32 {
        (self.right - self.left).max(0)
    }

    pub fn height(self) -> i32 {
        (self.bottom - self.top).max(0)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MouseAction {
    LeftClick,
    RightClick,
    MiddleClick,
    WheelUp,
    WheelDown,
}

impl MouseAction {
    pub fn label(self) -> &'static str {
        match self {
            Self::LeftClick => "L-Click",
            Self::RightClick => "R-Click",
            Self::MiddleClick => "M-Click",
            Self::WheelUp => "Scroll ↑",
            Self::WheelDown => "Scroll ↓",
        }
    }
}

#[derive(Debug, Clone)]
pub struct KeyToken {
    pub caps: Vec<CapSpec>,
    pub count: u32,
    pub is_combo: bool,
    pub age_ms: f32,
    pub pop_ms: f32,
}

impl KeyToken {
    pub fn signature_matches(&self, caps: &[CapSpec]) -> bool {
        self.caps.len() == caps.len()
            && self
                .caps
                .iter()
                .zip(caps.iter())
                .all(|(a, b)| a.label == b.label && a.kind == b.kind)
    }

    pub fn pop_progress(&self) -> f32 {
        (self.pop_ms / POP_IN_MS).clamp(0.0, 1.0)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Sparkle {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub size: f32,
    pub life_ms: f32,
    pub max_life_ms: f32,
    pub is_accent: bool,
}

#[derive(Debug, Clone)]
pub struct PetState {
    pub time_ms: f32,
    pub blink_timer_ms: f32,
    pub blink_progress: f32,

    // Left hand (viewer's left — dedicated to the keyboard)
    pub left_paw_ms: f32,
    pub left_held: bool,
    pub left_kx: f32,
    pub left_ky: f32,
    pub left_target_kx: f32,
    pub left_target_ky: f32,

    // Right hand (viewer's right — holds the movable mouse, swings over to type right-hand keys)
    pub right_paw_ms: f32,
    pub right_held: bool,
    pub right_kx: f32,
    pub right_ky: f32,
    pub right_target_kx: f32,
    pub right_target_ky: f32,
    /// `0.0` = gripping the virtual mouse on the mousepad; `1.0` = typing on the keyboard.
    pub right_on_kb: f32,
    pub right_kb_hold_ms: f32,

    // Virtual mouse normalized position on the mousepad `[-1.0, 1.0]`
    pub mouse_nx: f32,
    pub mouse_ny: f32,
    pub mouse_target_nx: f32,
    pub mouse_target_ny: f32,
    pub mouse_left_down: bool,
    pub mouse_right_down: bool,
    pub mouse_mid_down: bool,
    pub mouse_left_glow: f32,
    pub mouse_right_glow: f32,
    pub mouse_mid_glow: f32,
    pub wheel_offset: f32, // kicks -1..+1 on scroll

    // Subtle body expressions
    pub bounce_ms: f32,
    pub happy_ms: f32,
    pub typing_ms: f32,
    pub look_x: f32,
    pub look_y: f32,
    pub sparkles: Vec<Sparkle>,
    rng: u32,
    burst_count: u32,
}

impl Default for PetState {
    fn default() -> Self {
        Self {
            time_ms: 0.0,
            blink_timer_ms: 3100.0,
            blink_progress: 0.0,
            left_paw_ms: 0.0,
            left_held: false,
            left_kx: 0.28,
            left_ky: 0.52,
            left_target_kx: 0.28,
            left_target_ky: 0.52,
            right_paw_ms: 0.0,
            right_held: false,
            right_kx: 0.68,
            right_ky: 0.52,
            right_target_kx: 0.68,
            right_target_ky: 0.52,
            right_on_kb: 0.0, // starts holding the virtual mouse!
            right_kb_hold_ms: 0.0,
            mouse_nx: 0.0,
            mouse_ny: 0.0,
            mouse_target_nx: 0.0,
            mouse_target_ny: 0.0,
            mouse_left_down: false,
            mouse_right_down: false,
            mouse_mid_down: false,
            mouse_left_glow: 0.0,
            mouse_right_glow: 0.0,
            mouse_mid_glow: 0.0,
            wheel_offset: 0.0,
            bounce_ms: 0.0,
            happy_ms: 0.0,
            typing_ms: 0.0,
            look_x: 0.0,
            look_y: 0.15,
            sparkles: Vec::new(),
            rng: 0x5A17_9C31,
            burst_count: 0,
        }
    }
}

impl PetState {
    fn next_f32(&mut self) -> f32 {
        let mut x = self.rng;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.rng = x;
        (x & 0x00FF_FFFF) as f32 / 16_777_215.0
    }

    pub fn trigger_key(&mut self, vk: u32, is_combo: bool) {
        let (kx, ky) = key_normalized_pos(vk);
        let side = if is_combo {
            PawSide::Both
        } else {
            paw_side_for_vk(vk)
        };

        match side {
            PawSide::Left => {
                self.left_target_kx = kx;
                self.left_target_ky = ky;
                self.left_paw_ms = PAW_TAP_MS;
            }
            PawSide::Right => {
                self.right_target_kx = kx;
                self.right_target_ky = ky;
                self.right_paw_ms = PAW_TAP_MS;
                self.right_kb_hold_ms = RIGHT_HAND_RETURN_MS;
            }
            PawSide::Both => {
                self.left_target_kx = if kx < 0.5 { kx } else { 0.14 };
                self.left_target_ky = if kx < 0.5 { ky } else { 0.85 };
                self.right_target_kx = if kx >= 0.5 { kx } else { 0.56 };
                self.right_target_ky = ky;
                self.left_paw_ms = PAW_TAP_MS;
                self.right_paw_ms = PAW_TAP_MS;
                self.right_kb_hold_ms = RIGHT_HAND_RETURN_MS;
            }
        }

        self.bounce_ms = BOUNCE_MS;
        self.typing_ms = 320.0;
        self.burst_count = self.burst_count.saturating_add(1);

        if is_combo {
            self.happy_ms = 420.0;
            self.spawn_sparkles(3, true);
        } else if self.burst_count.is_multiple_of(10) {
            self.spawn_sparkles(1, false);
        }
    }

    pub fn set_mouse_normalized(&mut self, nx: f32, ny: f32) -> bool {
        let cnx = nx.clamp(-1.0, 1.0);
        let cny = ny.clamp(-1.0, 1.0);
        let moved = (cnx - self.mouse_target_nx).abs() > 0.008
            || (cny - self.mouse_target_ny).abs() > 0.008;
        self.mouse_target_nx = cnx;
        self.mouse_target_ny = cny;
        if moved && !self.right_held {
            // Pull right hand back to the mouse promptly when the user moves the real mouse
            self.right_kb_hold_ms = self.right_kb_hold_ms.min(60.0);
        }
        moved
    }

    pub fn set_mouse_button(&mut self, button: u8, down: bool) {
        match button {
            0 => {
                self.mouse_left_down = down;
                if down {
                    self.mouse_left_glow = 1.0;
                }
            }
            1 => {
                self.mouse_right_down = down;
                if down {
                    self.mouse_right_glow = 1.0;
                }
            }
            _ => {
                self.mouse_mid_down = down;
                if down {
                    self.mouse_mid_glow = 1.0;
                }
            }
        }
        if down {
            self.right_kb_hold_ms = 0.0;
            self.bounce_ms = self.bounce_ms.max(100.0);
        }
    }

    pub fn trigger_wheel(&mut self, up: bool) {
        self.mouse_mid_glow = 1.0;
        self.wheel_offset = if up { -1.0 } else { 1.0 };
        self.right_kb_hold_ms = 0.0;
    }

    pub fn spawn_sparkles(&mut self, count: usize, accent: bool) {
        for _ in 0..count {
            if self.sparkles.len() >= 8 {
                self.sparkles.remove(0);
            }
            let side = if self.next_f32() > 0.5 { 1.0 } else { -1.0 };
            let x = -12.0 + side * (42.0 + self.next_f32() * 26.0);
            let y = -68.0 + (self.next_f32() - 0.5) * 28.0;
            let vx = side * (0.012 + self.next_f32() * 0.02);
            let vy = -(0.028 + self.next_f32() * 0.03);
            let size = 3.8 + self.next_f32() * 3.0;
            let max_life_ms = 420.0 + self.next_f32() * 180.0;
            let is_accent = accent && self.next_f32() > 0.35;
            self.sparkles.push(Sparkle {
                x,
                y,
                vx,
                vy,
                size,
                life_ms: 0.0,
                max_life_ms,
                is_accent,
            });
        }
    }

    pub fn clear_for_sleep(&mut self) {
        self.left_paw_ms = 0.0;
        self.right_paw_ms = 0.0;
        self.left_held = false;
        self.right_held = false;
        self.mouse_left_down = false;
        self.mouse_right_down = false;
        self.mouse_mid_down = false;
        self.happy_ms = 0.0;
        self.typing_ms = 0.0;
        self.right_kb_hold_ms = 0.0;
        self.burst_count = 0;
        self.sparkles.clear();
    }

    pub fn update_held(&mut self, pressed: &HashSet<u32>) {
        let mut l = false;
        let mut r = false;
        for &vk in pressed {
            match paw_side_for_vk(vk) {
                PawSide::Left => l = true,
                PawSide::Right => r = true,
                PawSide::Both => {
                    l = true;
                    r = true;
                }
            }
        }
        self.left_held = l;
        self.right_held = r;
    }

    pub fn tick(&mut self, dt_ms: f32, paused: bool) {
        self.time_ms += dt_ms;
        self.left_paw_ms = (self.left_paw_ms - dt_ms).max(0.0);
        self.right_paw_ms = (self.right_paw_ms - dt_ms).max(0.0);
        self.bounce_ms = (self.bounce_ms - dt_ms).max(0.0);
        self.happy_ms = (self.happy_ms - dt_ms).max(0.0);
        self.typing_ms = (self.typing_ms - dt_ms).max(0.0);

        if self.right_held {
            self.right_kb_hold_ms = self.right_kb_hold_ms.max(RIGHT_HAND_RETURN_MS);
        } else {
            self.right_kb_hold_ms = (self.right_kb_hold_ms - dt_ms).max(0.0);
        }

        // Smooth hand positions toward target keys (or relax back to home row)
        let hand_t = 1.0 - (-dt_ms * 0.032).exp();
        if self.typing_ms <= 0.0 && !self.left_held {
            self.left_target_kx += (0.28 - self.left_target_kx) * (1.0 - (-dt_ms * 0.004).exp());
            self.left_target_ky += (0.52 - self.left_target_ky) * (1.0 - (-dt_ms * 0.004).exp());
        }
        self.left_kx += (self.left_target_kx - self.left_kx) * hand_t;
        self.left_ky += (self.left_target_ky - self.left_ky) * hand_t;
        self.right_kx += (self.right_target_kx - self.right_kx) * hand_t;
        self.right_ky += (self.right_target_ky - self.right_ky) * hand_t;

        // Smooth blend of right arm between virtual mouse (0) and keyboard (1)
        let target_kb = if !paused && (self.right_kb_hold_ms > 0.0 || self.right_paw_ms > 0.0) {
            1.0
        } else {
            0.0
        };
        let blend_rate = if target_kb > self.right_on_kb {
            0.035
        } else {
            0.018
        };
        self.right_on_kb += (target_kb - self.right_on_kb) * (1.0 - (-dt_ms * blend_rate).exp());

        // Smooth virtual mouse gliding across the mousepad
        let mouse_t = 1.0 - (-dt_ms * 0.040).exp();
        self.mouse_nx += (self.mouse_target_nx - self.mouse_nx) * mouse_t;
        self.mouse_ny += (self.mouse_target_ny - self.mouse_ny) * mouse_t;

        // Button glow decay
        let glow_decay = dt_ms / 220.0;
        self.mouse_left_glow = if self.mouse_left_down {
            1.0
        } else {
            (self.mouse_left_glow - glow_decay).max(0.0)
        };
        self.mouse_right_glow = if self.mouse_right_down {
            1.0
        } else {
            (self.mouse_right_glow - glow_decay).max(0.0)
        };
        self.mouse_mid_glow = if self.mouse_mid_down {
            1.0
        } else {
            (self.mouse_mid_glow - glow_decay).max(0.0)
        };
        self.wheel_offset *= 1.0 - (dt_ms * 0.02).min(0.9);

        // Pupils subtly glance toward cursor when browsing, or slightly down while typing
        let (tlx, tly) = if self.typing_ms > 0.0 && self.right_on_kb > 0.4 {
            let bias = (self.left_kx + self.right_kx) - 1.0;
            (bias * 0.6, 0.55)
        } else {
            (self.mouse_nx * 0.78, self.mouse_ny * 0.55)
        };
        let gaze_t = 1.0 - (-dt_ms * 0.014).exp();
        self.look_x += (tlx - self.look_x) * gaze_t;
        self.look_y += (tly - self.look_y) * gaze_t;

        // Natural blinking schedule (slow deadpan blinks)
        if paused {
            self.blink_progress = 1.0;
        } else if self.blink_timer_ms > 0.0 {
            self.blink_timer_ms -= dt_ms;
            self.blink_progress = 0.0;
            if self.blink_timer_ms <= 0.0 {
                self.blink_progress = 0.001;
            }
        } else {
            self.blink_progress += dt_ms / 115.0;
            if self.blink_progress >= 2.0 {
                self.blink_progress = 0.0;
                self.blink_timer_ms = 2800.0 + self.next_f32() * 3200.0;
            }
        }

        for sp in &mut self.sparkles {
            sp.life_ms += dt_ms;
            sp.x += sp.vx * dt_ms;
            sp.y += sp.vy * dt_ms;
            sp.vy *= 0.985;
        }
        self.sparkles.retain(|sp| sp.life_ms < sp.max_life_ms);
    }

    /// Eyelid closure factor `0.0` (wide open) .. `1.0` (fully shut).
    pub fn eyelid_closed(&self, paused: bool) -> f32 {
        if paused {
            return 1.0;
        }
        let p = if self.blink_progress <= 1.0 {
            self.blink_progress
        } else {
            2.0 - self.blink_progress
        };
        p.clamp(0.0, 1.0)
    }

    pub fn is_animating_fast(&self) -> bool {
        self.left_paw_ms > 0.0
            || self.right_paw_ms > 0.0
            || self.bounce_ms > 0.0
            || self.happy_ms > 0.0
            || (self.right_on_kb > 0.01 && self.right_on_kb < 0.99)
            || (self.mouse_nx - self.mouse_target_nx).abs() > 0.005
            || (self.mouse_ny - self.mouse_target_ny).abs() > 0.005
            || self.mouse_left_glow > 0.01
            || self.mouse_right_glow > 0.01
            || self.mouse_mid_glow > 0.01
            || !self.sparkles.is_empty()
    }
}

pub struct OverlayState {
    pub config: Config,
    pub paused: bool,
    pub dragging: bool,
    pub modifiers: Modifiers,
    pub pressed_vks: HashSet<u32>,
    pub key_glow: HashMap<u32, f32>,
    pub tokens: VecDeque<KeyToken>,
    pub pet: PetState,
    pub idle_ms: f32,
    pub stream_alpha: f32,
    pub banner_text: Option<(String, f32)>,
    pending_mod_tap: Option<u32>,
    last_token_ms_ago: f32,
    pub dirty: bool,
}

impl OverlayState {
    pub fn new(config: Config) -> Self {
        Self {
            config,
            paused: false,
            dragging: false,
            modifiers: Modifiers::default(),
            pressed_vks: HashSet::new(),
            key_glow: HashMap::new(),
            tokens: VecDeque::new(),
            pet: PetState::default(),
            idle_ms: 0.0,
            stream_alpha: 0.0,
            banner_text: None,
            pending_mod_tap: None,
            last_token_ms_ago: 9999.0,
            dirty: true,
        }
    }

    pub fn show_banner(&mut self, text: impl Into<String>, duration_ms: f32) {
        self.banner_text = Some((text.into(), duration_ms));
        self.dirty = true;
    }

    pub fn show_welcome(&mut self) {
        let msg = match self.config.language {
            Language::ZhCn => "奶蛙已就绪 · 可直接拖动窗口",
            Language::En => "Milk Frog Ready · Drag to Move",
        };
        self.pet.happy_ms = 480.0;
        self.show_banner(msg, 2400.0);
    }

    pub fn set_paused(&mut self, paused: bool) {
        self.paused = paused;
        self.pressed_vks.clear();
        self.key_glow.clear();
        self.modifiers = Modifiers::default();
        self.pending_mod_tap = None;
        if paused {
            self.tokens.clear();
            self.stream_alpha = 0.0;
            self.pet.clear_for_sleep();
            let msg = match self.config.language {
                Language::ZhCn => "已暂停 · 休眠中 (隐私模式)",
                Language::En => "Paused · Sleeping (Privacy)",
            };
            self.show_banner(msg, 1200.0);
        } else {
            self.pet.bounce_ms = BOUNCE_MS;
            let msg = match self.config.language {
                Language::ZhCn => "已恢复 · 醒来啦",
                Language::En => "Resumed · Awake",
            };
            self.show_banner(msg, 1100.0);
        }
        self.dirty = true;
    }

    pub fn toggle_paused(&mut self) {
        self.set_paused(!self.paused);
    }

    pub fn clear_tokens(&mut self) {
        self.tokens.clear();
        self.stream_alpha = 0.0;
        self.dirty = true;
    }

    pub fn sync_modifiers(&mut self, ctrl: bool, shift: bool, alt: bool, win: bool) {
        if !ctrl {
            self.pressed_vks.remove(&0x11);
            self.pressed_vks.remove(&0xA2);
            self.pressed_vks.remove(&0xA3);
        }
        if !shift {
            self.pressed_vks.remove(&0x10);
            self.pressed_vks.remove(&0xA0);
            self.pressed_vks.remove(&0xA1);
        }
        if !alt {
            self.pressed_vks.remove(&0x12);
            self.pressed_vks.remove(&0xA4);
            self.pressed_vks.remove(&0xA5);
        }
        if !win {
            self.pressed_vks.remove(&0x5B);
            self.pressed_vks.remove(&0x5C);
        }
        self.modifiers.ctrl = ctrl;
        self.modifiers.shift = shift;
        self.modifiers.alt = alt;
        self.modifiers.win = win;
    }

    pub fn on_key_down(&mut self, vk: u32, caps_lock: bool) {
        if self.paused || vk == 0xE5 {
            return;
        }

        let was_down = self.pressed_vks.contains(&vk);
        self.pressed_vks.insert(vk);
        self.key_glow.insert(vk, 1.0);
        self.pet.update_held(&self.pressed_vks);
        self.dirty = true;

        self.update_modifier_flags();

        if is_modifier_vk(vk) {
            if !was_down {
                self.pending_mod_tap = Some(vk);
                self.pet.trigger_key(vk, false);
            }
            return;
        }

        self.pending_mod_tap = None;

        // Ignore our own global hotkeys from cluttering the overlay
        if self.modifiers.ctrl && self.modifiers.alt && matches!(vk, 0x50 | 0x4D | 0x4C) {
            return;
        }

        let is_combo = self.modifiers.has_command_mod();
        self.pet.trigger_key(vk, is_combo);

        if !self.config.show_key_bubbles && self.config.display_mode == DisplayMode::Pet {
            return;
        }
        if self.config.shortcuts_only && !is_combo {
            return;
        }

        let mut caps = Vec::new();
        if is_combo {
            if self.modifiers.ctrl {
                caps.push(CapSpec {
                    label: "Ctrl".into(),
                    kind: CapKind::Modifier,
                    vk: 0xA2,
                });
            }
            if self.modifiers.shift {
                caps.push(CapSpec {
                    label: "Shift".into(),
                    kind: CapKind::Modifier,
                    vk: 0xA0,
                });
            }
            if self.modifiers.alt {
                caps.push(CapSpec {
                    label: "Alt".into(),
                    kind: CapKind::Modifier,
                    vk: 0xA4,
                });
            }
            if self.modifiers.win {
                caps.push(CapSpec {
                    label: "Win".into(),
                    kind: CapKind::Modifier,
                    vk: 0x5B,
                });
            }
        }

        let (label, kind) = format_vk(vk, self.modifiers.shift, caps_lock, is_combo);
        caps.push(CapSpec { label, kind, vk });

        self.push_token(caps, is_combo);
    }

    pub fn on_key_up(&mut self, vk: u32) {
        self.pressed_vks.remove(&vk);
        self.update_modifier_flags();
        self.pet.update_held(&self.pressed_vks);

        if self.paused {
            return;
        }

        if let Some(pending) = self.pending_mod_tap {
            if pending == vk && !self.modifiers.any() {
                self.pending_mod_tap = None;
                let allow_bubble = self.config.show_key_bubbles
                    || self.config.display_mode != DisplayMode::Pet;
                if matches!(vk, 0x5B | 0x5C) && !self.config.shortcuts_only && allow_bubble {
                    if let Some(label) = modifier_label(vk) {
                        self.push_token(
                            vec![CapSpec {
                                label: label.into(),
                                kind: CapKind::Modifier,
                                vk,
                            }],
                            false,
                        );
                    }
                }
            } else if pending == vk {
                self.pending_mod_tap = None;
            }
        }
        self.dirty = true;
    }

    pub fn on_mouse_button(&mut self, button: u8, down: bool) {
        if self.paused {
            return;
        }
        self.pet.set_mouse_button(button, down);
        self.dirty = true;
        if !down || self.dragging {
            return;
        }
        if !self.config.show_mouse_clicks
            || self.config.shortcuts_only
            || (!self.config.show_key_bubbles && self.config.display_mode == DisplayMode::Pet)
        {
            return;
        }
        let action = match button {
            0 => MouseAction::LeftClick,
            1 => MouseAction::RightClick,
            _ => MouseAction::MiddleClick,
        };
        self.push_token(
            vec![CapSpec {
                label: action.label().into(),
                kind: CapKind::Mouse,
                vk: 0,
            }],
            false,
        );
    }

    pub fn on_mouse_wheel(&mut self, up: bool) {
        if self.paused {
            return;
        }
        self.pet.trigger_wheel(up);
        self.dirty = true;
        if !self.config.show_mouse_clicks
            || self.config.shortcuts_only
            || (!self.config.show_key_bubbles && self.config.display_mode == DisplayMode::Pet)
        {
            return;
        }
        let action = if up {
            MouseAction::WheelUp
        } else {
            MouseAction::WheelDown
        };
        self.push_token(
            vec![CapSpec {
                label: action.label().into(),
                kind: CapKind::Mouse,
                vk: 0,
            }],
            false,
        );
    }

    fn update_modifier_flags(&mut self) {
        self.modifiers.ctrl =
            self.pressed_vks.contains(&0x11)
                || self.pressed_vks.contains(&0xA2)
                || self.pressed_vks.contains(&0xA3);
        self.modifiers.shift =
            self.pressed_vks.contains(&0x10)
                || self.pressed_vks.contains(&0xA0)
                || self.pressed_vks.contains(&0xA1);
        self.modifiers.alt =
            self.pressed_vks.contains(&0x12)
                || self.pressed_vks.contains(&0xA4)
                || self.pressed_vks.contains(&0xA5);
        self.modifiers.win =
            self.pressed_vks.contains(&0x5B) || self.pressed_vks.contains(&0x5C);
    }

    fn push_token(&mut self, caps: Vec<CapSpec>, is_combo: bool) {
        if self.banner_text.is_some() {
            self.banner_text = None;
        }
        if self.stream_alpha < 0.05 {
            self.tokens.clear();
        }

        let should_merge = if let Some(last) = self.tokens.back() {
            last.signature_matches(&caps) && self.last_token_ms_ago < 650.0
        } else {
            false
        };

        let max_len = if self.config.display_mode == DisplayMode::Pet {
            6
        } else {
            MAX_TOKENS
        };

        if should_merge {
            if let Some(last) = self.tokens.back_mut() {
                last.count = last.count.saturating_add(1);
                last.pop_ms = 0.0;
                last.age_ms = 0.0;
            }
        } else {
            if is_combo && self.tokens.len() >= 4 {
                while self.tokens.len() >= 4 {
                    self.tokens.pop_front();
                }
            }
            self.tokens.push_back(KeyToken {
                caps,
                count: 1,
                is_combo,
                age_ms: 0.0,
                pop_ms: 0.0,
            });
            while self.tokens.len() > max_len {
                self.tokens.pop_front();
            }
        }

        self.idle_ms = 0.0;
        self.last_token_ms_ago = 0.0;
        self.stream_alpha = 1.0;
        self.dirty = true;
    }

    /// Advance animations by `dt_ms`. Returns `true` if a repaint is needed.
    pub fn tick(&mut self, dt_ms: f32) -> bool {
        let dt = dt_ms.clamp(1.0, 100.0);
        let mut need_redraw = self.dirty;
        self.last_token_ms_ago = (self.last_token_ms_ago + dt).min(60_000.0);
        if self.last_token_ms_ago > 900.0 {
            self.pet.burst_count = 0;
        }

        if let Some((_, remaining)) = &mut self.banner_text {
            *remaining -= dt;
            need_redraw = true;
            if *remaining <= 0.0 {
                self.banner_text = None;
            }
        }

        if !self.tokens.is_empty() {
            for tok in &mut self.tokens {
                tok.age_ms += dt;
                if tok.pop_ms < POP_IN_MS {
                    tok.pop_ms = (tok.pop_ms + dt).min(POP_IN_MS);
                    need_redraw = true;
                }
            }

            if self.pressed_vks.is_empty() {
                self.idle_ms += dt;
            } else {
                self.idle_ms = 0.0;
            }

            let delay = self.config.fade_delay_ms as f32;
            if self.idle_ms > delay {
                let over = self.idle_ms - delay;
                let alpha = (1.0 - over / FADE_OUT_MS).clamp(0.0, 1.0);
                if (alpha - self.stream_alpha).abs() > 0.002 {
                    self.stream_alpha = alpha;
                    need_redraw = true;
                }
                if alpha <= 0.001 {
                    self.tokens.clear();
                    self.stream_alpha = 0.0;
                    need_redraw = true;
                }
            }
        }

        if !self.key_glow.is_empty() {
            let decay = dt / KEY_GLOW_DECAY_MS;
            let pressed = &self.pressed_vks;
            self.key_glow.retain(|vk, glow| {
                if pressed.contains(vk) {
                    if *glow < 1.0 {
                        *glow = 1.0;
                        need_redraw = true;
                    }
                    true
                } else {
                    *glow -= decay;
                    need_redraw = true;
                    *glow > 0.01
                }
            });
        }

        if self.config.display_mode == DisplayMode::Pet {
            self.pet.tick(dt, self.paused);
            if !self.paused || !self.config.hide_when_paused {
                need_redraw = true;
            }
        }

        self.dirty = false;
        need_redraw
    }

    pub fn effective_alpha(&self) -> f32 {
        let base = self.config.opacity as f32 / 255.0;
        let banner_alpha = match &self.banner_text {
            Some((_, rem)) => (*rem / 280.0).clamp(0.0, 1.0),
            None => 0.0,
        };
        let content_alpha = match self.config.display_mode {
            DisplayMode::Pet => {
                if self.paused && self.config.hide_when_paused {
                    0.0
                } else {
                    1.0
                }
            }
            DisplayMode::Keycaps => {
                if self.tokens.is_empty() {
                    0.0
                } else {
                    self.stream_alpha
                }
            }
            DisplayMode::MiniKeyboard => {
                if self.paused {
                    0.0
                } else {
                    1.0
                }
            }
        };
        base * content_alpha.max(banner_alpha)
    }

    pub fn is_visible(&self) -> bool {
        self.effective_alpha() > 0.01
    }

    pub fn wants_high_fps(&self) -> bool {
        if self.config.display_mode != DisplayMode::Pet {
            return true;
        }
        self.pet.is_animating_fast()
            || !self.key_glow.is_empty()
            || !self.tokens.is_empty()
            || self.banner_text.is_some()
    }

    /// Compute the stationary floating window's top-left corner from `(anchor_x, anchor_y)`
    /// (the bottom-center of the pet/desk, keeping the character rock-steady when keycap pills
    /// pop up or shrink above it).
    pub fn compute_window_pos(
        &self,
        win_w: i32,
        win_h: i32,
        anchor_x: i32,
        anchor_y: i32,
        work_area: Rect,
        dpi_scale: f32,
    ) -> (i32, i32) {
        let margin = (20.0 * dpi_scale).round() as i32;
        let (x, y) = match self.config.position_mode {
            PositionMode::Custom => {
                if let (Some(cx), Some(cy)) = (self.config.custom_x, self.config.custom_y) {
                    (cx - anchor_x, cy - anchor_y)
                } else {
                    (
                        work_area.right - win_w - margin,
                        work_area.bottom - win_h - margin / 2,
                    )
                }
            }
            PositionMode::BottomRight => (
                work_area.right - win_w - margin,
                work_area.bottom - win_h - margin / 2,
            ),
            PositionMode::BottomLeft => (
                work_area.left + margin,
                work_area.bottom - win_h - margin / 2,
            ),
            PositionMode::BottomCenter => (
                work_area.left + (work_area.width() - win_w) / 2,
                work_area.bottom - win_h - margin / 2,
            ),
            PositionMode::TopRight => (work_area.right - win_w - margin, work_area.top + margin),
            PositionMode::TopLeft => (work_area.left + margin, work_area.top + margin),
        };

        if self.config.position_mode == PositionMode::Custom {
            // Keep at least part of the window reachable on screen without blocking multi-monitor drag
            (x, y)
        } else {
            let max_x = (work_area.right - win_w - 4).max(work_area.left);
            let max_y = (work_area.bottom - win_h - 4).max(work_area.top);
            (
                x.clamp(work_area.left + 4, max_x),
                y.clamp(work_area.top + 4, max_y),
            )
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn right_hand_swings_to_keyboard_then_returns_to_mouse() {
        let mut s = OverlayState::new(Config::default());
        assert!(s.pet.right_on_kb < 0.05);
        s.on_key_down(0x4C, false); // L (right hand)
        for _ in 0..10 {
            s.tick(16.0);
        }
        assert!(s.pet.right_on_kb > 0.7);
        s.on_key_up(0x4C);
        s.pet.set_mouse_normalized(0.8, -0.5);
        for _ in 0..30 {
            s.tick(16.0);
        }
        assert!(s.pet.right_on_kb < 0.25);
        assert!(s.pet.mouse_nx > 0.6);
    }

    #[test]
    fn merges_shortcuts_and_counts_repeats() {
        let mut s = OverlayState::new(Config::default());
        s.on_key_down(0xA2, false);
        s.on_key_down(0x43, false);
        s.on_key_up(0x43);
        s.on_key_up(0xA2);
        assert_eq!(s.tokens.len(), 1);
        assert_eq!(s.tokens[0].caps.len(), 2);

        s.on_key_down(0x08, false);
        s.on_key_up(0x08);
        s.on_key_down(0x08, false);
        s.on_key_up(0x08);
        assert_eq!(s.tokens.len(), 2);
        assert_eq!(s.tokens[1].count, 2);
    }

    #[test]
    fn custom_position_keeps_bottom_anchor_steady() {
        let cfg = Config {
            position_mode: PositionMode::Custom,
            custom_x: Some(1500),
            custom_y: Some(1000),
            ..Config::default()
        };
        let s = OverlayState::new(cfg);
        let area = Rect {
            left: 0,
            top: 0,
            right: 1920,
            bottom: 1040,
        };
        let (x1, y1) = s.compute_window_pos(300, 200, 150, 190, area, 1.0);
        let (x2, y2) = s.compute_window_pos(420, 260, 210, 250, area, 1.0);
        assert_eq!(x1 + 150, x2 + 210);
        assert_eq!(y1 + 190, y2 + 250);
    }

    #[test]
    fn pause_clears_and_puts_pet_to_sleep() {
        let mut s = OverlayState::new(Config::default());
        s.on_key_down(0x41, false);
        s.set_paused(true);
        assert!(s.tokens.is_empty());
        assert!(s.is_visible());
        s.on_key_down(0x42, false);
        assert!(s.tokens.is_empty());
        s.config.hide_when_paused = true;
        s.banner_text = None;
        assert!(!s.is_visible());
    }
}
