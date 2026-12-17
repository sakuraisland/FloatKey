# 发布到 GitHub 指南

这是把 **FloatKey** 作为你的第一个项目发布到 GitHub 的 4 步极简清单。

## 第 1 步：把 README 里的占位符换成你的用户名并提交

1. 打开 `README.md` 和 `README.zh-CN.md`，将 `<YOUR_USERNAME>` 替换成你自己的 GitHub 用户名（`LICENSE` 里的版权名也可以顺便改成你的名字）。
2. 如果是第一次在本机使用 Git，先设置一下用户名和邮箱，然后完成首次提交（文件已经提前 `git add` 好了）：

```powershell
git config user.name "你的名字"
git config user.email "你的邮箱@example.com"
git add README.md README.zh-CN.md LICENSE
git commit -m "feat: initial release of FloatKey v0.1.0"
```

## 第 2 步：在 GitHub 创建空仓库

1. 登录 GitHub，点击右上角 **`+`** -> **`New repository`**。
2. 仓库名填 **`FloatKey`**（如果重名，可以改成你喜欢的名字）。
3. 保持 **Public**，**不要勾选** `Add a README file`、`.gitignore` 或 `license`（本地已经全部准备好了）。
4. 点击 **`Create repository`**。

## 第 3 步：推送代码

在 `FloatKey` 文件夹中打开 PowerShell，执行（把 `<YOUR_USERNAME>` 换成你的用户名）：

```powershell
git remote add origin https://github.com/<YOUR_USERNAME>/FloatKey.git
git push -u origin main
```

推送成功后，刷新 GitHub 页面就能看到完整的图文 `README`，同时 **Actions** 会自动跑一次 CI 测试和编译检查。

## 第 4 步：打标签，自动发布首个 `.exe` Release

执行以下两条命令：

```powershell
git tag v0.1.0
git push origin v0.1.0
```

等待约 1～2 分钟，`.github/workflows/release.yml` 会自动编译出 `FloatKey-v0.1.0-windows-x64.exe` 和 `SHA256SUMS.txt`，并自动发布到仓库右侧的 **Releases** 页面！
