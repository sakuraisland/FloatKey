use std::collections::BTreeSet;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::ptr::{null, null_mut};

use windows_sys::Win32::Graphics::GdiPlus::{
    GdipDisposeImage, GdipGetImageHeight, GdipGetImageWidth, GdipLoadImageFromFile, GpImage,
};
use windows_sys::Win32::UI::Shell::ShellExecuteW;
use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

use crate::renderer::to_wide;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SkinPose {
    Idle,
    Left,
    Right,
    Both,
    Sleep,
    Happy,
}

/// Candidate roots searched for custom skin subfolders (`skins/<name>/idle.png`).
pub fn skin_search_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    if let Ok(exe) = env::current_exe() {
        if let Some(parent) = exe.parent() {
            dirs.push(parent.join("skins"));
        }
    }
    if let Some(appdata) = env::var_os("APPDATA") {
        dirs.push(PathBuf::from(appdata).join("FloatKey").join("skins"));
    }
    dirs
}

/// Default writable folder where users can drop custom transparent PNG skin packs.
pub fn default_skins_dir() -> PathBuf {
    if let Some(appdata) = env::var_os("APPDATA") {
        return PathBuf::from(appdata).join("FloatKey").join("skins");
    }
    PathBuf::from("skins")
}

/// Open the custom skins folder in Windows Explorer, creating it and a quick guide if missing.
pub fn open_skins_folder() {
    let dir = default_skins_dir();
    let _ = fs::create_dir_all(&dir);
    let guide = dir.join("README.txt");
    if !guide.exists() {
        let _ = fs::write(
            &guide,
            "FloatKey Custom Pet Skins / 自定义桌宠皮肤说明\r\n\
             ============================================\r\n\r\n\
             Create a subfolder here (for example: my-pet\\) and place transparent PNGs inside:\r\n\
             在此目录下新建一个子文件夹（例如 my-pet\\），放入透明背景 PNG 图片：\r\n\r\n\
             - idle.png   (required / 必需) Resting pose / 待机姿势\r\n\
             - left.png   (optional / 可选) Left paw tapping / 左手敲击\r\n\
             - right.png  (optional / 可选) Right paw tapping / 右手敲击\r\n\
             - both.png   (optional / 可选) Both paws / Space / 双手敲击\r\n\
             - happy.png  (optional / 可选) Shortcut combo / 开心庆祝\r\n\
             - sleep.png  (optional / 可选) Paused mode / 暂停休眠\r\n\r\n\
             Recommended size: 256x256 or 512x512 transparent PNG.\r\n\
             Then right-click the FloatKey tray icon -> Pet Skin to select your folder.\r\n\
             放好后右键 FloatKey 托盘图标 -> 桌宠皮肤 即可选择生效。\r\n",
        );
    }
    let op = to_wide("open");
    let path = to_wide(&dir.to_string_lossy());
    unsafe {
        ShellExecuteW(null_mut(), op.as_ptr(), path.as_ptr(), null(), null(), SW_SHOWNORMAL);
    }
}

/// List available custom skin folder names (each containing at least `idle.png`).
pub fn list_available_skins() -> Vec<String> {
    let mut names = BTreeSet::new();
    for root in skin_search_dirs() {
        let Ok(entries) = fs::read_dir(&root) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() && path.join("idle.png").is_file() {
                if let Some(name) = entry.file_name().to_str() {
                    if !name.is_empty() && !name.starts_with('.') {
                        names.insert(name.to_string());
                    }
                }
            }
        }
    }
    names.into_iter().collect()
}

fn resolve_skin_dir(name: &str) -> Option<PathBuf> {
    if name.is_empty() || name.contains('/') || name.contains('\\') || name.contains("..") {
        return None;
    }
    for root in skin_search_dirs() {
        let candidate = root.join(name);
        if candidate.is_dir() && candidate.join("idle.png").is_file() {
            return Some(candidate);
        }
    }
    None
}

pub struct LoadedImage {
    pub ptr: *mut GpImage,
    pub width: u32,
    pub height: u32,
}

impl LoadedImage {
    fn load(path: &Path) -> Option<Self> {
        if !path.is_file() {
            return None;
        }
        let wide = to_wide(&path.to_string_lossy());
        unsafe {
            let mut ptr: *mut GpImage = null_mut();
            if GdipLoadImageFromFile(wide.as_ptr(), &mut ptr) != 0 || ptr.is_null() {
                return None;
            }
            let mut w: u32 = 0;
            let mut h: u32 = 0;
            GdipGetImageWidth(ptr, &mut w);
            GdipGetImageHeight(ptr, &mut h);
            if w == 0 || h == 0 {
                GdipDisposeImage(ptr);
                return None;
            }
            Some(Self {
                ptr,
                width: w,
                height: h,
            })
        }
    }
}

impl Drop for LoadedImage {
    fn drop(&mut self) {
        unsafe {
            if !self.ptr.is_null() {
                GdipDisposeImage(self.ptr);
            }
        }
    }
}

pub struct LoadedSkin {
    pub idle: LoadedImage,
    pub left: Option<LoadedImage>,
    pub right: Option<LoadedImage>,
    pub both: Option<LoadedImage>,
    pub sleep: Option<LoadedImage>,
    pub happy: Option<LoadedImage>,
}

impl LoadedSkin {
    pub fn image_for(&self, pose: SkinPose) -> &LoadedImage {
        match pose {
            SkinPose::Idle => &self.idle,
            SkinPose::Left => self.left.as_ref().unwrap_or(&self.idle),
            SkinPose::Right => self
                .right
                .as_ref()
                .or(self.left.as_ref())
                .unwrap_or(&self.idle),
            SkinPose::Both => self
                .both
                .as_ref()
                .or(self.left.as_ref())
                .unwrap_or(&self.idle),
            SkinPose::Sleep => self.sleep.as_ref().unwrap_or(&self.idle),
            SkinPose::Happy => self
                .happy
                .as_ref()
                .or(self.both.as_ref())
                .unwrap_or(&self.idle),
        }
    }
}

#[derive(Default)]
pub struct SkinCache {
    active_name: String,
    loaded: Option<LoadedSkin>,
}

impl SkinCache {
    pub fn get(&mut self, skin_name: &str) -> Option<&LoadedSkin> {
        if skin_name != self.active_name {
            self.reload(skin_name);
        }
        self.loaded.as_ref()
    }

    pub fn invalidate(&mut self) {
        self.active_name = "\0__dirty__".to_string();
        self.loaded = None;
    }

    fn reload(&mut self, skin_name: &str) {
        self.active_name = skin_name.to_string();
        self.loaded = None;
        let Some(dir) = resolve_skin_dir(skin_name) else {
            return;
        };
        let Some(idle) = LoadedImage::load(&dir.join("idle.png")) else {
            return;
        };
        self.loaded = Some(LoadedSkin {
            idle,
            left: LoadedImage::load(&dir.join("left.png")),
            right: LoadedImage::load(&dir.join("right.png")),
            both: LoadedImage::load(&dir.join("both.png")),
            sleep: LoadedImage::load(&dir.join("sleep.png")),
            happy: LoadedImage::load(&dir.join("happy.png")),
        });
    }
}
