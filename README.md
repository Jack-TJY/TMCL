# 糖块启动器（The MineCraft Launcher，TMCL）

**简体中文** | [English](#english)

糖块启动器（The MineCraft Launcher，缩写 TMCL）是一个开源、跨平台的我的世界（Java 版）启动器。下载游戏、安装模组和整合包、换皮肤、管理多版本、和朋友联机，都在一个客户端里完成。

当前公开正式版本为 **v1.0.0（免安装便携版）**。发布页提供三个平台的免安装便携压缩包、SHA-256 校验值和已知问题。[下载 v1.0.0](https://github.com/Jack-TJY/TMCL/releases/tag/v1.0.0) · [用户使用手册](docs/user/zh-CN/README.md) · [合规与隐私说明](docs/compliance.md) · [公测记录](docs/testing/beta-matrix.md)

> 糖块启动器（TMCL）是非官方启动器，与 Mojang Studios 和 Microsoft 无关。

## 核心功能

| 使用场景 | 功能 |
| --- | --- |
| 开始游戏 | 下载游戏、自动管理 Java、安装 Forge、NeoForge、Fabric 或 Quilt。支持微软正版账号、外置登录和仅限本地测试的离线账号。 |
| 实例与整合包 | 为不同版本分别保存模组、配置和存档；通过 Modrinth 与 CurseForge 查找资源和整合包（支持原生排序与多维筛选），导入/导出 `.mrpack`、CurseForge `.zip` 与 `.tmclpack`。 |
| 离线地图与诊断 | 离线预测主世界、下界与末地的生物群系与 22 类结构位置，从存档直接读取种子并只读浏览二维已保存存档地图；游戏崩溃后在日志窗口离线诊断原因。 |
| 个性化与同步 | 3D 预览与管理皮肤，跨实例同步按键、视频或音频设置，将主题、背景、毛玻璃透明度与首页栅格组件打包为 `.tmcltheme` 导入导出。 |
| 多人联机 | 通过房间码 P2P 直连（与 HMCL、PCL CE、陶瓦互通），或使用樱花穿透（SakuraFrp）邀请朋友加入。 |

界面支持简体中文和英文。详见 [用户使用手册](docs/user/zh-CN/README.md) · [种子地图说明](modules/seed/README.md) · [开发计划](docs/PLAN.md)

## 技术栈

- 桌面框架：[Tauri 2](https://tauri.app/)
- 核心：Rust
- 前端：Vue 3 + TypeScript
- 存储：实例 JSON 配置 + SQLite

## 下载与运行（免安装便携包）

从 [v1.0.0 发布页](https://github.com/Jack-TJY/TMCL/releases/tag/v1.0.0) 下载对应平台的便携版 ZIP，**解压到任意有读写权限的文件夹**即可直接运行（请勿解压到 `C:\Program Files` 等只读系统目录）。

| 平台 | ZIP 内的文件 | 数据位置 |
| --- | --- | --- |
| Windows 10 / 11 x64 | `TMCL.exe` 免安装主程序 | `TMCL.exe` 同级的 `tmcl-data/` |
| macOS Apple Silicon | `TMCL.app` 应用包（本版尚待 Mac 实机验证） | `TMCL.app` 旁的 `tmcl-data/` |
| Linux x64 | `TMCL_1.0.0_amd64.AppImage` 单文件可执行程序 | AppImage 旁的 `tmcl-data/` |

升级时只需用新版本的程序文件覆盖原文件，保留同级的 `tmcl-data/` 目录即可保留全部设置、实例与游戏存档；不再使用时直接删除整个文件夹即可，系统目录零残留。

**Windows 提示“已保护你的电脑”**：签名生效前的可执行文件没有代码签名，Microsoft Defender SmartScreen 首次运行可能拦截。确认压缩包是从本仓库的 GitHub Releases 下载并核对 SHA-256 之后，点“更多信息”，再点“仍要运行”即可。如果浏览器提示“不常下载”，在下载列表里选“保留”。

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

The current stable release is **v1.0.0 (portable archives)**. The release page lists the three platform ZIP downloads, SHA-256 checksums and known issues. [Download v1.0.0](https://github.com/Jack-TJY/TMCL/releases/tag/v1.0.0) · [User Guide](docs/user/en-US/README.md) · [Compliance & privacy (Chinese)](docs/compliance.md) · [Beta test results (Chinese)](docs/testing/beta-matrix.md)

> The MineCraft Launcher (TMCL) is an unofficial launcher and is not affiliated with Mojang Studios or Microsoft.

### Features

- **Launch & accounts**: download the game, manage Java automatically, and install Forge, NeoForge, Fabric or Quilt. Sign in with Microsoft or an external authentication provider, or use an offline account for local testing.
- **Instances, resources & modpacks**: keep mods, settings and saves separate per instance; browse Modrinth and CurseForge (when built with an API key) with native sorting and filters, or install/export `.mrpack`, CurseForge `.zip` and `.tmclpack` archives.
- **Offline Seed & Saved-World Map**: predict biomes and 22 structure types across the Overworld, Nether and The End, read seeds directly from local saves, and inspect saved Anvil chunks in a read-only 2D surface view.
- **Offline Crash Diagnosis**: analyze `crash-reports/` and `latest.log` inside the Game log window to pinpoint Java mismatches, out-of-memory errors, missing dependencies, mod conflicts and GPU/OpenGL issues.
- **Skins, settings sync & `.tmcltheme` presets**: preview skins in 3D, sync keybindings/video/audio settings across instances, and import/export `.tmcltheme` appearance bundles.
- **Multiplayer**: play with friends using a direct P2P room code (interoperable with HMCL, PCL CE and Terracotta) or a SakuraFrp tunnel.

The interface supports Simplified Chinese and English. See the [User Guide](docs/user/en-US/README.md) · [Seed map overview (Chinese)](modules/seed/README.md) · [Development plan (Chinese)](docs/PLAN.md)

### Tech stack

Tauri 2, a Rust core, and a Vue 3 + TypeScript frontend.

### Download & Run (Portable Archives)

Download and extract the portable ZIP for your platform from the [v1.0.0 release page](https://github.com/Jack-TJY/TMCL/releases/tag/v1.0.0) into any writable folder (avoid read-only system directories such as `C:\Program Files`).

| Platform | Inside the ZIP | Game data |
| --- | --- | --- |
| Windows 10 / 11 x64 | Standalone `TMCL.exe` executable | `tmcl-data/` alongside `TMCL.exe` |
| macOS on Apple Silicon | `TMCL.app` bundle (testing on Mac hardware is pending) | `tmcl-data/` alongside `TMCL.app` |
| Linux x64 | `TMCL_1.0.0_amd64.AppImage` (`chmod +x TMCL_*.AppImage` before first run; some distros require `libfuse2`) | `tmcl-data/` alongside the AppImage |

To upgrade to a newer portable release, simply replace the executable while keeping your `tmcl-data/` folder.

**Windows says "Windows protected your PC":** binaries released before code signing is active are unsigned, so Microsoft Defender SmartScreen may prompt on first run. After checking that the ZIP came from this repository's GitHub Releases and verifying its SHA-256 checksum, click "More info", then "Run anyway". If the browser says the file is not commonly downloaded, choose "Keep" in the download list.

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