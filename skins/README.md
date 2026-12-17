# Custom Pet Skins / 自定义桌宠皮肤

FloatKey ships with the built-in **Milk Frog (奶蛙)** mascot.  
You can also load your own transparent PNG sprite pack locally!

## Folder Structure

Create a subfolder inside either:

- `%APPDATA%\FloatKey\skins\<your-skin-name>\` *(recommended — click **Tray Icon -> Pet Skin -> Open Skins Folder...**)*
- Or `skins\<your-skin-name>\` next to `FloatKey.exe`

Place transparent PNG images (recommended `256×256` or `512×512`) inside the folder:

| File | Required | When Displayed |
| :--- | :---: | :--- |
| `idle.png` | Yes | Resting pose / 待机姿势 |
| `left.png` | No | Left-hand key pressed / 左手敲击（缺失时回退 `idle.png`） |
| `right.png` | No | Right-hand key or mouse click / 右手敲击或点击（缺失时回退 `left.png`） |
| `both.png` | No | Both paws / `Space` / 双手同时敲击 |
| `happy.png` | No | Shortcut combo celebration / 快捷键开心庆祝 |
| `sleep.png` | No | Paused privacy mode / 暂停休眠 |

Then click the FloatKey tray icon -> **Pet Skin / 桌宠皮肤** and pick your folder name.

> **Note:** Custom folders under `/skins/` are listed in `.gitignore` so personal or third-party artwork is not accidentally pushed to a public GitHub repository. Please make sure you have the rights to any artwork you redistribute publicly.
