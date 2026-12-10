# Installation & Getting Started

[← Back to Overview](README.md) · [Next: Account Management →](accounts.md) · [简体中文](../zh-CN/getting-started.md)

This guide covers how to install **The MineCraft Launcher (糖块启动器, TMCL)** on Windows, macOS, and Linux, how the `tmcl-data/` directory works, and how to customize your language, home dashboard widgets, and visual appearance on first launch.

## 1. Downloading & Running on Each Platform

Download the portable archive (`TMCL_<version>_<platform>-portable.zip`) for your operating system from GitHub Releases and extract it:

### Windows (Windows 10 / 11 x64)

- **Portable archive (`v1.0.0` default)**: Extract the ZIP into any user-writable folder (such as `D:\Games\TMCL`) and double-click `TMCL.exe`. To upgrade later, replace `TMCL.exe` while keeping the `tmcl-data/` folder alongside it. (If using an NSIS `.exe` installer build, it installs in **Current User** mode and preserves `tmcl-data/` on uninstall by default.)
- **Do NOT place into read-only system directories**: Avoid `C:\Program Files` or `C:\Program Files (x86)`, where standard user processes cannot write without elevation. TMCL stores its data folder right next to the executable and will fail with `COMMON_DATA_DIR_UNAVAILABLE` if the directory is not writable.
- **SmartScreen notice**: Before code signing is active, if Microsoft Defender SmartScreen displays *"Windows protected your PC"* on first run, verify that you downloaded the archive from the official GitHub Releases page and check its SHA-256 checksum, then click **More info** → **Run anyway**.

### macOS (macOS 10.15+)

- Extract the portable ZIP (or open the `.dmg` disk image) and place `TMCL.app` into a folder where your user account has write permission (such as `~/Applications`, a dedicated games folder, or `/Applications` if writable by your admin account, since TMCL creates `tmcl-data/` alongside `TMCL.app`).
- **Opening unsigned / unnotarized builds**: If macOS Gatekeeper blocks the first launch, Control-click `TMCL.app` in Finder and choose **Open** (on macOS 15 and later, double-click once, then go to **System Settings → Privacy & Security** and click **Open Anyway**), or run `xattr -dr com.apple.quarantine <path-to-TMCL.app>` in Terminal.

### Linux (x64)

- **`.AppImage` (portable archive default)**: Extract the ZIP, mark the AppImage executable, and launch it:
  ```bash
  chmod +x TMCL_*.AppImage
  ./TMCL_*.AppImage
  ```
  Some distributions require `libfuse2` to be installed first.
- **`.deb` (system package, if built locally or from an installer release)**: Install system-wide via `sudo apt install ./tmcl_*.deb` (places the binary under `/usr/bin`).

## 2. Data Directory (`tmcl-data/`) Rules

TMCL does not write files to `%LOCALAPPDATA%` or `%APPDATA%` on Windows, nor does it require toggling a separate "portable mode". Instead, `<data_root>` is resolved deterministically to `tmcl-data/` as follows:

| Platform & Package Type | Resolved `<data_root>` Location |
| --- | --- |
| Windows (`.exe`) / standalone Linux binary | `<directory containing executable>/tmcl-data/` |
| macOS (`TMCL.app`) | `<parent directory containing TMCL.app>/tmcl-data/` (kept outside the `.app` bundle so code signatures remain intact) |
| Linux `.AppImage` | `<directory containing the .AppImage file>/tmcl-data/` (avoids the read-only runtime mount) |
| Linux system package (`.deb`, binary under `/usr/`) | `$XDG_DATA_HOME/tmcl-data/` (defaults to `~/.local/share/tmcl-data/` when unset) |

You can check the exact path at any time under **Settings → Storage → Data folder** and click **Open folder** to inspect it in your file manager.

### Key Contents Inside `tmcl-data/`

- `config.json`: Global launcher configuration (language, theme, appearance, global memory, download source, and P2P nodes).
- `tmcl.db`: Local SQLite database (instance index, metadata caches, and non-sensitive account records; **auth tokens are never stored here**—they live in your OS keychain).
- `shared/`: Multi-instance shared `versions/`, `libraries/`, and `assets/` so vanilla files are never downloaded twice.
- `java/`: Java runtimes automatically downloaded and managed by TMCL.
- `instances/<instance-id>/`: Isolated per-instance folder containing `instance.json` and `game/` (`mods/`, `saves/`, `resourcepacks/`, `shaderpacks/`, `options.txt`, etc.).
- `ui/`: Home dashboard widget layout (`layout.json`) and imported custom background images (`backgrounds/`).
- `skins/`, `sync/`, `p2p/`, `logs/`, `trash/`: Local skin library, settings-sync master profile, EasyTier runtime & logs, 7-day rolling scrubbed launcher logs, and a 7-day trash folder for deleted instances.

## 3. First Launch & Interface Language

- **Automatic language detection**: On your very first launch (when `config.json` does not exist yet), TMCL detects your operating system locale and selects **English (`en-US`)** or **简体中文 (`zh-CN`)**.
- **Switching languages**: Go to **Settings** at the bottom of the left sidebar and change **Language**. The entire UI updates immediately and saves your choice to `config.json`.
- **Sidebar navigation**: Provides quick access to **Home**, **Instances**, **Download**, **Resources**, **Modpacks**, **Seed map**, **Accounts**, **Skins**, **Sync**, **Multiplayer**, and **Settings** (use **Expand navigation** / **Collapse navigation** to toggle sidebar width).

## 4. Customizing the Draggable Home Grid

The **Home** page is built on a responsive 12-column grid of widgets that you can freely arrange:

1. Click **Edit** in the top-right corner of **Home** to enter edit mode.
2. **Move and resize**: Drag any widget card to reposition it, or drag its bottom-right handle to resize it while neighboring cards automatically reflow.
3. **Add, configure, or remove widgets**:
   - Click **Add widget** in the top bar to add **Start game** (one-click launch for your most recently played or pinned instance), **Instances** (recent list), **Current account**, **Downloads** (active tasks), **Release notes**, or **Quick actions** (*Open game folder*, *Open data folder*, *New instance*, *Settings*).
   - Click **Widget settings** (gear icon) on a card to tweak options (such as how many instances to list, which instance to launch, or whether to *Show finished tasks*), or click **Remove widget** to delete it.
4. **Save or discard**: Click **Done** to persist your layout to `tmcl-data/ui/layout.json`, press `Esc` (or click **Cancel**) to discard unsaved edits, or click **Reset to default layout** to start fresh.

## 5. Appearance Settings & `.tmcltheme` Presets

Open **Settings → Appearance** to tailor TMCL's Fluent/Windows 11-inspired look:

- **Theme & Accent color**:
  - **Theme**: Choose **Use system setting**, **Light**, or **Dark**.
  - **Accent color**: Defaults to **Use system setting** (falling back to `#0067C0` if unavailable), or pick **Custom** to set any `#RRGGBB` color.
- **Background & Window material**:
  - **Window material**: Enables native translucent window effects where supported—on Windows 11 you can choose **Acrylic (frosted glass)** (requires Win11 22H2+, blurs content behind the window) or **Mica** (tints with your desktop wallpaper), while macOS uses native vibrancy. Adjust **Material tint opacity** (0%–100%) to blend the theme color over the material.
  - **Default (follows light/dark theme)** / **Solid color** / **Picture**: When window material is turned off (or unsupported, as on Linux and Windows 10), choose the built-in light/dark artwork, a custom **Background color**, or click **Choose picture…** to import a PNG, JPG, or WebP image (copied into `tmcl-data/ui/backgrounds/` with **Fill**, **Fit**, **Center**, or **Tile** modes).
  - **Fine-tuning & frosted glass**: Adjust **Background opacity** (0%–100%), **Background blur** (0–40 px), **Overlay brightness**, and **Card opacity** (values below 100% turn foreground cards into frosted glass). Click **Reset** anytime to restore defaults.
- **Appearance preset (`.tmcltheme`) import & export**:
  - Under **Appearance preset**, click **Export…** to package your theme mode, accent color, background image/material, transparency sliders, and Home widget layout into a single `.tmcltheme` file.
  - Click **Import…** and pick a `.tmcltheme` file to apply a complete theme and home layout in one step.
