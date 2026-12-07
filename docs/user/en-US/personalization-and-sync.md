# Skins & Settings Sync

[← Previous: Resources & Modpacks](resources-and-modpacks.md) · [Back to Overview](README.md) · [Next: Multiplayer & Seed Map →](multiplayer-and-seed-map.md) · [简体中文](../zh-CN/personalization-and-sync.md)

This guide covers how to preview, organize, and upload player skins on the **Skins** page, and how to synchronize key bindings and game options across different Minecraft versions on the **Sync** page.

## 1. Skin Management & 3D Live Preview

Open **Skins** in the left navigation bar to manage your local skin library and your active account's appearance.

### Interactive 3D Viewer & Image Requirements

- **Instant drag-and-drop preview**: Drag any `.png` skin file directly onto the TMCL window (or click an entry in **Skin library**, or click **Preview** under **Current account** to inspect your live profile skin) to view it immediately in 3D.
- **Supported PNG dimensions**: Skins must be `64×64` (modern dual-layer skin) or `64×32` (legacy single-layer skin) pixel **PNG** images (invalid dimensions or formats return `SKIN_INVALID_IMAGE`).
- **Poses, arm models, and camera controls**:
  - Drag to orbit 360°, scroll to zoom, and toggle **Auto-rotate** or **Cape** visibility.
  - **Pose**: Switch between **Idle**, **Walk**, **Run**, **Wave**, and **Still**.
  - **Model**: Toggle between **Steve (wide arms)** (Classic 4-pixel arms) and **Alex (slim arms)** (Slim 3-pixel arms).

### Uploading Skins & Managing Capes by Account Kind

- **Microsoft (Official) accounts**:
  - **Upload a skin**: Select a skin in your **Skin library** (if you dropped a PNG to preview, click **Add to library** first), verify its **Steve** / **Alex** model, and click **Use "`<name>`" as my skin**. TMCL uploads it straight to Mojang's official profile service so it takes effect in game immediately.
  - **Switch capes**: Use the **Cape** selector under **Current account** to equip any official cape owned by your Microsoft account, or select **No cape**.
- **External (`authlib-injector`) accounts**: Skins and capes for Yggdrasil accounts are hosted on their respective skin sites; click **Open skin site** to jump straight to your provider's web dashboard.
- **Offline accounts (local testing only)**: Offline accounts have no online skin profile, but you can still use the local library and 3D viewer to test skin textures offline.

### Local Skin Library & Cloud-Synced Folders

- **Import, rename, and delete**: Click **Import skin** (or **Add to library** after dropping a PNG) to store skins locally. Click **Edit skin** to update a skin's display name or arm model, or **Delete** to remove it from the local library (your online account's currently equipped skin is unaffected).
- **Conflict-free storage & multi-device sharing**: By default, skins live in `tmcl-data/skins/`. Every skin is stored atomically as an independent content-addressed pair—`<sha256>.png` and `<sha256>.json`—with no shared index file that could corrupt during cloud sync. Under **Skin library location**, click **Change location…** (choosing either **Copy them** or **Just switch**) to point your library at a cloud-synced folder or another TMCL installation so multiple computers share the exact same collection. Click **Restore default location** anytime to switch back.

## 2. Cross-Version Settings & Key Binding Sync

Tired of reconfiguring FOV, disabling Auto-Jump, rebinding Sprint/Sneak, and adjusting audio sliders every time you create a new instance? Open **Sync** (**Settings sync**) in the left sidebar to maintain a single **Master profile** (`tmcl-data/sync/master.json`) and apply it across instances of any version.

### Step 1: Capture or Edit Your Master Profile

You can build your master profile in three ways:

1. **Capture from an existing instance**: Under **Master profile**, click **Choose a source instance**, pick an instance you have already launched and tuned (`options.txt` must exist), and click **Capture from instance**.
2. **Edit visually**: Click **Edit manually** to open the structured visual editor. Toggle switches, pick from dropdowns, adjust sliders (Render Distance, FOV, Max Framerate, volume channels, etc.), and rebind controls simply by clicking a binding and pressing a keyboard key or mouse button (press `Esc` for **Not Bound**). For mod-specific options not in the built-in catalog, pick **Custom option (enter key name)**, then click **Save**.
3. **Load a version template**: Inside the editor, click **Load template** to start from curated defaults for `1.8.9`, `1.12.2`, `1.16.5`, `1.20.1`, or `1.21.1` using either **Replace all** or **Merge**.

### Step 2: Pick Categories & Automatic Legacy Key Conversion

Check only the **Categories** you want to synchronize—unchecked categories in target instances remain untouched:

- **Key bindings**: Movement, combat, inventory, hotbar, and debug bindings (mod bindings are preserved intact).
- **Video**: Render Distance, Simulation Distance, Graphics, Smooth Lighting, Max Framerate, VSync, GUI Scale, FOV, Brightness, etc.
- **Audio**: Master, Music, Weather, Blocks, Hostile/Friendly Creatures, and Subtitles.
- **Language**: In-game UI language (automatically normalizing casing differences across older and modern versions).
- **Other**: Mouse Sensitivity, Auto-Jump, Toggle Sneak/Sprint, Chat preferences, and skin model parts.

> **Bidirectional 1.12.2 LWJGL 2 ↔ 1.13+ GLFW Key Conversion**
>
> Minecraft `1.12.2` and earlier store controls in `options.txt` as **LWJGL 2 integer key codes** (e.g. `30` for `A`, negative integers for mouse buttons), whereas `1.13` and newer use **GLFW key names** (e.g. `key.keyboard.a`, `key.mouse.left`).
>
> TMCL stores your master profile in modern format and **converts key and mouse bindings automatically in both directions** whenever you capture or sync. Moving controls from `1.20.1` back to `1.12.2` / `1.8.9`—or from `1.12.2` forward to `1.21.1`—works seamlessly without corrupting unrecognized lines.

### Step 3: Preview Diffs, Sync & One-Click Undo

1. Select one or more **Target instances** (use **Select all** or **Clear** as needed).
2. Click **Preview changes** to inspect an exact per-instance diff showing the **Category**, **Option**, **Current** value, and **New** value for every modified line.
3. Click **Sync** and confirm:
   - **Automatic backups**: Before touching any instance's `game/options.txt`, TMCL saves a timestamped backup `options.txt.tmcl-bak-<epoch-ms>` (retaining up to the 10 most recent backups per instance).
   - **One-click Undo**: Click **Undo** next to any synced instance to immediately restore its latest backup (clicking **Undo** again steps back through earlier backups).

### Auto-Sync Before First Launch

Turn on **Auto-sync new instances** to automatically apply your selected master profile categories to newly downloaded vanilla/loader instances right before their very first launch. Instances that already have an `options.txt`—including instances you have launched before and modpacks that ship pre-tuned `options.txt` files—are left untouched so modpack authors' custom keymaps are never accidentally overwritten.
