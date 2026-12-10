# 糖块启动器（The MineCraft Launcher，TMCL）

**简体中文** | [English](#english)

糖块启动器（The MineCraft Launcher，缩写 TMCL）是一个开源、跨平台的我的世界（Java 版）启动器。下载游戏、安装模组和整合包、换皮肤、管理多版本、和朋友联机，都在一个客户端里完成。

当前公开下载版本为 **v0.2.0-beta.3（公测版）**。发布页提供三个平台的安装包、SHA-256 校验值和已知问题。[下载 Beta.3](https://github.com/Jack-TJY/TMCL/releases/tag/v0.2.0-beta.3) · [用户使用手册](docs/user/zh-CN/README.md) · [合规与隐私说明](docs/compliance.md) · [公测记录](docs/testing/beta-matrix.md)

> 糖块启动器（TMCL）是非官方启动器，与 Mojang Studios 和 Microsoft 无关。

## Beta.3 可以做什么

| 使用场景 | 功能 |
| --- | --- |
| 开始游戏 | 下载游戏、自动管理 Java、安装 Forge、NeoForge、Fabric 或 Quilt。支持微软正版账号、外置登录和仅限本地测试的离线账号。 |
| 管理实例 | 为不同版本分别保存模组、配置和存档；通过 Modrinth 或 CurseForge 查找资源，安装和导出整合包。 |
| 个性化设置 | 管理皮肤并预览效果，在实例间同步按键、视频或音频设置。 |
| 多人联机 | 通过房间码直连，或使用樱花穿透（SakuraFrp）邀请朋友加入。 |

界面支持简体中文和英文。

## 主分支开发进展

以下面向 1.0 的能力已合入 `main`，将在后续版本提供（Beta.3 的功能以发布说明为准）：

- **独立整合包浏览页**：支持按 Modrinth 与 CurseForge（已配置构建密钥时）原生排序与多维筛选（游戏版本、加载器、分类及平台专属条件），也可从本地选择或拖入 `.mrpack` / CurseForge `.zip` 安装为新实例。
- **离线种子与存档地图**：支持主世界、下界与末地的离线生物群系与结构预测，可从实例本地存档直接读取种子，并支持只读浏览已保存 Anvil 区块的二维地表俯视图。
- **崩溃日志诊断**：在独立游戏日志窗口内置离线崩溃诊断面板，自动匹配 Java 版本不符、内存溢出、缺少前置、模组冲突与显卡/OpenGL 错误并给出排查建议。
- **外观方案与多语言扩展**：支持将主题、强调色、背景、毛玻璃透明度与首页栅格组件布局打包为 `.tmcltheme` 文件导入导出，并提供完整的社区多语言与组件扩展指南。

详见 [用户使用手册](docs/user/zh-CN/README.md) · [种子地图进展](modules/seed/README.md) · [开发计划](docs/PLAN.md)

## 技术栈

- 桌面框架：[Tauri 2](https://tauri.app/)
- 核心：Rust
- 前端：Vue 3 + TypeScript
- 存储：实例 JSON 配置 + SQLite

## 安装

从 [Beta.3 发布页](https://github.com/Jack-TJY/TMCL/releases/tag/v0.2.0-beta.3) 下载对应平台的 ZIP，解压后再运行其中的安装文件。请选择有写入权限的位置存放游戏数据。

| 平台 | ZIP 内的文件 | 数据位置 |
| --- | --- | --- |
| Windows 10 / 11 x64 | EXE 安装程序，按当前用户安装 | 安装目录下的 `tmcl-data/` |
| macOS Apple Silicon | 打开 DMG，将 `TMCL.app` 拖到目标文件夹；本版尚待 Mac 实机验证 | `TMCL.app` 旁的 `tmcl-data/` |
| Linux x64 | AppImage 或 deb，任选一种 | AppImage 旁的 `tmcl-data/`；deb 默认使用 `~/.local/share/tmcl-data/` |

卸载时默认保留 `tmcl-data`；Windows 卸载界面勾选“删除应用数据”才会一并删除。

**Windows 提示“已保护你的电脑”**：签名生效前的安装包没有代码签名，Microsoft Defender SmartScreen 会拦截。确认文件是从本仓库的 GitHub Releases 下载的之后，点“更多信息”，再点“仍要运行”即可。如果浏览器提示“不常下载”，在下载列表里选“保留”。

**代码签名**：Windows 版的免费代码签名由 [SignPath.io](https://signpath.io) 提供，证书由 [SignPath Foundation](https://signpath.org) 颁发（申请中，尚未生效）。签名范围、团队角色和隐私政策见 [代码签名政策](docs/CODE_SIGNING.md)。

**macOS 未签名版本的打开方法**：如果系统因应用未经签名或公证而阻止首次打开，可能提示“无法验证开发者”或“已损坏”。可以任选一种方法打开：

1. 在 Finder 中按住 Control 点按 `TMCL.app`，选择“打开”，再在弹窗中点“打开”。macOS 15 及以后需要先双击一次，再到“系统设置 → 隐私与安全性”底部点“仍要打开”。
2. 或在终端执行 `xattr -dr com.apple.quarantine /Applications/TMCL.app`（路径换成实际位置）。

**Linux AppImage**：下载后执行 `chmod +x TMCL_*.AppImage` 再运行。部分发行版需要先安装 `libfuse2`。

## 开发

开发流程与分工见 [AGENTS.md](AGENTS.md) 与 [开发计划](docs/PLAN.md)。

### 微软登录 Client ID

微软正版登录需要一个在 Azure 注册的应用 Client ID。**Client ID 不会提交到仓库**，而是在构建时注入：

1. 在 [Azure 门户](https://portal.azure.com/) 注册自己的应用，并申请 Minecraft API 使用权限。
2. 在仓库根目录创建 `.env.local`（已被 `.gitignore` 忽略），写入：

   ```
   TMCL_MS_CLIENT_ID=你的-client-id
   ```

3. 构建时由 `core/auth/build.rs` 读取：环境变量 `TMCL_MS_CLIENT_ID` 优先，其次是 `.env.local`。没有配置或格式不是 GUID 时，微软登录不可用，其余功能不受影响；应用的 `app_info` 会返回 `ms_login_enabled: false`。
4. 第一次新建 `.env.local` 后执行一次 `cargo clean -p tmcl-auth`，之后修改或删除该文件会自动触发重新构建。

自行构建和分发 TMCL 的开发者需要使用自己的 Client ID。

## 参与贡献

欢迎通过 Issue 提交功能建议和 Bug，或 Fork 后提交 Pull Request：

- 贡献界面新语言或维护翻译：[贡献界面翻译指南](docs/contributing-translations.md)
- 开发新的首页栅格组件：[贡献主页组件指南](docs/contributing-widgets.md)
- 合规复核与用户隐私政策：[合规复核与隐私说明](docs/compliance.md) · [代码签名政策](docs/CODE_SIGNING.md)

## 许可证

本项目以 [GPL-3.0](LICENSE) 许可证开源。

---

## English

The MineCraft Launcher (TMCL) is an open-source, cross-platform launcher for Minecraft: Java Edition. This project is also known in Chinese as 糖块启动器. Downloading the game, installing mods and modpacks, changing skins, managing multiple instances and playing with friends all happen in one client.

The current public release is **v0.2.0-beta.3**. The release page lists the platform downloads, SHA-256 checksums and known issues. [Download Beta.3](https://github.com/Jack-TJY/TMCL/releases/tag/v0.2.0-beta.3) · [User Guide](docs/user/en-US/README.md) · [Compliance & privacy (Chinese)](docs/compliance.md) · [Beta test results (Chinese)](docs/testing/beta-matrix.md)

> The MineCraft Launcher (TMCL) is an unofficial launcher and is not affiliated with Mojang Studios or Microsoft.

### What you can do in Beta.3

- Download the game, manage Java automatically and install Forge, NeoForge, Fabric or Quilt. Sign in with Microsoft or an external authentication provider, or use an offline account for local testing.
- Keep mods, settings and saves separate for each instance. Browse resources on Modrinth or CurseForge and install or export modpacks.
- Manage and preview skins, and sync keybindings, video settings or audio settings across instances.
- Play with friends using a direct connection with a room code or a SakuraFrp tunnel.

The interface supports Simplified Chinese and English.

### Development on main

The following capabilities under development for 1.0 have landed on `main` for a future release (for Beta.3, refer to its release notes):

- **Standalone Modpacks page**: browse Modrinth and CurseForge (when built with an API key) with native sorting and platform filters, or select/drop a local `.mrpack` or CurseForge `.zip` to install as a new instance.
- **Offline Seed & Saved-World Map**: predict biomes and structures across the Overworld, Nether and The End, read seeds directly from local instance saves, and inspect saved Anvil chunks in a read-only 2D surface view.
- **Crash Diagnosis panel**: analyze `crash-reports/` and `latest.log` offline inside the Game log window to pinpoint Java version mismatches, out-of-memory errors, missing dependencies, mod conflicts and GPU/OpenGL issues.
- **Appearance presets & extensibility**: import and export `.tmcltheme` presets bundling theme, accent color, background, transparency and home grid layout.

See the [User Guide](docs/user/en-US/README.md) · [Seed map progress (Chinese)](modules/seed/README.md) · [Development plan (Chinese)](docs/PLAN.md)

### Tech stack

Tauri 2, a Rust core, and a Vue 3 + TypeScript frontend.

### Install

Download and extract the ZIP for your platform from the [Beta.3 release page](https://github.com/Jack-TJY/TMCL/releases/tag/v0.2.0-beta.3). Choose a writable location for game data.

| Platform | Inside the ZIP | Game data |
| --- | --- | --- |
| Windows 10 / 11 x64 | EXE installer for the current user | `tmcl-data/` in the installation folder |
| macOS on Apple Silicon | Open the DMG and drag `TMCL.app` to the desired folder. Testing on Mac hardware is pending. | `tmcl-data/` alongside the app |
| Linux x64 | Choose the AppImage or deb. Run `chmod +x TMCL_*.AppImage` before using the AppImage. Some distributions require `libfuse2`. | Alongside the AppImage in `tmcl-data/`, or by default in `~/.local/share/tmcl-data/` for deb |

Uninstalling keeps `tmcl-data` unless you tick "Delete the application data" in the Windows uninstaller.

**Windows says "Windows protected your PC":** installers released before code signing is active are unsigned, so Microsoft Defender SmartScreen blocks them. After checking that the file came from this repository's GitHub Releases, click "More info", then "Run anyway". If the browser says the file is not commonly downloaded, choose "Keep" in the download list.

**Code signing:** free code signing for the Windows build is provided by [SignPath.io](https://signpath.io), certificate by [SignPath Foundation](https://signpath.org) (application pending, not active yet). See the [code signing policy](docs/CODE_SIGNING.md) for what is signed, team roles and the privacy policy.

**Opening the unsigned macOS build:** if macOS blocks an unsigned or unnotarized build at first launch, it may say the developer cannot be verified or the app is damaged. Either Control-click `TMCL.app` in Finder, choose Open and confirm (on macOS 15 and later, double-click once, then click "Open Anyway" at the bottom of System Settings → Privacy & Security), or run `xattr -dr com.apple.quarantine /Applications/TMCL.app` with the actual path.

### Microsoft login Client ID

Microsoft login needs an Azure application Client ID, which is **never committed**. It is injected at build time from `.env.local` (ignored by git):

```
TMCL_MS_CLIENT_ID=your-client-id
```

The `TMCL_MS_CLIENT_ID` environment variable takes precedence over `.env.local`. After creating `.env.local` for the first time, run `cargo clean -p tmcl-auth` once; later edits are picked up automatically.

Anyone building and distributing TMCL should register and use their own Client ID. Without it, Microsoft login is disabled and everything else still works.

### Contributing & Documentation

Issues and pull requests are welcome:

- [User Guide (English)](docs/user/en-US/README.md) · [用户使用手册（简体中文）](docs/user/zh-CN/README.md)
- [Contributing translations (Chinese)](docs/contributing-translations.md) · [Contributing home widgets (Chinese)](docs/contributing-widgets.md)
- [Compliance & privacy review (Chinese)](docs/compliance.md) · [Code signing policy](docs/CODE_SIGNING.md)

### License

TMCL is licensed under [GPL-3.0](LICENSE).