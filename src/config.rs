use std::env;
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DisplayMode {
    Pet,
    Keycaps,
    MiniKeyboard,
}

impl DisplayMode {
    pub fn toggle(self) -> Self {
        match self {
            Self::Pet => Self::Keycaps,
            Self::Keycaps => Self::MiniKeyboard,
            Self::MiniKeyboard => Self::Pet,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Pet => "pet",
            Self::Keycaps => "keycaps",
            Self::MiniKeyboard => "mini_keyboard",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "pet" | "mascot" | "frog" => Some(Self::Pet),
            "keycaps" => Some(Self::Keycaps),
            "mini_keyboard" | "keyboard" => Some(Self::MiniKeyboard),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PositionMode {
    BottomRight,
    BottomLeft,
    BottomCenter,
    TopRight,
    TopLeft,
    Custom,
}

impl PositionMode {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::BottomRight => "bottom_right",
            Self::BottomLeft => "bottom_left",
            Self::BottomCenter => "bottom_center",
            Self::TopRight => "top_right",
            Self::TopLeft => "top_left",
            Self::Custom => "custom",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "bottom_right" | "follow" => Some(Self::BottomRight),
            "bottom_left" => Some(Self::BottomLeft),
            "bottom_center" => Some(Self::BottomCenter),
            "top_right" => Some(Self::TopRight),
            "top_left" | "top_center" => Some(Self::TopLeft),
            "custom" => Some(Self::Custom),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThemeId {
    Obsidian,
    Frost,
    Cyber,
    Matcha,
}

impl ThemeId {
    pub const ALL: [ThemeId; 4] = [Self::Obsidian, Self::Frost, Self::Cyber, Self::Matcha];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Obsidian => "obsidian",
            Self::Frost => "frost",
            Self::Cyber => "cyber",
            Self::Matcha => "matcha",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "obsidian" | "dark" => Some(Self::Obsidian),
            "frost" | "light" => Some(Self::Frost),
            "cyber" | "neon" => Some(Self::Cyber),
            "matcha" | "warm" => Some(Self::Matcha),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Language {
    ZhCn,
    En,
}

impl Language {
    pub fn detect_default() -> Self {
        #[cfg(target_os = "windows")]
        {
            let lang_id = unsafe { windows_sys::Win32::Globalization::GetUserDefaultUILanguage() };
            if (lang_id & 0x03FF) == 0x04 {
                return Self::ZhCn;
            }
        }
        Self::En
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::ZhCn => "zh-CN",
            Self::En => "en",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "zh" | "zh-cn" | "zh_cn" | "cn" => Some(Self::ZhCn),
            "en" | "en-us" | "en_us" => Some(Self::En),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UiScale {
    Compact,
    Medium,
    Large,
}

impl UiScale {
    pub fn factor(self) -> f32 {
        match self {
            Self::Compact => 0.80,
            Self::Medium => 1.0,
            Self::Large => 1.25,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Compact => "compact",
            Self::Medium => "medium",
            Self::Large => "large",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "compact" | "small" | "0.80" | "0.82" | "0.85" => Some(Self::Compact),
            "medium" | "normal" | "1.0" => Some(Self::Medium),
            "large" | "big" | "1.25" => Some(Self::Large),
            _ => None,
        }
    }
}

/// Visual and behavioral preferences persisted to `%APPDATA%\FloatKey\settings.ini`.
/// Keystrokes are NEVER stored or written to disk.
#[derive(Debug, Clone, PartialEq)]
pub struct Config {
    pub display_mode: DisplayMode,
    pub position_mode: PositionMode,
    /// Saved bottom-center anchor position when the user drags the floating window.
    pub custom_x: Option<i32>,
    pub custom_y: Option<i32>,
    /// When false (default), you can drag the floating window anywhere and right-click it.
    /// When true, clicks pass straight through the pet (`Ctrl+Alt+L` toggles).
    pub click_through: bool,
    pub theme: ThemeId,
    pub scale: UiScale,
    pub opacity: u8, // 80..=255
    pub show_key_bubbles: bool,
    pub show_mouse_clicks: bool,
    pub shortcuts_only: bool,
    pub hide_when_paused: bool,
    /// Empty string selects the built-in Milk Frog (奶蛙) pet.
    pub skin: String,
    pub language: Language,
    pub fade_delay_ms: u32,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            display_mode: DisplayMode::Pet,
            position_mode: PositionMode::BottomRight,
            custom_x: None,
            custom_y: None,
            click_through: false,
            theme: ThemeId::Obsidian,
            scale: UiScale::Medium,
            opacity: 252,
            show_key_bubbles: true,
            show_mouse_clicks: true,
            shortcuts_only: false,
            hide_when_paused: false,
            skin: String::new(),
            language: Language::detect_default(),
            fade_delay_ms: 1500,
        }
    }
}

impl Config {
    pub fn settings_path() -> Option<PathBuf> {
        env::var_os("APPDATA").map(|dir| PathBuf::from(dir).join("FloatKey").join("settings.ini"))
    }

    pub fn load() -> Self {
        let mut cfg = Self::default();
        let Some(path) = Self::settings_path() else {
            return cfg;
        };
        let Ok(content) = fs::read_to_string(path) else {
            return cfg;
        };
        cfg.apply_ini(&content);
        cfg
    }

    pub fn apply_ini(&mut self, content: &str) {
        for raw_line in content.lines() {
            let line = raw_line.trim();
            if line.is_empty() || line.starts_with('#') || line.starts_with(';') {
                continue;
            }
            let Some((k, v)) = line.split_once('=') else {
                continue;
            };
            let key = k.trim();
            let val = v.trim();
            match key {
                "display_mode" => {
                    if let Some(m) = DisplayMode::parse(val) {
                        self.display_mode = m;
                    }
                }
                "position_mode" => {
                    if let Some(m) = PositionMode::parse(val) {
                        self.position_mode = m;
                    }
                }
                "custom_x" => {
                    self.custom_x = val.parse::<i32>().ok();
                }
                "custom_y" => {
                    self.custom_y = val.parse::<i32>().ok();
                }
                "click_through" => {
                    if let Some(b) = parse_bool(val) {
                        self.click_through = b;
                    }
                }
                "theme" => {
                    if let Some(t) = ThemeId::parse(val) {
                        self.theme = t;
                    }
                }
                "scale" => {
                    if let Some(s) = UiScale::parse(val) {
                        self.scale = s;
                    }
                }
                "opacity" => {
                    if let Ok(o) = val.parse::<u8>() {
                        self.opacity = o.clamp(80, 255);
                    }
                }
                "show_key_bubbles" => {
                    if let Some(b) = parse_bool(val) {
                        self.show_key_bubbles = b;
                    }
                }
                "show_mouse_clicks" => {
                    if let Some(b) = parse_bool(val) {
                        self.show_mouse_clicks = b;
                    }
                }
                "shortcuts_only" => {
                    if let Some(b) = parse_bool(val) {
                        self.shortcuts_only = b;
                    }
                }
                "hide_when_paused" => {
                    if let Some(b) = parse_bool(val) {
                        self.hide_when_paused = b;
                    }
                }
                "skin" => {
                    if !val.contains('/') && !val.contains('\\') && !val.contains("..") {
                        self.skin = val.to_string();
                    }
                }
                "language" => {
                    if let Some(l) = Language::parse(val) {
                        self.language = l;
                    }
                }
                "fade_delay_ms" => {
                    if let Ok(ms) = val.parse::<u32>() {
                        self.fade_delay_ms = ms.clamp(400, 10_000);
                    }
                }
                _ => {}
            }
        }
    }

    pub fn to_ini(&self) -> String {
        let cx = self.custom_x.map(|v| v.to_string()).unwrap_or_default();
        let cy = self.custom_y.map(|v| v.to_string()).unwrap_or_default();
        format!(
            "# FloatKey preferences (no keystrokes are ever recorded)\n\
             display_mode={}\n\
             position_mode={}\n\
             custom_x={cx}\n\
             custom_y={cy}\n\
             click_through={}\n\
             theme={}\n\
             scale={}\n\
             opacity={}\n\
             show_key_bubbles={}\n\
             show_mouse_clicks={}\n\
             shortcuts_only={}\n\
             hide_when_paused={}\n\
             skin={}\n\
             language={}\n\
             fade_delay_ms={}\n",
            self.display_mode.as_str(),
            self.position_mode.as_str(),
            self.click_through,
            self.theme.as_str(),
            self.scale.as_str(),
            self.opacity,
            self.show_key_bubbles,
            self.show_mouse_clicks,
            self.shortcuts_only,
            self.hide_when_paused,
            self.skin,
            self.language.as_str(),
            self.fade_delay_ms,
        )
    }

    pub fn save(&self) {
        let Some(path) = Self::settings_path() else {
            return;
        };
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        let _ = fs::write(path, self.to_ini());
    }
}

fn parse_bool(s: &str) -> Option<bool> {
    match s.trim().to_ascii_lowercase().as_str() {
        "true" | "1" | "yes" | "on" => Some(true),
        "false" | "0" | "no" | "off" => Some(false),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ini_roundtrip_and_clamping() {
        let mut cfg = Config {
            display_mode: DisplayMode::Pet,
            position_mode: PositionMode::Custom,
            custom_x: Some(1640),
            custom_y: Some(1010),
            click_through: true,
            theme: ThemeId::Matcha,
            scale: UiScale::Large,
            opacity: 180,
            show_key_bubbles: false,
            show_mouse_clicks: false,
            shortcuts_only: true,
            hide_when_paused: true,
            skin: "my-pet".into(),
            language: Language::En,
            fade_delay_ms: 2500,
        };
        let ini = cfg.to_ini();
        let mut parsed = Config::default();
        parsed.apply_ini(&ini);
        assert_eq!(cfg, parsed);

        cfg.apply_ini("opacity=10\nfade_delay_ms=99999\nskin=../evil\nposition_mode=follow\n");
        assert_eq!(cfg.opacity, 80);
        assert_eq!(cfg.fade_delay_ms, 10_000);
        assert_eq!(cfg.skin, "my-pet");
        assert_eq!(cfg.position_mode, PositionMode::BottomRight);
    }
}
