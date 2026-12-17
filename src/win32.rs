use std::cell::RefCell;
use std::mem::{size_of, zeroed};
use std::ptr::{null, null_mut};
use std::sync::atomic::{AtomicIsize, Ordering};
use std::time::Instant;

use windows_sys::Win32::Foundation::{
    CloseHandle, GetLastError, ERROR_ALREADY_EXISTS, HWND, LPARAM, LRESULT, POINT, SIZE, WPARAM,
};
use windows_sys::Win32::Graphics::Gdi::{
    GetMonitorInfoW, MonitorFromPoint, AC_SRC_ALPHA, AC_SRC_OVER, BLENDFUNCTION, MONITORINFO,
    MONITOR_DEFAULTTONEAREST,
};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Threading::CreateMutexW;
use windows_sys::Win32::UI::HiDpi::{
    GetDpiForMonitor, SetProcessDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,
    MDT_EFFECTIVE_DPI,
};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, GetCapture, GetKeyState, RegisterHotKey, ReleaseCapture, SetCapture,
    UnregisterHotKey, MOD_ALT, MOD_CONTROL, MOD_NOREPEAT,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GetCursorPos,
    GetMessageW, GetSystemMetrics, GetWindowLongPtrW, KillTimer, LoadCursorW, PostMessageW,
    PostQuitMessage, RegisterClassExW, RegisterWindowMessageW, SetCursor, SetTimer,
    SetWindowLongPtrW, SetWindowPos, SetWindowsHookExW, ShowWindow, TranslateMessage,
    UnhookWindowsHookEx, UpdateLayeredWindow, WindowFromPoint, GWL_EXSTYLE, HHOOK, HWND_TOPMOST, IDC_HAND,
    KBDLLHOOKSTRUCT, MA_NOACTIVATE, MSG, MSLLHOOKSTRUCT, SM_CXVIRTUALSCREEN, SM_CYVIRTUALSCREEN,
    SM_XVIRTUALSCREEN, SM_YVIRTUALSCREEN, SWP_FRAMECHANGED, SWP_NOACTIVATE, SWP_NOMOVE,
    SWP_NOOWNERZORDER, SWP_NOSIZE, SW_HIDE, SW_SHOWNOACTIVATE, ULW_ALPHA, WH_KEYBOARD_LL,
    WH_MOUSE_LL, WM_APP, WM_CAPTURECHANGED, WM_COMMAND, WM_DESTROY, WM_HOTKEY, WM_KEYDOWN,
    WM_KEYUP, WM_LBUTTONDBLCLK, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MBUTTONDOWN, WM_MBUTTONUP,
    WM_MOUSEACTIVATE, WM_MOUSEMOVE, WM_MOUSEWHEEL, WM_RBUTTONDOWN, WM_RBUTTONUP, WM_SETCURSOR,
    WM_SYSKEYDOWN, WM_SYSKEYUP, WM_TIMER, WNDCLASSEXW, WS_EX_LAYERED, WS_EX_NOACTIVATE,
    WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_EX_TRANSPARENT, WS_POPUP,
};

use crate::config::{Config, DisplayMode, Language, PositionMode, ThemeId, UiScale};
use crate::renderer::{to_wide, GdiPlusToken, Renderer};
use crate::skins::{list_available_skins, open_skins_folder};
use crate::state::{OverlayState, Rect};
use crate::tray::{
    show_about_dialog, show_popup_menu, TrayIcon, ID_ABOUT, ID_EXIT, ID_LANG_EN, ID_LANG_ZH,
    ID_MODE_KEYBOARD, ID_MODE_KEYCAPS, ID_MODE_PET, ID_OPACITY_100, ID_OPACITY_70, ID_OPACITY_85,
    ID_PAUSE, ID_POS_BOTTOM_CENTER, ID_POS_BOTTOM_LEFT, ID_POS_BOTTOM_RIGHT, ID_POS_TOP_LEFT,
    ID_POS_TOP_RIGHT, ID_SCALE_COMPACT, ID_SCALE_LARGE, ID_SCALE_MEDIUM, ID_SKIN_BUILTIN,
    ID_SKIN_CUSTOM_BASE, ID_SKIN_OPEN_FOLDER, ID_THEME_CYBER, ID_THEME_FROST, ID_THEME_MATCHA,
    ID_THEME_OBSIDIAN, ID_TOGGLE_BUBBLES, ID_TOGGLE_HIDE_PAUSED, ID_TOGGLE_LOCK, ID_TOGGLE_MOUSE,
    ID_TOGGLE_SHORTCUTS_ONLY, WM_TRAYICON,
};

const TIMER_ID: usize = 1;
const FRAME_MS_ACTIVE: u32 = 16;
const FRAME_MS_IDLE_PET: u32 = 33;

const WM_APP_KEY_DOWN: u32 = WM_APP + 10;
const WM_APP_KEY_UP: u32 = WM_APP + 11;
const WM_APP_MOUSE_BTN: u32 = WM_APP + 12;
const WM_APP_MOUSE_WHEEL: u32 = WM_APP + 13;

const HOTKEY_PAUSE: i32 = 1;
const HOTKEY_MODE: i32 = 2;
const HOTKEY_LOCK: i32 = 3;

static HOST_HWND: AtomicIsize = AtomicIsize::new(0);
static TASKBAR_CREATED_MSG: AtomicIsize = AtomicIsize::new(0);

struct DragState {
    start_cursor_x: i32,
    start_cursor_y: i32,
    start_win_x: i32,
    start_win_y: i32,
}

struct App {
    host_hwnd: HWND,
    overlay_hwnd: HWND,
    state: OverlayState,
    renderer: Renderer,
    tray: TrayIcon,
    timer_ms: u32,
    overlay_shown: bool,
    last_tick: Instant,
    last_w: i32,
    last_h: i32,
    last_anchor_x: i32,
    last_anchor_y: i32,
    last_x: i32,
    last_y: i32,
    last_dpi: f32,
    drag: Option<DragState>,
    menu_skins: Vec<String>,
}

thread_local! {
    static APP: RefCell<Option<App>> = const { RefCell::new(None) };
}

impl App {
    fn set_timer_interval(&mut self, ms: u32) {
        if self.timer_ms != ms {
            unsafe {
                if ms == 0 {
                    KillTimer(self.host_hwnd, TIMER_ID);
                } else {
                    SetTimer(self.host_hwnd, TIMER_ID, ms, None);
                }
            }
            if self.timer_ms == 0 && ms > 0 {
                self.last_tick = Instant::now();
            }
            self.timer_ms = ms;
        }
    }

    fn start_timer(&mut self) {
        let desired = if self.state.wants_high_fps() || self.drag.is_some() {
            FRAME_MS_ACTIVE
        } else {
            FRAME_MS_IDLE_PET
        };
        self.set_timer_interval(desired);
    }

    fn stop_timer(&mut self) {
        self.set_timer_interval(0);
    }

    fn apply_click_through(&self) {
        unsafe {
            let ex = GetWindowLongPtrW(self.overlay_hwnd, GWL_EXSTYLE);
            let flag = WS_EX_TRANSPARENT as isize;
            let new_ex = if self.state.config.click_through {
                ex | flag
            } else {
                ex & !flag
            };
            if new_ex != ex {
                SetWindowLongPtrW(self.overlay_hwnd, GWL_EXSTYLE, new_ex);
                SetWindowPos(
                    self.overlay_hwnd,
                    HWND_TOPMOST,
                    0,
                    0,
                    0,
                    0,
                    SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_NOOWNERZORDER | SWP_FRAMECHANGED,
                );
            }
        }
    }

    fn on_tick(&mut self) {
        let now = Instant::now();
        let dt_ms = (now - self.last_tick).as_secs_f32() * 1000.0;
        self.last_tick = now;

        // Mirror real mouse position onto the Milk Frog's virtual mousepad (window stays stationary!)
        let (cx, cy) = query_cursor_pos();
        let vscreen = query_virtual_screen();
        let nx = ((cx - vscreen.left) as f32 / vscreen.width().max(1) as f32) * 2.0 - 1.0;
        let ny = ((cy - vscreen.top) as f32 / vscreen.height().max(1) as f32) * 2.0 - 1.0;
        if self.state.pet.set_mouse_normalized(nx, ny) && self.state.config.display_mode == DisplayMode::Pet {
            self.state.dirty = true;
        }

        // Determine monitor/DPI where the stationary floating window resides
        let (ref_x, ref_y) = match (self.state.config.position_mode, self.state.config.custom_x, self.state.config.custom_y) {
            (PositionMode::Custom, Some(x), Some(y)) => (x, y),
            _ if self.overlay_shown => (self.last_x + self.last_w / 2, self.last_y + self.last_h / 2),
            _ => (0, 0),
        };
        let (work_area, dpi_scale) = query_monitor_at(ref_x, ref_y);
        if (dpi_scale - self.last_dpi).abs() > 0.01 {
            self.last_dpi = dpi_scale;
            self.state.dirty = true;
        }

        let need_redraw = self.state.tick(dt_ms);

        if !self.state.is_visible() {
            if self.overlay_shown {
                unsafe {
                    ShowWindow(self.overlay_hwnd, SW_HIDE);
                }
                self.overlay_shown = false;
            }
            self.stop_timer();
            return;
        }

        let mut size_changed = false;
        if need_redraw || !self.overlay_shown || self.renderer.surface.is_none() {
            let layout = self.renderer.render(&self.state, dpi_scale);
            size_changed = layout.width != self.last_w || layout.height != self.last_h;
            self.last_w = layout.width;
            self.last_h = layout.height;
            self.last_anchor_x = layout.anchor_x;
            self.last_anchor_y = layout.anchor_y;
        }

        let (tx, ty) = if self.drag.is_some() {
            (self.last_x, self.last_y)
        } else {
            self.state.compute_window_pos(
                self.last_w,
                self.last_h,
                self.last_anchor_x,
                self.last_anchor_y,
                work_area,
                dpi_scale,
            )
        };
        let pos_changed = tx != self.last_x || ty != self.last_y;

        if need_redraw || size_changed || !self.overlay_shown {
            self.present_layered(tx, ty);
            self.last_x = tx;
            self.last_y = ty;
            if !self.overlay_shown {
                unsafe {
                    ShowWindow(self.overlay_hwnd, SW_SHOWNOACTIVATE);
                }
                self.overlay_shown = true;
            }
        } else if pos_changed {
            unsafe {
                SetWindowPos(
                    self.overlay_hwnd,
                    HWND_TOPMOST,
                    tx,
                    ty,
                    0,
                    0,
                    SWP_NOSIZE | SWP_NOACTIVATE | SWP_NOOWNERZORDER,
                );
            }
            self.last_x = tx;
            self.last_y = ty;
        }

        self.start_timer();
    }

    fn present_layered(&self, x: i32, y: i32) {
        let Some(surf) = &self.renderer.surface else {
            return;
        };
        let pt_dst = POINT { x, y };
        let pt_src = POINT { x: 0, y: 0 };
        let size = SIZE {
            cx: surf.width,
            cy: surf.height,
        };
        let blend = BLENDFUNCTION {
            BlendOp: AC_SRC_OVER as u8,
            BlendFlags: 0,
            SourceConstantAlpha: self.state.config.opacity,
            AlphaFormat: AC_SRC_ALPHA as u8,
        };
        unsafe {
            UpdateLayeredWindow(
                self.overlay_hwnd,
                null_mut(),
                &pt_dst,
                &size,
                surf.hdc,
                &pt_src,
                0,
                &blend,
                ULW_ALPHA,
            );
            SetWindowPos(
                self.overlay_hwnd,
                HWND_TOPMOST,
                x,
                y,
                0,
                0,
                SWP_NOSIZE | SWP_NOACTIVATE | SWP_NOOWNERZORDER,
            );
        }
    }

    fn show_mode_banner(&mut self) {
        let zh = self.state.config.language == Language::ZhCn;
        let msg = match (zh, self.state.config.display_mode) {
            (true, DisplayMode::Pet) => "模式：奶蛙悬浮桌宠",
            (true, DisplayMode::Keycaps) => "模式：纯按键气泡",
            (true, DisplayMode::MiniKeyboard) => "模式：迷你键盘",
            (false, DisplayMode::Pet) => "Mode: Milk Frog Pet",
            (false, DisplayMode::Keycaps) => "Mode: Keycap Stream",
            (false, DisplayMode::MiniKeyboard) => "Mode: Mini Keyboard",
        };
        self.state.show_banner(msg, 1000.0);
    }

    fn show_lock_banner(&mut self) {
        let zh = self.state.config.language == Language::ZhCn;
        let msg = match (zh, self.state.config.click_through) {
            (true, true) => "已锁定 · 鼠标穿透 (Ctrl+Alt+L 解锁)",
            (true, false) => "已解锁 · 可直接拖动奶蛙",
            (false, true) => "Locked · Click-Through (Ctrl+Alt+L)",
            (false, false) => "Unlocked · Drag to Move",
        };
        self.state.show_banner(msg, 1200.0);
    }

    fn show_theme_banner(&mut self) {
        let zh = self.state.config.language == Language::ZhCn;
        let name = match (zh, self.state.config.theme) {
            (true, ThemeId::Obsidian) => "主题：曜石暗黑",
            (true, ThemeId::Frost) => "主题：霜白浅色",
            (true, ThemeId::Cyber) => "主题：赛博霓虹",
            (true, ThemeId::Matcha) => "主题：抹茶奶油",
            (false, ThemeId::Obsidian) => "Theme: Obsidian Dark",
            (false, ThemeId::Frost) => "Theme: Frost Light",
            (false, ThemeId::Cyber) => "Theme: Cyber Neon",
            (false, ThemeId::Matcha) => "Theme: Matcha Cream",
        };
        self.state.show_banner(name, 1000.0);
    }

    fn handle_command(&mut self, id: usize) {
        let mut save = false;
        match id {
            ID_PAUSE => {
                self.state.toggle_paused();
                self.tray.update(self.state.paused, self.state.config.language);
            }
            ID_TOGGLE_LOCK => {
                self.state.config.click_through = !self.state.config.click_through;
                self.apply_click_through();
                self.show_lock_banner();
                save = true;
            }
            ID_MODE_PET => {
                self.state.config.display_mode = DisplayMode::Pet;
                self.state.dirty = true;
                self.show_mode_banner();
                save = true;
            }
            ID_MODE_KEYCAPS => {
                self.state.config.display_mode = DisplayMode::Keycaps;
                self.state.dirty = true;
                self.show_mode_banner();
                save = true;
            }
            ID_MODE_KEYBOARD => {
                self.state.config.display_mode = DisplayMode::MiniKeyboard;
                self.state.dirty = true;
                self.state.banner_text = None;
                save = true;
            }
            ID_POS_BOTTOM_RIGHT => {
                self.state.config.position_mode = PositionMode::BottomRight;
                self.state.dirty = true;
                save = true;
            }
            ID_POS_BOTTOM_LEFT => {
                self.state.config.position_mode = PositionMode::BottomLeft;
                self.state.dirty = true;
                save = true;
            }
            ID_POS_BOTTOM_CENTER => {
                self.state.config.position_mode = PositionMode::BottomCenter;
                self.state.dirty = true;
                save = true;
            }
            ID_POS_TOP_RIGHT => {
                self.state.config.position_mode = PositionMode::TopRight;
                self.state.dirty = true;
                save = true;
            }
            ID_POS_TOP_LEFT => {
                self.state.config.position_mode = PositionMode::TopLeft;
                self.state.dirty = true;
                save = true;
            }
            ID_THEME_OBSIDIAN => {
                self.state.config.theme = ThemeId::Obsidian;
                self.state.dirty = true;
                self.show_theme_banner();
                save = true;
            }
            ID_THEME_FROST => {
                self.state.config.theme = ThemeId::Frost;
                self.state.dirty = true;
                self.show_theme_banner();
                save = true;
            }
            ID_THEME_CYBER => {
                self.state.config.theme = ThemeId::Cyber;
                self.state.dirty = true;
                self.show_theme_banner();
                save = true;
            }
            ID_THEME_MATCHA => {
                self.state.config.theme = ThemeId::Matcha;
                self.state.dirty = true;
                self.show_theme_banner();
                save = true;
            }
            ID_SCALE_COMPACT => {
                self.state.config.scale = UiScale::Compact;
                self.state.dirty = true;
                save = true;
            }
            ID_SCALE_MEDIUM => {
                self.state.config.scale = UiScale::Medium;
                self.state.dirty = true;
                save = true;
            }
            ID_SCALE_LARGE => {
                self.state.config.scale = UiScale::Large;
                self.state.dirty = true;
                save = true;
            }
            ID_OPACITY_100 => {
                self.state.config.opacity = 252;
                self.state.dirty = true;
                save = true;
            }
            ID_OPACITY_85 => {
                self.state.config.opacity = 212;
                self.state.dirty = true;
                save = true;
            }
            ID_OPACITY_70 => {
                self.state.config.opacity = 172;
                self.state.dirty = true;
                save = true;
            }
            ID_SKIN_BUILTIN => {
                self.state.config.skin.clear();
                self.renderer.skins.invalidate();
                self.state.dirty = true;
                let msg = if self.state.config.language == Language::ZhCn {
                    "皮肤：奶蛙"
                } else {
                    "Skin: Milk Frog"
                };
                self.state.show_banner(msg, 1000.0);
                save = true;
            }
            ID_SKIN_OPEN_FOLDER => {
                open_skins_folder();
            }
            id if id >= ID_SKIN_CUSTOM_BASE => {
                let idx = id - ID_SKIN_CUSTOM_BASE;
                if let Some(name) = self.menu_skins.get(idx).cloned() {
                    self.state.config.skin = name.clone();
                    self.renderer.skins.invalidate();
                    self.state.config.display_mode = DisplayMode::Pet;
                    self.state.dirty = true;
                    let msg = if self.state.config.language == Language::ZhCn {
                        format!("皮肤：{name}")
                    } else {
                        format!("Skin: {name}")
                    };
                    self.state.show_banner(msg, 1100.0);
                    save = true;
                }
            }
            ID_TOGGLE_BUBBLES => {
                self.state.config.show_key_bubbles = !self.state.config.show_key_bubbles;
                if !self.state.config.show_key_bubbles {
                    self.state.clear_tokens();
                }
                self.state.dirty = true;
                save = true;
            }
            ID_TOGGLE_MOUSE => {
                self.state.config.show_mouse_clicks = !self.state.config.show_mouse_clicks;
                save = true;
            }
            ID_TOGGLE_HIDE_PAUSED => {
                self.state.config.hide_when_paused = !self.state.config.hide_when_paused;
                self.state.dirty = true;
                save = true;
            }
            ID_TOGGLE_SHORTCUTS_ONLY => {
                self.state.config.shortcuts_only = !self.state.config.shortcuts_only;
                if self.state.config.shortcuts_only {
                    self.state.clear_tokens();
                }
                save = true;
            }
            ID_LANG_ZH => {
                self.state.config.language = Language::ZhCn;
                self.tray.update(self.state.paused, Language::ZhCn);
                save = true;
            }
            ID_LANG_EN => {
                self.state.config.language = Language::En;
                self.tray.update(self.state.paused, Language::En);
                save = true;
            }
            ID_EXIT => unsafe {
                PostQuitMessage(0);
            },
            _ => {}
        }
        if save {
            self.state.config.save();
        }
        self.start_timer();
    }
}

pub fn run() -> Result<(), String> {
    unsafe {
        SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);

        let mutex_name = to_wide("Local\\FloatKey_SingleInstance_Mutex");
        let mutex = CreateMutexW(null(), 0, mutex_name.as_ptr());
        if !mutex.is_null() && GetLastError() == ERROR_ALREADY_EXISTS {
            CloseHandle(mutex);
            return Ok(());
        }

        let _gdip = GdiPlusToken::init().map_err(|st| format!("GdiplusStartup failed: {st}"))?;
        let renderer = Renderer::new().ok_or_else(|| "Failed to initialize renderer".to_string())?;
        let hinstance = GetModuleHandleW(null());

        let taskbar_msg = RegisterWindowMessageW(to_wide("TaskbarCreated").as_ptr());
        TASKBAR_CREATED_MSG.store(taskbar_msg as isize, Ordering::Relaxed);

        let host_class = to_wide("FloatKeyHostWindow");
        let host_wc = WNDCLASSEXW {
            cbSize: size_of::<WNDCLASSEXW>() as u32,
            lpfnWndProc: Some(host_wnd_proc),
            hInstance: hinstance,
            lpszClassName: host_class.as_ptr(),
            ..zeroed()
        };
        RegisterClassExW(&host_wc);

        let overlay_class = to_wide("FloatKeyOverlayWindow");
        let overlay_wc = WNDCLASSEXW {
            cbSize: size_of::<WNDCLASSEXW>() as u32,
            lpfnWndProc: Some(overlay_wnd_proc),
            hInstance: hinstance,
            hCursor: LoadCursorW(null_mut(), IDC_HAND),
            lpszClassName: overlay_class.as_ptr(),
            ..zeroed()
        };
        RegisterClassExW(&overlay_wc);

        let host_hwnd = CreateWindowExW(
            WS_EX_TOOLWINDOW,
            host_class.as_ptr(),
            to_wide("FloatKey").as_ptr(),
            WS_POPUP,
            0,
            0,
            0,
            0,
            null_mut(),
            null_mut(),
            hinstance,
            null(),
        );
        if host_hwnd.is_null() {
            if !mutex.is_null() {
                CloseHandle(mutex);
            }
            return Err("Failed to create host window".into());
        }

        let config = Config::load();
        let mut ex_style = WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW;
        if config.click_through {
            ex_style |= WS_EX_TRANSPARENT;
        }

        let overlay_hwnd = CreateWindowExW(
            ex_style,
            overlay_class.as_ptr(),
            to_wide("FloatKey Overlay").as_ptr(),
            WS_POPUP,
            0,
            0,
            2,
            2,
            null_mut(),
            null_mut(),
            hinstance,
            null(),
        );
        if overlay_hwnd.is_null() {
            DestroyWindow(host_hwnd);
            if !mutex.is_null() {
                CloseHandle(mutex);
            }
            return Err("Failed to create overlay window".into());
        }

        HOST_HWND.store(host_hwnd as isize, Ordering::Release);

        let tray = TrayIcon::new(host_hwnd, false, config.language);
        let mut state = OverlayState::new(config);
        let (rx, ry) = match (state.config.custom_x, state.config.custom_y) {
            (Some(x), Some(y)) if state.config.position_mode == PositionMode::Custom => (x, y),
            _ => (0, 0),
        };
        let (_, dpi_scale) = query_monitor_at(rx, ry);
        state.show_welcome();

        APP.with(|cell| {
            let mut app = App {
                host_hwnd,
                overlay_hwnd,
                state,
                renderer,
                tray,
                timer_ms: 0,
                overlay_shown: false,
                last_tick: Instant::now(),
                last_w: 0,
                last_h: 0,
                last_anchor_x: 0,
                last_anchor_y: 0,
                last_x: i32::MIN,
                last_y: i32::MIN,
                last_dpi: dpi_scale,
                drag: None,
                menu_skins: Vec::new(),
            };
            app.start_timer();
            app.on_tick();
            *cell.borrow_mut() = Some(app);
        });

        let mods = MOD_CONTROL | MOD_ALT | MOD_NOREPEAT;
        RegisterHotKey(host_hwnd, HOTKEY_PAUSE, mods, 0x50); // Ctrl+Alt+P
        RegisterHotKey(host_hwnd, HOTKEY_MODE, mods, 0x4D); // Ctrl+Alt+M
        RegisterHotKey(host_hwnd, HOTKEY_LOCK, mods, 0x4C); // Ctrl+Alt+L

        let kb_hook: HHOOK = SetWindowsHookExW(WH_KEYBOARD_LL, Some(keyboard_proc), hinstance, 0);
        let ms_hook: HHOOK = SetWindowsHookExW(WH_MOUSE_LL, Some(mouse_proc), hinstance, 0);

        let mut msg: MSG = zeroed();
        while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }

        if !kb_hook.is_null() {
            UnhookWindowsHookEx(kb_hook);
        }
        if !ms_hook.is_null() {
            UnhookWindowsHookEx(ms_hook);
        }
        UnregisterHotKey(host_hwnd, HOTKEY_PAUSE);
        UnregisterHotKey(host_hwnd, HOTKEY_MODE);
        UnregisterHotKey(host_hwnd, HOTKEY_LOCK);

        HOST_HWND.store(0, Ordering::Release);
        APP.with(|cell| {
            *cell.borrow_mut() = None;
        });
        DestroyWindow(overlay_hwnd);
        DestroyWindow(host_hwnd);
        if !mutex.is_null() {
            CloseHandle(mutex);
        }
        Ok(())
    }
}

unsafe fn open_context_menu() {
    let host = HOST_HWND.load(Ordering::Acquire) as HWND;
    if host.is_null() {
        return;
    }
    let skins = list_available_skins();
    let snapshot = APP.with(|cell| {
        cell.try_borrow_mut().ok().and_then(|mut g| {
            g.as_mut().map(|a| {
                a.menu_skins = skins.clone();
                (a.state.config.clone(), a.state.paused)
            })
        })
    });
    if let Some((cfg, paused)) = snapshot {
        show_popup_menu(host, &cfg, paused, &skins);
    }
}

unsafe extern "system" fn overlay_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_MOUSEACTIVATE => MA_NOACTIVATE as LRESULT,
        WM_SETCURSOR => {
            SetCursor(LoadCursorW(null_mut(), IDC_HAND));
            1
        }
        WM_LBUTTONDOWN => {
            let (cx, cy) = query_cursor_pos();
            APP.with(|cell| {
                if let Ok(mut guard) = cell.try_borrow_mut() {
                    if let Some(app) = guard.as_mut() {
                        if !app.state.config.click_through {
                            SetCapture(hwnd);
                            app.drag = Some(DragState {
                                start_cursor_x: cx,
                                start_cursor_y: cy,
                                start_win_x: app.last_x,
                                start_win_y: app.last_y,
                            });
                            app.state.dragging = true;
                            app.start_timer();
                        }
                    }
                }
            });
            0
        }
        WM_MOUSEMOVE => {
            if GetCapture() == hwnd {
                let (cx, cy) = query_cursor_pos();
                APP.with(|cell| {
                    if let Ok(mut guard) = cell.try_borrow_mut() {
                        if let Some(app) = guard.as_mut() {
                            if let Some(d) = &app.drag {
                                let nx = d.start_win_x + (cx - d.start_cursor_x);
                                let ny = d.start_win_y + (cy - d.start_cursor_y);
                                app.last_x = nx;
                                app.last_y = ny;
                                SetWindowPos(
                                    hwnd,
                                    HWND_TOPMOST,
                                    nx,
                                    ny,
                                    0,
                                    0,
                                    SWP_NOSIZE | SWP_NOACTIVATE | SWP_NOOWNERZORDER,
                                );
                            }
                        }
                    }
                });
            }
            0
        }
        WM_LBUTTONUP | WM_CAPTURECHANGED => {
            let mut should_release = false;
            APP.with(|cell| {
                if let Ok(mut guard) = cell.try_borrow_mut() {
                    if let Some(app) = guard.as_mut() {
                        if app.drag.take().is_some() {
                            should_release = msg == WM_LBUTTONUP;
                            app.state.dragging = false;
                            // Persist bottom-center desk anchor so bubbles above stay aligned
                            app.state.config.position_mode = PositionMode::Custom;
                            app.state.config.custom_x = Some(app.last_x + app.last_anchor_x);
                            app.state.config.custom_y = Some(app.last_y + app.last_anchor_y);
                            app.state.config.save();
                        }
                    }
                }
            });
            if should_release {
                ReleaseCapture();
            }
            0
        }
        WM_RBUTTONUP => {
            open_context_menu();
            0
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

unsafe extern "system" fn keyboard_proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code >= 0 {
        let host = HOST_HWND.load(Ordering::Acquire) as HWND;
        if !host.is_null() {
            let kb = &*(lparam as *const KBDLLHOOKSTRUCT);
            let msg = wparam as u32;
            if msg == WM_KEYDOWN || msg == WM_SYSKEYDOWN {
                PostMessageW(host, WM_APP_KEY_DOWN, kb.vkCode as usize, 0);
            } else if msg == WM_KEYUP || msg == WM_SYSKEYUP {
                PostMessageW(host, WM_APP_KEY_UP, kb.vkCode as usize, 0);
            }
        }
    }
    CallNextHookEx(null_mut(), code, wparam, lparam)
}

unsafe extern "system" fn mouse_proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code >= 0 {
        let host = HOST_HWND.load(Ordering::Acquire) as HWND;
        if !host.is_null() {
            match wparam as u32 {
                WM_LBUTTONDOWN => {
                    PostMessageW(host, WM_APP_MOUSE_BTN, 0, 1);
                }
                WM_LBUTTONUP => {
                    PostMessageW(host, WM_APP_MOUSE_BTN, 0, 0);
                }
                WM_RBUTTONDOWN => {
                    PostMessageW(host, WM_APP_MOUSE_BTN, 1, 1);
                }
                WM_RBUTTONUP => {
                    PostMessageW(host, WM_APP_MOUSE_BTN, 1, 0);
                }
                WM_MBUTTONDOWN => {
                    PostMessageW(host, WM_APP_MOUSE_BTN, 2, 1);
                }
                WM_MBUTTONUP => {
                    PostMessageW(host, WM_APP_MOUSE_BTN, 2, 0);
                }
                WM_MOUSEWHEEL => {
                    let ms = &*(lparam as *const MSLLHOOKSTRUCT);
                    let delta = ((ms.mouseData >> 16) & 0xFFFF) as i16;
                    if delta != 0 {
                        PostMessageW(host, WM_APP_MOUSE_WHEEL, if delta > 0 { 1 } else { 0 }, 0);
                    }
                }
                _ => {}
            }
        }
    }
    CallNextHookEx(null_mut(), code, wparam, lparam)
}

unsafe extern "system" fn host_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    let taskbar_msg = TASKBAR_CREATED_MSG.load(Ordering::Relaxed) as u32;
    if taskbar_msg != 0 && msg == taskbar_msg {
        APP.with(|cell| {
            if let Ok(mut guard) = cell.try_borrow_mut() {
                if let Some(app) = guard.as_mut() {
                    app.tray = TrayIcon::new(
                        app.host_hwnd,
                        app.state.paused,
                        app.state.config.language,
                    );
                }
            }
        });
        return 0;
    }

    match msg {
        WM_TIMER if wparam == TIMER_ID => {
            APP.with(|cell| {
                if let Ok(mut guard) = cell.try_borrow_mut() {
                    if let Some(app) = guard.as_mut() {
                        app.on_tick();
                    }
                }
            });
            0
        }
        WM_APP_KEY_DOWN => {
            let vk = wparam as u32;
            let ctrl = key_is_down(0x11);
            let shift = key_is_down(0x10);
            let alt = key_is_down(0x12);
            let win = key_is_down(0x5B) || key_is_down(0x5C);
            let caps = (GetKeyState(0x14) & 1) != 0;
            APP.with(|cell| {
                if let Ok(mut guard) = cell.try_borrow_mut() {
                    if let Some(app) = guard.as_mut() {
                        app.state.sync_modifiers(ctrl, shift, alt, win);
                        app.state.on_key_down(vk, caps);
                        if app.state.is_visible() {
                            app.start_timer();
                        }
                    }
                }
            });
            0
        }
        WM_APP_KEY_UP => {
            let vk = wparam as u32;
            APP.with(|cell| {
                if let Ok(mut guard) = cell.try_borrow_mut() {
                    if let Some(app) = guard.as_mut() {
                        app.state.on_key_up(vk);
                        if app.state.is_visible() {
                            app.start_timer();
                        }
                    }
                }
            });
            0
        }
        WM_APP_MOUSE_BTN => {
            let button = wparam as u8;
            let down = lparam != 0;
            let mut pt: POINT = zeroed();
            GetCursorPos(&mut pt);
            let hit = WindowFromPoint(pt);
            APP.with(|cell| {
                if let Ok(mut guard) = cell.try_borrow_mut() {
                    if let Some(app) = guard.as_mut() {
                        if down && hit == app.overlay_hwnd {
                            // User clicked the pet window itself to drag or open its menu
                            return;
                        }
                        app.state.on_mouse_button(button, down);
                        if app.state.is_visible() {
                            app.start_timer();
                        }
                    }
                }
            });
            0
        }
        WM_APP_MOUSE_WHEEL => {
            let up = wparam != 0;
            APP.with(|cell| {
                if let Ok(mut guard) = cell.try_borrow_mut() {
                    if let Some(app) = guard.as_mut() {
                        app.state.on_mouse_wheel(up);
                        if app.state.is_visible() {
                            app.start_timer();
                        }
                    }
                }
            });
            0
        }
        WM_HOTKEY => {
            APP.with(|cell| {
                if let Ok(mut guard) = cell.try_borrow_mut() {
                    if let Some(app) = guard.as_mut() {
                        match wparam as i32 {
                            HOTKEY_PAUSE => {
                                app.state.toggle_paused();
                                app.tray.update(app.state.paused, app.state.config.language);
                            }
                            HOTKEY_MODE => {
                                app.state.config.display_mode =
                                    app.state.config.display_mode.toggle();
                                app.state.config.save();
                                app.state.dirty = true;
                                app.show_mode_banner();
                            }
                            HOTKEY_LOCK => {
                                app.state.config.click_through = !app.state.config.click_through;
                                app.state.config.save();
                                app.apply_click_through();
                                app.show_lock_banner();
                            }
                            _ => {}
                        }
                        app.start_timer();
                    }
                }
            });
            0
        }
        WM_TRAYICON => {
            let ev = (lparam as u32) & 0xFFFF;
            if ev == WM_LBUTTONDBLCLK {
                APP.with(|cell| {
                    if let Ok(mut guard) = cell.try_borrow_mut() {
                        if let Some(app) = guard.as_mut() {
                            app.state.toggle_paused();
                            app.tray.update(app.state.paused, app.state.config.language);
                            app.start_timer();
                        }
                    }
                });
            } else if ev == WM_RBUTTONUP || ev == WM_LBUTTONUP {
                open_context_menu();
            }
            0
        }
        WM_COMMAND => {
            let id = wparam & 0xFFFF;
            if id == ID_ABOUT {
                let lang = APP.with(|cell| {
                    cell.try_borrow()
                        .ok()
                        .and_then(|g| g.as_ref().map(|a| a.state.config.language))
                        .unwrap_or(Language::En)
                });
                show_about_dialog(lang);
            } else {
                APP.with(|cell| {
                    if let Ok(mut guard) = cell.try_borrow_mut() {
                        if let Some(app) = guard.as_mut() {
                            app.handle_command(id);
                        }
                    }
                });
            }
            0
        }
        WM_DESTROY => {
            PostQuitMessage(0);
            0
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

unsafe fn key_is_down(vk: i32) -> bool {
    (GetAsyncKeyState(vk) as u16 & 0x8000) != 0
}

fn query_cursor_pos() -> (i32, i32) {
    unsafe {
        let mut pt: POINT = zeroed();
        GetCursorPos(&mut pt);
        (pt.x, pt.y)
    }
}

fn query_virtual_screen() -> Rect {
    unsafe {
        let left = GetSystemMetrics(SM_XVIRTUALSCREEN);
        let top = GetSystemMetrics(SM_YVIRTUALSCREEN);
        let w = GetSystemMetrics(SM_CXVIRTUALSCREEN).max(1);
        let h = GetSystemMetrics(SM_CYVIRTUALSCREEN).max(1);
        Rect {
            left,
            top,
            right: left + w,
            bottom: top + h,
        }
    }
}

fn query_monitor_at(x: i32, y: i32) -> (Rect, f32) {
    unsafe {
        let hmon = MonitorFromPoint(POINT { x, y }, MONITOR_DEFAULTTONEAREST);
        let mut info: MONITORINFO = zeroed();
        info.cbSize = size_of::<MONITORINFO>() as u32;
        if GetMonitorInfoW(hmon, &mut info) == 0 {
            return (
                Rect {
                    left: 0,
                    top: 0,
                    right: 1920,
                    bottom: 1040,
                },
                1.0,
            );
        }
        let mut dpi_x: u32 = 96;
        let mut dpi_y: u32 = 96;
        let _ = GetDpiForMonitor(hmon, MDT_EFFECTIVE_DPI, &mut dpi_x, &mut dpi_y);
        let scale = (dpi_x as f32 / 96.0).clamp(1.0, 3.0);
        let rc = info.rcWork;
        (
            Rect {
                left: rc.left,
                top: rc.top,
                right: rc.right,
                bottom: rc.bottom,
            },
            scale,
        )
    }
}
