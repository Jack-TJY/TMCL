# User Guide Overview

[简体中文](../zh-CN/README.md) | **English**

Welcome to **The MineCraft Launcher (糖块启动器, TMCL)**. TMCL is a modern, cross-platform launcher for **Minecraft: Java Edition** that brings game downloads, isolated instances, automatic Java runtime matching, mod and modpack management, 3D skin previews, cross-version settings sync, LAN multiplayer tunneling, and an offline seed prediction map together in a single desktop client.

> **Unofficial & Compliance Notice**
>
> TMCL is an open-source (GPL-3.0), unofficial launcher for Minecraft: Java Edition, and is not affiliated with Mojang Studios or Microsoft.
>
> - **Edition Scope**: TMCL **only supports Minecraft: Java Edition**. Minecraft: Bedrock Edition is not supported.
> - **Official Account Guidance**: TMCL does not bundle or redistribute any proprietary game files. Please use a Microsoft account that owns the official game for normal play and online servers; offline mode is **for local testing only**.

## Supported Platforms

| Operating System | Supported Versions & Architecture | Package Formats |
| --- | --- | --- |
| Windows | Windows 10 / 11 (x64) | NSIS installer (`.exe`, current-user installation) |
| macOS | macOS 10.15 Catalina and later | Disk image (`.dmg`, containing `TMCL.app`) |
| Linux | Modern 64-bit distributions (x64) | `.AppImage` or Debian/Ubuntu package (`.deb`) |

## Guide Contents

1. **[Installation & Getting Started](getting-started.md)**
   Platform installation instructions, `tmcl-data/` directory layout and write-permission rules, first-launch language selection, draggable home grid widgets, window materials (Mica / Acrylic), custom backgrounds, and `.tmcltheme` appearance presets.
2. **[Account Management](accounts.md)**
   Why an official Microsoft account matters, Microsoft Device Code sign-in flow, external authentication (`authlib-injector` / Yggdrasil skin sites), and offline accounts (**for local testing only**).
3. **[Instances, Java & Mod Loaders](instances-and-loaders.md)**
   Downloading releases, snapshots, and old versions, switching between Official and BMCLAPI mirror sources, creating and grouping isolated instances (`instances/<id>/game/`), Java auto-detection and version matching, memory allocation, installing or changing Fabric / Quilt / Forge / NeoForge, and importing/exporting instances.
4. **[Resources & Modpacks](resources-and-modpacks.md)**
   Browsing and installing Mods, Resource packs, Shaders, and Data packs from Modrinth and CurseForge, automatic dependency resolution and conflict checks, manual download guidance for restricted CurseForge files, managing installed files (`.disabled` toggle and one-click updates), standalone Modpacks discovery filters, and `.mrpack` / CurseForge `.zip` import & export.
5. **[Skins & Settings Sync](personalization-and-sync.md)**
   Interactive 3D skin and cape preview (walk / run / wave poses, Steve / Alex models), uploading official skins and switching capes, local and cloud-shared skin libraries, and cross-version `options.txt` sync (bidirectional LWJGL 2 key code ↔ 1.13+ GLFW key name conversion, diff preview, automatic backups, and one-click undo).
6. **[Multiplayer & Seed Map](multiplayer-and-seed-map.md)**
   Opening a LAN world over **Direct** P2P (powered by EasyTier and the Scaffolding protocol with `U/NNNN-NNNN-SSSS-SSSS` room codes compatible with HMCL, PCL CE, and Terracotta) or **SakuraFrp** TCP tunnels, plus offline Overworld / Nether / The End biome and structure prediction on the Seed map.
7. **[Troubleshooting, Crash Analysis & Diagnostics](troubleshooting-and-diagnostics.md)**
   Resolving common startup and crash issues (Java version mismatch, OutOfMemoryError, missing dependencies such as Fabric API, duplicate/conflicting mods, GPU driver and OpenGL/GLFW 65542/65543 errors, unwritable install directory `COMMON_DATA_DIR_UNAVAILABLE`, hidden CurseForge source in builds without an API key), using the Game log window, and exporting a scrubbed `.zip` diagnostics bundle.
