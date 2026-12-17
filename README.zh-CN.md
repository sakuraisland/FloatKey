<div align="center">

# FloatKey

**轻量、纯本地的 Windows「奶蛙」悬浮桌宠 — 你敲键盘它也敲，你动鼠标它也动。**

**简体中文** · [English](README.md)

![Platform](https://img.shields.io/badge/platform-Windows%2010%20%2F%2011-0078D6?style=flat-square)
![Language](https://img.shields.io/badge/built%20with-Rust-DEA584?style=flat-square)
![License](https://img.shields.io/badge/license-MIT-22C55E?style=flat-square)
![Privacy](https://img.shields.io/badge/network-100%25%20offline-6366F1?style=flat-square)

<br />

![FloatKey 奶蛙预览](assets/preview-hero.png)

</div>

---

## 动态演示

<div align="center">

![FloatKey 奶蛙键鼠同步演示](assets/demo.gif)

</div>

## 功能特性

- **可自由拖动的固定悬浮窗** — 默认静静停靠在屏幕右下角任务栏上方，**不会追着光标乱跑**。**左键按住奶蛙**即可拖到屏幕任意位置并自动记住坐标；**右键点击奶蛙或托盘图标**即可打开设置菜单。需要游戏或全屏办公时，按 `Ctrl + Alt + L` 一键开启**锁定位置（鼠标穿透）**。
- **键鼠实时同步**（灵感来自 [Clack-Clack](https://github.com/Chingyim/Clack-Clack)）：
  - **完整 60% 迷你机械键盘** — 你按下的每一个键都会在桌上的真实键位点亮，奶蛙的小手会伸向对应行列敲击。
  - **可移动虚拟鼠标与鼠标垫** — 你的真实光标在屏幕上的移动会实时映射到奶蛙桌上的鼠标垫；奶蛙的棕手右手握住虚拟鼠标跟着滑动，**左键、右键、滚轮**点击滚动都会实时高亮，敲击右手键时手臂还会自然摆回键盘、动鼠标时再滑回鼠标。
- **柔和 3D 质感「奶蛙」** — 纯矢量 GDI+ 径向渐变绘制，任意高分屏缩放都清晰：标志性梨形亮黄身材、圆润奶油肚皮、随光标转动的淡绿大眼睛、呆萌微笑、自然眨眼与呼吸，以及黄渐变为深橄榄棕的小蛙手。
- **上方悬浮按键气泡** — 立体 3D 键帽（如 `W`、`Ctrl + S`、`L-Click`、`Enter ×2`）在奶蛙**头顶上方**弹出并在空闲后自动淡出，气泡伸缩时奶蛙底座位置纹丝不动（也可在菜单中关闭气泡）。
- **三种显示模式** — 按 `Ctrl + Alt + M` 循环切换 **悬浮桌宠（默认）** / **纯按键气泡** / **迷你键盘（60%）**。
- **4 套内置主题** — *曜石暗黑 (Obsidian)*、*霜白浅色 (Frost)*、*赛博霓虹 (Cyber)*、*抹茶奶油 (Matcha)*。
- **支持自定义 PNG 皮肤包** — 可在本地 `%APPDATA%\FloatKey\skins\<皮肤名>\` 放入透明 PNG 替换形象（已自动 `.gitignore`），详见 [skins/README.md](skins/README.md)。
- **极致轻量与隐私安全** — 纯 Rust + 原生 Win32/GDI+（仅依赖 `windows-sys`，无需 Electron 或运行库）。单文件 `.exe` 不到 400 KB，**100% 离线**，**绝不记录按键**。

## 状态与动作一览

![FloatKey 奶蛙状态](assets/preview-poses.png)

## 主题预览

![FloatKey 主题预览](assets/preview-themes.png)

## 快速使用

1. 前往 [Releases](../../releases) 页面下载最新的 `FloatKey-v*-windows-x64.exe`。
2. 双击直接运行 — 奶蛙会出现在屏幕右下角，右下角系统托盘也会出现迷你奶蛙头像。
3. **左键拖动**奶蛙放到任意顺手的位置；**右键点击**奶蛙或托盘图标调整主题、尺寸、透明度、按键气泡、快速停靠角落或自定义皮肤。

### 全局快捷键

| 快捷键 | 功能 |
| :--- | :--- |
| `Ctrl + Alt + P` | 暂停 / 恢复（隐私模式，奶蛙闭眼休眠冒 `Zzz` 并清空按键气泡） |
| `Ctrl + Alt + L` | 切换 **锁定位置（鼠标穿透）**（防止办公/游戏时误拖动） |
| `Ctrl + Alt + M` | 循环切换 **悬浮桌宠** / **纯按键气泡** / **迷你键盘** |

*(小提示：双击系统托盘图标同样可以快速暂停/恢复。)*

## 隐私承诺与杀毒软件误报说明

由于 FloatKey 需要使用 Windows 全局输入钩子（`WH_KEYBOARD_LL` / `WH_MOUSE_LL`）才能实时同步你的键鼠动作，**未签名的 `.exe` 偶尔可能被 Windows Defender 等杀毒软件误报**。

- **100% 纯本地运行** — 零网络请求，代码未引入任何网络库。
- **绝不记录按键** — 按键信息仅在显示期间短暂存在于内存中，绝不写入硬盘或上传。
- 仅将外观偏好和拖动后的窗口位置保存在 `%APPDATA%\FloatKey\settings.ini`。
- Release 中的 `.exe` 由 [GitHub Actions](.github/workflows/release.yml) 直接从本仓库公开源码自动编译，并附带 SHA-256 校验文件。

## 从源码构建

需要安装 [Rust 工具链](https://www.rust-lang.org/tools/install)（Windows `x86_64-pc-windows-msvc` 或 `x86_64-pc-windows-gnu`）：

```bash
git clone https://github.com/sakuraisland/FloatKey.git
cd FloatKey
cargo build --release
```

编译完成后，单文件可执行程序位于 `target/release/FloatKey.exe`。

## 开源协议

本项目基于 [MIT License](LICENSE) 开源。
