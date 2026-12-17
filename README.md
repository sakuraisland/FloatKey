<div align="center">

# FloatKey

**A lightweight Windows Milk Frog (奶蛙) floating desktop pet — you type, it clacks; you move the mouse, it aims.**

[简体中文](README.zh-CN.md) · **English**

![Platform](https://img.shields.io/badge/platform-Windows%2010%20%2F%2011-0078D6?style=flat-square)
![Language](https://img.shields.io/badge/built%20with-Rust-DEA584?style=flat-square)
![License](https://img.shields.io/badge/license-MIT-22C55E?style=flat-square)
![Privacy](https://img.shields.io/badge/network-100%25%20offline-6366F1?style=flat-square)

<br />

![FloatKey Milk Frog Preview](assets/preview-hero.png)

</div>

---

## Live Motion

<div align="center">

![FloatKey Milk Frog desktop pet demo](assets/demo.gif)

</div>

## Features

- **Draggable Stationary Floating Window** — Sits calmly above your taskbar (default: bottom-right corner) without chasing your cursor. **Left-drag** the Milk Frog anywhere on screen and its position is saved automatically; **right-click** the pet or tray icon to open settings. Toggle **Lock / Click-Through** (`Ctrl + Alt + L`) whenever you want clicks to pass straight through.
- **Real-Time Keyboard & Movable Mouse Sync** (inspired by [Clack-Clack](https://github.com/Chingyim/Clack-Clack)):
  - **Full 60% Desk Keyboard** — Every key you press lights up individually at its real position, and Milk Frog's hands reach to the actual row and column you hit.
  - **Moving Virtual Mouse & Cable** — Your cursor position across the desktop maps smoothly onto the desk mousepad; Milk Frog's right brown-tipped hand grips and moves the mouse, lighting up **LMB**, **RMB**, and the **scroll wheel** on clicks/scrolls, and smoothly swings over to the keyboard when you type right-hand keys.
- **Soft 3D-Shaded Milk Frog (奶蛙)** — Pure vector GDI+ radial shading with zero external assets (crisp at every DPI): bulging lime-green eyes tracking your cursor, deadpan smile, smooth blinking eyelids, breathing motion, and yellow-to-dark-olive-brown gradient frog hands.
- **Floating Keycap Bubbles** — Crisp 3D keycap pills (`W`, `Ctrl + S`, `L-Click`, `Enter ×2`) pop up *above* the frog's head while keeping its desk pinned rock-steady, then gently fade out (can be turned off in the menu).
- **Three Display Modes** — Cycle between **Desktop Pet (Default)**, **Keycap Stream Only**, and **Mini 60% Keyboard** (`Ctrl + Alt + M`).
- **4 Built-in Themes** — *Obsidian Dark*, *Frost Light*, *Cyber Neon*, and *Matcha Cream*.
- **Custom PNG Skin Packs** — Drop your own local transparent PNG sprites into `%APPDATA%\FloatKey\skins\<name>\` (ignored by Git). See [skins/README.md](skins/README.md).
- **Ultra-Lightweight & Private** — Pure Rust + native Win32/GDI+ (only `windows-sys`, no Electron or runtime). Single standalone `.exe` under 400 KB, **100% offline**, and **zero keystroke logging**.

## Poses & States

![FloatKey Milk Frog Poses](assets/preview-poses.png)

## Themes

![FloatKey Themes](assets/preview-themes.png)

## Quick Start

1. Download the latest `FloatKey-v*-windows-x64.exe` from the [Releases](../../releases) page.
2. Double-click to launch — Milk Frog appears in the bottom-right corner alongside a tiny tray icon.
3. **Left-drag** the pet to move it anywhere; **right-click** the pet or tray icon to customize theme, size, opacity, key bubbles, snap corners, or custom skins.

### Global Shortcuts

| Shortcut | Action |
| :--- | :--- |
| `Ctrl + Alt + P` | Pause / Resume (Privacy Mode — Milk Frog naps with `Zzz` and clears visible keys) |
| `Ctrl + Alt + L` | Toggle **Lock / Click-Through** (prevent accidental dragging during work or games) |
| `Ctrl + Alt + M` | Cycle **Desktop Pet** / **Keycap Stream** / **Mini Keyboard** |

*(Tip: Double-clicking the tray icon also toggles Privacy Mode.)*

## Privacy & Antivirus Note

Because FloatKey uses Windows' global input hooks (`WH_KEYBOARD_LL` / `WH_MOUSE_LL`) to mirror your keyboard and mouse in real time, **Windows Defender or other antivirus tools may occasionally flag an unsigned `.exe` as a false positive**.

- **100% offline** — Zero network calls; no networking library is even linked.
- **Zero keystroke logging** — Keystrokes exist strictly in memory while rendered on screen and are never written to disk.
- Only visual preferences and window position are saved to `%APPDATA%\FloatKey\settings.ini`.
- Release binaries are compiled directly from this public source code via [GitHub Actions](.github/workflows/release.yml) with SHA-256 checksums.

## Build from Source

Requires the [Rust toolchain](https://www.rust-lang.org/tools/install) (Windows `x86_64-pc-windows-msvc` or `x86_64-pc-windows-gnu`):

```bash
git clone https://github.com/sakuraisland/FloatKey.git
cd FloatKey
cargo build --release
```

The standalone executable will be generated at `target/release/FloatKey.exe`.

## License

Released under the [MIT License](LICENSE).
