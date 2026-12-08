# Troubleshooting, Crash Analysis & Diagnostics

[← Previous: Multiplayer & Seed Map](multiplayer-and-seed-map.md) · [Back to Overview](README.md) · [简体中文](../zh-CN/troubleshooting-and-diagnostics.md)

If Minecraft fails to launch, crashes mid-game, or runs into network or permission errors, use this guide to fix the most common issues, inspect live output in the Game log window, or export a privacy-scrubbed diagnostics bundle for bug reports.

## 1. Common Launch & Runtime Problems

TMCL includes an offline crash-rule analyzer alongside structured error codes. Here are the most frequent problems and how to solve them:

### Java Version or Architecture Mismatch (`UnsupportedClassVersionError` / `ClassCastException` / `JAVA_*`)

- **Symptoms**: Crash logs show `UnsupportedClassVersionError` (running a newer game or mod with an older Java version), legacy Forge (`1.12.2`) crashes with `AppClassLoader cannot be cast to URLClassLoader` (launched with Java 9+ instead of Java 8), or TMCL reports `JAVA_ARCH_MISMATCH` (32-bit Java on a 64-bit OS).
- **Fix**: Open the instance's **Details and settings → Java**, switch back to **Automatic**, and click **Save**. TMCL will select or automatically download the right 64-bit runtime (**Java 8** for ≤ 1.16.5, **Java 16** for 1.17, **Java 17** for 1.18–1.20.4, and **Java 21+** for 1.20.5+ / 26.x).

### Out of Memory (`OutOfMemoryError` / Native Memory Allocation Failed)

- **Symptoms**: The game freezes or crashes while loading heavy modpacks, high-res resource packs, or shaders with `java.lang.OutOfMemoryError: Java heap space`, `GC overhead limit exceeded`, `Metaspace`, or `Native memory allocation (malloc) failed`.
- **Fix**:
  - For **`Java heap space`**: Open the instance's **Details and settings → Memory** (or **Settings → Game**), switch to **Custom**, and raise **Max** memory (e.g. `2048–4096` MiB for vanilla/light mods, `6144–8192` MiB for large modpacks).
  - For **`Native memory allocation failed`**: The OS itself ran out of free physical RAM + pagefile because `-Xmx` was set *too high* relative to available system memory. **Lower** the instance's maximum memory slightly, close memory-heavy background apps, and ensure your OS swap/paging file is enabled.

### Missing Required Dependencies (e.g. Fabric API)

- **Symptoms**: Startup fails with `Mod resolution failed`, `Missing or unsupported mandatory dependencies`, or `java.lang.NoClassDefFoundError: net/fabricmc/fabric/api/...`.
- **Fix**: Go to the instance's **Resources → Browse & install** tab, search for the missing library (for example, install **Fabric API** on Fabric instances), or update outdated dependency jars. Installing mods through TMCL's built-in browser resolves required dependencies automatically.

### Duplicate or Conflicting Mods (`DuplicateModsFoundException` / `MixinApplyError`)

- **Symptoms**: Logs report `DuplicateModsFoundException` (two copies/versions of the same mod ID in `mods/`), Fabric reports `is incompatible with` / `breaks`, or startup crashes with `MixinApplyError` / `InjectionError`.
- **Fix**: Open **Resources → Installed** on the instance, delete duplicate versions, and use **Disable** (`.disabled`) to binary-search conflicting mods without losing your files. Also double-check that you didn't drop a Forge jar into a Fabric instance (or vice versa).

### Graphics Driver Crashes & OpenGL / GLFW 65542 / 65543 Errors

- **Symptoms**: Startup aborts with `GLFW error 65542: WGL: The driver does not appear to support OpenGL`, `GLFW error 65543` (requested OpenGL context unavailable), or a native crash `EXCEPTION_ACCESS_VIOLATION` inside GPU driver libraries (`nvoglv64.dll`, `atio6axx.dll`, `ig*icd64.dll`).
- **Fix**:
  1. Download and install the latest official graphics driver directly from NVIDIA, AMD, or Intel (avoid generic fallback drivers from Windows Update).
  2. On dual-GPU laptops, configure your OS Graphics Settings or GPU control panel so the `javaw.exe` used by TMCL (`tmcl-data/java/...` or your custom JDK) runs on the **High-performance discrete GPU**.
  3. If the crash started right after adding a rendering or shader mod (Sodium, Iris, Oculus, VulkanMod, OptiFine), update or temporarily **Disable** that mod.

### Slow Downloads, Timeouts, or Checksum Errors (`NET_TIMEOUT` / `NET_CONNECT` / `NET_HASH_MISMATCH`)

- **Symptoms**: Downloading game assets, Java runtimes, or loader libraries stalls or times out repeatedly.
- **Fix**: Open **Settings → Download**, switch **Download source** between **Automatic**, **BMCLAPI mirror** (faster in Mainland China), or **Official** (faster internationally), set **Concurrent downloads** to `8–16`, and click **Retry** in **Tasks**.

### Unwritable Data Directory (`COMMON_DATA_DIR_UNAVAILABLE`)

- **Symptoms**: TMCL reports `Cannot access data directory` on startup.
- **Cause & Fix**: TMCL always creates `tmcl-data/` alongside its executable (or alongside `TMCL.app` on macOS / `.AppImage` on Linux). If you manually installed the Windows build into `C:\Program Files`, standard user permissions cannot write there. Reinstall or move TMCL to a user-writable folder such as your user profile or `D:\Games\TMCL`.

### Why Is CurseForge Hidden in My Build?

- **Explanation**: CurseForge's API terms prohibit committing an API key into public source repositories, so `TMCL_CURSEFORGE_API_KEY` is injected at build time. Official TMCL releases include it; if you are running a self-built copy or an unconfigured CI artifact without that key, TMCL cleanly hides CurseForge tabs rather than throwing errors. Modrinth search and local `.mrpack` / `.zip` imports continue to work normally.

## 2. Standalone Game Log Window

Whenever an instance crashes (showing the **`"<name>" crashed`** dialog with **View log**) or while a game is running (via **Game log** on the **Instances** page), you can open the dedicated **Game log** window:

- **Live stream & exit status**: Shows real-time `stdout` / `stderr` lines alongside current process status (**Starting**, **Running**, **Exited (`<code>`)**, or **Crashed (`<code>`)**).
- **Instant filtering**: Type keywords like `ERROR`, `Exception`, `Mixin`, or a mod ID into **Search log** to filter matching lines (`shown / total lines`).
- **Copy & Export**: Click **Copy** to copy the log to your clipboard or **Export** to save it as a `.txt` file (`--accessToken` and other secrets in launch arguments are automatically masked with `***`).
- **Force quit**: If Minecraft freezes and stops responding to window close events, click **Force quit** in the Game log window to terminate the hung Java process cleanly.

## 3. Exporting Scrubbed Diagnostics for Bug Reports

When reporting a bug in TMCL itself on GitHub Issues (such as launcher errors, P2P networking failures, or installer hiccups), attach a diagnostics bundle:

1. Go to **Settings** (bottom of the left sidebar) and scroll to **Export diagnostics** under **Storage**.
2. Click **Export** and choose where to save the `.zip` archive.

### What Is Inside the `.zip` Bundle?

- `system.json`: TMCL version, OS build, CPU architecture & thread count, WebView version, and whether Microsoft login and CurseForge are enabled in the build.
- `config.json`: Your launcher settings.
- `java.json`: Detected Java installations (versions, architectures, vendors).
- `accounts.json` & `instances.json`: Account kinds (with **zero tokens**) and per-instance `instance.json` snapshots.
- `logs/tmcl.<YYYY-MM-DD>.log`: Up to 7 days of rolling launcher logs.
- `p2p/easytier.log` & `p2p/easytier.old.log`: Recent P2P networking logs (if P2P multiplayer has been used).

### Automatic Privacy Scrubbing

Before writing the `.zip` to disk, TMCL runs every file through its privacy `Scrubber`:

- All credentials (`access_token`, `refresh_token`, `Authorization`, `x-api-key`, and room secrets) are replaced with `***`;
- Player names, player UUIDs, and internal account IDs are replaced with anonymous placeholders (`<player-1>`, `<uuid-1>`, `<account-1>`);
- Your OS login username, user home directory path, computer hostname, and email addresses are replaced with `<user>`, `<home>`, and `<hostname>`;
- All IPv4 and IPv6 addresses inside `p2p/easytier*.log` are stripped to `<ip>` (preserving only port numbers like `<ip>:11010` for connectivity debugging).

You can inspect the `.zip` contents yourself at any time before attaching it to a GitHub Bug Issue alongside your steps to reproduce.
