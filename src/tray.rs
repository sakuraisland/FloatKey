use std::mem::{size_of, zeroed};
use std::ptr::{null, null_mut};

use windows_sys::Win32::Foundation::{HWND, POINT};
use windows_sys::Win32::UI::Shell::{
    Shell_NotifyIconW, NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NIM_MODIFY,
    NOTIFYICONDATAW,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreatePopupMenu, DestroyIcon, DestroyMenu, GetCursorPos, MessageBoxW,
    PostMessageW, SetForegroundWindow, TrackPopupMenu, HICON, HMENU, MB_ICONINFORMATION, MB_OK,
    MF_CHECKED, MF_POPUP, MF_SEPARATOR, MF_STRING, MF_UNCHECKED, TPM_BOTTOMALIGN, TPM_LEFTALIGN,
    TPM_RIGHTBUTTON, WM_APP, WM_NULL,
};

use crate::config::{Config, DisplayMode, Language, PositionMode, ThemeId, UiScale};
use crate::renderer::{create_tray_icon, to_wide};

pub const WM_TRAYICON: u32 = WM_APP + 1;
const TRAY_UID: u32 = 1;

// Menu command IDs
pub const ID_PAUSE: usize = 1001;
pub const ID_TOGGLE_LOCK: usize = 1002;
pub const ID_MODE_PET: usize = 1009;
pub const ID_MODE_KEYCAPS: usize = 1010;
pub const ID_MODE_KEYBOARD: usize = 1011;

pub const ID_POS_BOTTOM_RIGHT: usize = 1020;
pub const ID_POS_BOTTOM_LEFT: usize = 1021;
pub const ID_POS_BOTTOM_CENTER: usize = 1022;
pub const ID_POS_TOP_RIGHT: usize = 1023;
pub const ID_POS_TOP_LEFT: usize = 1024;

pub const ID_THEME_OBSIDIAN: usize = 1030;
pub const ID_THEME_FROST: usize = 1031;
pub const ID_THEME_CYBER: usize = 1032;
pub const ID_THEME_MATCHA: usize = 1033;

pub const ID_SCALE_COMPACT: usize = 1040;
pub const ID_SCALE_MEDIUM: usize = 1041;
pub const ID_SCALE_LARGE: usize = 1042;

pub const ID_OPACITY_100: usize = 1050;
pub const ID_OPACITY_85: usize = 1051;
pub const ID_OPACITY_70: usize = 1052;

pub const ID_TOGGLE_BUBBLES: usize = 1059;
pub const ID_TOGGLE_MOUSE: usize = 1060;
pub const ID_TOGGLE_SHORTCUTS_ONLY: usize = 1061;
pub const ID_TOGGLE_HIDE_PAUSED: usize = 1062;

pub const ID_SKIN_BUILTIN: usize = 1998;
pub const ID_SKIN_OPEN_FOLDER: usize = 1999;
pub const ID_SKIN_CUSTOM_BASE: usize = 2000;

pub const ID_LANG_ZH: usize = 1070;
pub const ID_LANG_EN: usize = 1071;

pub const ID_ABOUT: usize = 1080;
pub const ID_EXIT: usize = 1099;

pub struct TrayIcon {
    hwnd: HWND,
    icon_active: HICON,
    icon_paused: HICON,
}

impl TrayIcon {
    pub fn new(hwnd: HWND, paused: bool, lang: Language) -> Self {
        let icon_active = create_tray_icon(false);
        let icon_paused = create_tray_icon(true);
        let tray = Self {
            hwnd,
            icon_active,
            icon_paused,
        };
        tray.add(paused, lang);
        tray
    }

    fn make_nid(&self, paused: bool, lang: Language) -> NOTIFYICONDATAW {
        let mut nid: NOTIFYICONDATAW = unsafe { zeroed() };
        nid.cbSize = size_of::<NOTIFYICONDATAW>() as u32;
        nid.hWnd = self.hwnd;
        nid.uID = TRAY_UID;
        nid.uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
        nid.uCallbackMessage = WM_TRAYICON;
        nid.hIcon = if paused {
            self.icon_paused
        } else {
            self.icon_active
        };
        let tip = match (lang, paused) {
            (Language::ZhCn, false) => "FloatKey · 奶蛙桌宠（运行中，可拖动）",
            (Language::ZhCn, true) => "FloatKey · 奶蛙已暂停（休眠中）",
            (Language::En, false) => "FloatKey · Milk Frog Pet (Active)",
            (Language::En, true) => "FloatKey · Paused (Sleeping)",
        };
        let wide = to_wide(tip);
        let n = wide.len().min(nid.szTip.len());
        nid.szTip[..n].copy_from_slice(&wide[..n]);
        nid
    }

    fn add(&self, paused: bool, lang: Language) {
        let nid = self.make_nid(paused, lang);
        unsafe {
            Shell_NotifyIconW(NIM_ADD, &nid);
        }
    }

    pub fn update(&self, paused: bool, lang: Language) {
        let nid = self.make_nid(paused, lang);
        unsafe {
            Shell_NotifyIconW(NIM_MODIFY, &nid);
        }
    }

    pub fn show_menu(&self, cfg: &Config, paused: bool, available_skins: &[String]) {
        show_popup_menu(self.hwnd, cfg, paused, available_skins);
    }
}

pub fn show_popup_menu(hwnd: HWND, cfg: &Config, paused: bool, available_skins: &[String]) {
        let zh = cfg.language == Language::ZhCn;
        unsafe {
            let menu = CreatePopupMenu();
            if menu.is_null() {
                return;
            }

            let pause_label = match (zh, paused) {
                (true, false) => "暂停显示 (隐私模式)\tCtrl+Alt+P",
                (true, true) => "恢复显示\tCtrl+Alt+P",
                (false, false) => "Pause (Privacy Mode)\tCtrl+Alt+P",
                (false, true) => "Resume\tCtrl+Alt+P",
            };
            add_item(menu, ID_PAUSE, pause_label, paused);
            add_item(
                menu,
                ID_TOGGLE_LOCK,
                if zh {
                    "锁定位置 (鼠标穿透)\tCtrl+Alt+L"
                } else {
                    "Lock / Click-Through\tCtrl+Alt+L"
                },
                cfg.click_through,
            );
            AppendMenuW(menu, MF_SEPARATOR, 0, null());

            // Display Mode submenu
            let mode_menu = CreatePopupMenu();
            add_item(
                mode_menu,
                ID_MODE_PET,
                if zh {
                    "悬浮桌宠 (默认)"
                } else {
                    "Desktop Pet (Default)"
                },
                cfg.display_mode == DisplayMode::Pet,
            );
            add_item(
                mode_menu,
                ID_MODE_KEYCAPS,
                if zh { "纯按键气泡" } else { "Keycap Stream Only" },
                cfg.display_mode == DisplayMode::Keycaps,
            );
            add_item(
                mode_menu,
                ID_MODE_KEYBOARD,
                if zh { "迷你键盘 (60%)" } else { "Mini Keyboard (60%)" },
                cfg.display_mode == DisplayMode::MiniKeyboard,
            );
            add_submenu(
                menu,
                mode_menu,
                if zh {
                    "显示模式\tCtrl+Alt+M"
                } else {
                    "Display Mode\tCtrl+Alt+M"
                },
            );

            // Pet Skin submenu
            let skin_menu = CreatePopupMenu();
            add_item(
                skin_menu,
                ID_SKIN_BUILTIN,
                if zh {
                    "奶蛙 (内置默认)"
                } else {
                    "Milk Frog (Built-in)"
                },
                cfg.skin.is_empty(),
            );
            for (i, name) in available_skins.iter().take(64).enumerate() {
                add_item(skin_menu, ID_SKIN_CUSTOM_BASE + i, name, cfg.skin == *name);
            }
            AppendMenuW(skin_menu, MF_SEPARATOR, 0, null());
            add_item(
                skin_menu,
                ID_SKIN_OPEN_FOLDER,
                if zh {
                    "打开自定义皮肤目录..."
                } else {
                    "Open Skins Folder..."
                },
                false,
            );
            add_submenu(menu, skin_menu, if zh { "桌宠皮肤" } else { "Pet Skin" });

            // Position quick-snap submenu (dragging anywhere sets Custom automatically)
            let pos_menu = CreatePopupMenu();
            add_item(
                pos_menu,
                ID_POS_BOTTOM_RIGHT,
                if zh { "右下角 (默认)" } else { "Bottom Right (Default)" },
                cfg.position_mode == PositionMode::BottomRight,
            );
            add_item(
                pos_menu,
                ID_POS_BOTTOM_LEFT,
                if zh { "左下角" } else { "Bottom Left" },
                cfg.position_mode == PositionMode::BottomLeft,
            );
            add_item(
                pos_menu,
                ID_POS_BOTTOM_CENTER,
                if zh { "底部居中" } else { "Bottom Center" },
                cfg.position_mode == PositionMode::BottomCenter,
            );
            add_item(
                pos_menu,
                ID_POS_TOP_RIGHT,
                if zh { "右上角" } else { "Top Right" },
                cfg.position_mode == PositionMode::TopRight,
            );
            add_item(
                pos_menu,
                ID_POS_TOP_LEFT,
                if zh { "左上角" } else { "Top Left" },
                cfg.position_mode == PositionMode::TopLeft,
            );
            add_submenu(
                menu,
                pos_menu,
                if zh { "快速停靠位置" } else { "Snap Position" },
            );

            // Theme submenu
            let theme_menu = CreatePopupMenu();
            add_item(
                theme_menu,
                ID_THEME_OBSIDIAN,
                if zh { "曜石暗黑 (Obsidian)" } else { "Obsidian Dark" },
                cfg.theme == ThemeId::Obsidian,
            );
            add_item(
                theme_menu,
                ID_THEME_FROST,
                if zh { "霜白浅色 (Frost)" } else { "Frost Light" },
                cfg.theme == ThemeId::Frost,
            );
            add_item(
                theme_menu,
                ID_THEME_CYBER,
                if zh { "赛博霓虹 (Cyber)" } else { "Cyber Neon" },
                cfg.theme == ThemeId::Cyber,
            );
            add_item(
                theme_menu,
                ID_THEME_MATCHA,
                if zh { "抹茶奶油 (Matcha)" } else { "Matcha Cream" },
                cfg.theme == ThemeId::Matcha,
            );
            add_submenu(menu, theme_menu, if zh { "主题风格" } else { "Theme" });

            // Size submenu
            let scale_menu = CreatePopupMenu();
            add_item(
                scale_menu,
                ID_SCALE_COMPACT,
                if zh { "紧凑 (85%)" } else { "Compact (85%)" },
                cfg.scale == UiScale::Compact,
            );
            add_item(
                scale_menu,
                ID_SCALE_MEDIUM,
                if zh { "标准 (100%)" } else { "Medium (100%)" },
                cfg.scale == UiScale::Medium,
            );
            add_item(
                scale_menu,
                ID_SCALE_LARGE,
                if zh { "偏大 (125%)" } else { "Large (125%)" },
                cfg.scale == UiScale::Large,
            );
            add_submenu(menu, scale_menu, if zh { "尺寸缩放" } else { "Size" });

            // Opacity submenu
            let op_menu = CreatePopupMenu();
            add_item(op_menu, ID_OPACITY_100, "95%", cfg.opacity >= 230);
            add_item(
                op_menu,
                ID_OPACITY_85,
                "80%",
                (190..230).contains(&cfg.opacity),
            );
            add_item(op_menu, ID_OPACITY_70, "65%", cfg.opacity < 190);
            add_submenu(menu, op_menu, if zh { "透明度" } else { "Opacity" });

            AppendMenuW(menu, MF_SEPARATOR, 0, null());
            add_item(
                menu,
                ID_TOGGLE_BUBBLES,
                if zh {
                    "显示上方按键气泡"
                } else {
                    "Show Floating Key Bubbles"
                },
                cfg.show_key_bubbles,
            );
            add_item(
                menu,
                ID_TOGGLE_MOUSE,
                if zh {
                    "显示鼠标点击与滚轮"
                } else {
                    "Show Mouse Clicks & Scroll"
                },
                cfg.show_mouse_clicks,
            );
            add_item(
                menu,
                ID_TOGGLE_SHORTCUTS_ONLY,
                if zh {
                    "仅显示快捷键组合"
                } else {
                    "Shortcuts Only"
                },
                cfg.shortcuts_only,
            );
            add_item(
                menu,
                ID_TOGGLE_HIDE_PAUSED,
                if zh {
                    "暂停时隐藏桌宠"
                } else {
                    "Hide Pet When Paused"
                },
                cfg.hide_when_paused,
            );

            AppendMenuW(menu, MF_SEPARATOR, 0, null());
            let lang_menu = CreatePopupMenu();
            add_item(lang_menu, ID_LANG_ZH, "简体中文", zh);
            add_item(lang_menu, ID_LANG_EN, "English", !zh);
            add_submenu(menu, lang_menu, "Language / 语言");

            add_item(
                menu,
                ID_ABOUT,
                if zh { "关于与隐私说明" } else { "About & Privacy" },
                false,
            );
            add_item(menu, ID_EXIT, if zh { "退出" } else { "Exit" }, false);

            let mut pt: POINT = zeroed();
            GetCursorPos(&mut pt);
            SetForegroundWindow(hwnd);
            TrackPopupMenu(
                menu,
                TPM_LEFTALIGN | TPM_BOTTOMALIGN | TPM_RIGHTBUTTON,
                pt.x,
                pt.y,
                0,
                hwnd,
                null(),
            );
            PostMessageW(hwnd, WM_NULL, 0, 0);
            DestroyMenu(menu);
        }
}

impl Drop for TrayIcon {
    fn drop(&mut self) {
        unsafe {
            let mut nid: NOTIFYICONDATAW = zeroed();
            nid.cbSize = size_of::<NOTIFYICONDATAW>() as u32;
            nid.hWnd = self.hwnd;
            nid.uID = TRAY_UID;
            Shell_NotifyIconW(NIM_DELETE, &nid);
            if !self.icon_active.is_null() {
                DestroyIcon(self.icon_active);
            }
            if !self.icon_paused.is_null() {
                DestroyIcon(self.icon_paused);
            }
        }
    }
}

unsafe fn add_item(menu: HMENU, id: usize, label: &str, checked: bool) {
    let wide = to_wide(label);
    let flags = MF_STRING | if checked { MF_CHECKED } else { MF_UNCHECKED };
    AppendMenuW(menu, flags, id, wide.as_ptr());
}

unsafe fn add_submenu(menu: HMENU, sub: HMENU, label: &str) {
    let wide = to_wide(label);
    AppendMenuW(menu, MF_POPUP, sub as usize, wide.as_ptr());
}

pub fn show_about_dialog(lang: Language) {
    let (title, body) = match lang {
        Language::ZhCn => (
            "关于 FloatKey v0.1.0",
            "FloatKey — 轻量级「奶蛙」键鼠同步悬浮桌宠。\n\n\
             操作方式：\n\
             • 左键按住奶蛙可直接拖动到屏幕任意位置并自动记住\n\
             • 右键点击奶蛙或系统托盘图标打开设置菜单\n\
             • 桌上的迷你键盘与虚拟鼠标会实时同步你的敲击、移动与点击\n\n\
             隐私承诺：\n\
             • 纯本地运行，零网络请求，绝不记录任何按键内容\n\
             • 仅将外观设置保存在 %APPDATA%\\FloatKey\\settings.ini\n\n\
             全局快捷键：\n\
             • Ctrl + Alt + P  暂停 / 恢复（奶蛙休眠）\n\
             • Ctrl + Alt + L  锁定 / 解锁鼠标穿透\n\
             • Ctrl + Alt + M  切换 悬浮桌宠 / 按键气泡 / 迷你键盘\n\n\
             开源协议：MIT License",
        ),
        Language::En => (
            "About FloatKey v0.1.0",
            "FloatKey — A lightweight Milk Frog keyboard & mouse synced desktop pet.\n\n\
             Controls:\n\
             • Left-drag the pet anywhere on screen (position is remembered)\n\
             • Right-click the pet or tray icon to open settings\n\
             • The desk keyboard and virtual mouse mirror your typing, movement, and clicks\n\n\
             Privacy Guarantee:\n\
             • 100% offline with zero network requests; no keystrokes are ever saved\n\
             • Only preferences are stored in %APPDATA%\\FloatKey\\settings.ini\n\n\
             Global Shortcuts:\n\
             • Ctrl + Alt + P  Pause / Resume (Pet Sleeps)\n\
             • Ctrl + Alt + L  Toggle Lock / Click-Through\n\
             • Ctrl + Alt + M  Cycle Desktop Pet / Keycap Stream / Mini Keyboard\n\n\
             License: MIT",
        ),
    };
    let t = to_wide(title);
    let b = to_wide(body);
    unsafe {
        MessageBoxW(null_mut(), b.as_ptr(), t.as_ptr(), MB_OK | MB_ICONINFORMATION);
    }
}
