# Instances, Java & Mod Loaders

[← Previous: Account Management](accounts.md) · [Back to Overview](README.md) · [Next: Resources & Modpacks →](resources-and-modpacks.md) · [简体中文](../zh-CN/instances-and-loaders.md)

TMCL organizes your game setups around **Instances**. Every instance has its own isolated game folder so mods, configs, shaders, and worlds from different versions never collide, while core vanilla libraries and assets are shared across all instances to save disk space.

## 1. Downloading Game Versions & Switching Sources

### Installing a Version as a New Instance

1. Open **Download** in the left sidebar.
2. Filter by **Releases**, **Snapshots**, or **Old versions** (historic Beta and Alpha builds), or type in **Search versions** (e.g. `1.20.1` or `1.12.2`).
3. Click **Install** next to the version you want:
   - Enter an **Instance name**.
   - Keep **Mod loader** set to **Vanilla**, or pick a compatible mod loader version right away (see Section 4 below).
4. Click **Create and download**. Concurrent downloading and SHA-1 verification run in the **Tasks** center (top-right), complete with live speed readouts, resumable transfers, cancellation, and one-click retry.

### Switching Between Official & BMCLAPI Mirror Sources

Go to **Settings → Download** to configure **Download source** and **Concurrent downloads** (1–64, default `16`):

- **Automatic** (default): Vanilla game files come from Mojang's official servers, while Forge, NeoForge, and Fabric metadata and libraries use the **BMCLAPI mirror** first and fall back seamlessly to official servers on any error or checksum mismatch.
- **BMCLAPI mirror**: Prefers the BMCLAPI mirror for all supported game files, assets, and loaders, automatically falling back to official servers if needed (ideal for players in Mainland China).
- **Official**: Downloads every file directly from Mojang and each loader's official servers.

## 2. Isolated Instances & Group Organization

Shared vanilla files live in `tmcl-data/shared/{versions,libraries,assets}/`, while each instance gets its own isolated directory:

```text
tmcl-data/instances/<instance-id>/
├─ instance.json    # Instance metadata (game version, loader, Java mode, memory, group, window size)
└─ game/            # Dedicated --gameDir (mods/, saves/, config/, resourcepacks/, options.txt, etc.)
```

On the **Instances** page, you can:

- **Search, sort, and group**: Filter via **Search by name, version or group**, and sort by **Recently played** or **By name**. Open an instance's **Details and settings**, fill in **Group**, and click **Save** to organize instances into named sections (others appear under **Ungrouped**).
- **Manage everyday tasks**:
  - Click **Play** (or use the **Start game** widget on **Home**) to launch immediately.
  - Click **Open game folder** to jump straight to that instance's `game/` folder.
  - Open **More actions** to **Rename**, **Duplicate** (with an optional **Include worlds** toggle), or **Delete** (deleted instances move to `tmcl-data/trash/` first and are cleaned up automatically after 7 days).

## 3. Java Runtimes & Memory Allocation

### Automatic Java Detection, Version Matching & Custom Paths

Different eras of Minecraft: Java Edition require specific major Java versions:

| Minecraft: Java Edition Version | Required Java Version |
| --- | --- |
| 1.16.5 and earlier (including 1.12.2, 1.7.10, etc.) | **Java 8** |
| 1.17 – 1.17.1 | **Java 16** |
| 1.18 – 1.20.4 | **Java 17** |
| 1.20.5 and newer (including 1.21.x, 26.x, etc.) | **Java 21+** |

- **Auto-detection & auto-download**: Check **Settings → Game → Java** to view all installations discovered on your computer (scanned across `JAVA_HOME`, `PATH`, the Windows Registry, standard system paths, and `tmcl-data/java/`). When an instance's Java setting is **Automatic** (default), TMCL picks a matching 64-bit runtime; if none is installed locally, TMCL automatically downloads an official runtime into `tmcl-data/java/` (badged **Managed by TMCL**) when you press **Play**.
- **Custom Java path**: If a specialized modpack needs a specific JDK build, open the instance's **Details and settings** → **Java**, switch from **Automatic** to **Custom path**, enter or browse to the `java` / `javaw` executable, and click **Save**.

### Global vs. Per-Instance Memory Allocation

- **Global memory**: Configure **Minimum memory** (`-Xms`, default `1024` MiB) and **Maximum memory** (`-Xmx`, default `4096` MiB, range `512`–`32768` MiB) under **Settings → Game**. Newly created instances default to **Follow global**.
- **Per-instance overrides**: For heavy modpacks that need more RAM (e.g. `6144`–`8192` MiB), open the instance's **Details and settings** → **Memory**, switch to **Custom**, and set dedicated **Min** and **Max** values. On the same screen you can also configure custom **JVM arguments**, **Game arguments**, and **Game window** dimensions or **Fullscreen**.

## 4. Installing & Changing Mod Loaders

TMCL supports one-click installation for all four major mod loaders:

- **Fabric**: Fast and lightweight. When picking Fabric, you can keep **Also install Fabric API (required by most Fabric mods)** checked so the essential API mod is installed automatically.
- **Quilt**: Modern community loader compatible with most of its ecosystem.
- **Forge**: Supports `1.7.10` through modern releases (handling both legacy installers and modern post-install `processors`, with stable builds badged **Recommended**).
- **NeoForge**: Modern community fork widely used on current Minecraft versions.

**To add, upgrade, or switch the mod loader on an existing instance**:

1. Go to **Instances** → open **Details and settings** on the target instance.
2. Next to **Loader**, click **Change**.
3. Pick a new loader and version (check **Show beta versions** if you need an unstable build) or choose **Vanilla** to remove the loader, then click **Apply**.
4. Note: Existing mods in `game/mods/` may not work if you switch between incompatible loader families (e.g. Fabric to NeoForge); consider exporting a backup or disabling incompatible mods first.

## 5. Importing & Exporting Instances

### Exporting an Instance

Click **More actions** → **Export** on an instance card:

1. Pick an export **Format**:
   - **TMCL instance pack (`.tmclpack`)**: Self-contained offline archive bundling `instance.json` plus whichever `game/` subfolders you check (mods, config, resource packs, worlds, etc.)—ideal for local backups or moving an instance to another computer running TMCL.
   - **Modrinth modpack (`.mrpack`)** / **CurseForge modpack (`.zip`)**: Lightweight shareable modpack formats (see [Resources & Modpacks](resources-and-modpacks.md)).
2. Check the folders under **Include**, choose a **Save to** path, and click **Export**.

### Importing an Instance

- Click **Import** on the **Instances** page and select a `.tmclpack` archive; or
- Simply **drag and drop** a `.tmclpack` (as well as `.mrpack` or CurseForge `.zip` modpacks) directly onto the **Instances** window (tip: if you are migrating from Prism Launcher or MultiMC, export the instance as a Modrinth `.mrpack` in Prism Launcher first and drop that file into TMCL).
