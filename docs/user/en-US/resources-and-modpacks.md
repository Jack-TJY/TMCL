# Resources & Modpacks

[← Previous: Instances, Java & Mod Loaders](instances-and-loaders.md) · [Back to Overview](README.md) · [Next: Skins & Settings Sync →](personalization-and-sync.md) · [简体中文](../zh-CN/resources-and-modpacks.md)

TMCL integrates **Modrinth** and **CurseForge** directly into the launcher so you can search, resolve dependencies, update installed files, and install or export full modpacks without juggling browser tabs and folders.

> **Note on CurseForge availability**: CurseForge's terms require `TMCL_CURSEFORGE_API_KEY` to be injected at build time. Official TMCL releases enable both Modrinth and CurseForge; self-built or CI test copies compiled without a CurseForge API key automatically hide CurseForge tabs while keeping Modrinth and local file imports working cleanly.

## 1. Browsing & Installing Mods, Resource Packs, Shaders & Data Packs

You can browse online content from two places:

- **Global Resources page**: Click **Resources** in the left sidebar. Set **Install to** at the top to a specific instance (automatically filtering results to that instance's game version and loader), or choose **No instance: browse everything** (letting you pick a compatible instance—or click **Create instance** to spin up a matching version and loader automatically—when you hit **Install**).
- **Per-instance Resources view**: On the **Instances** page, click **Resources** on an instance card to manage or add content specifically for that instance.

### Supported Resource Kinds & Destinations

| Resource Kind | Folder Inside Instance `game/` | Notes |
| --- | --- | --- |
| **Mods** | `mods/` | Requires Fabric, Quilt, Forge, or NeoForge (vanilla instances prompt you to **Install a loader**) |
| **Resource packs** | `resourcepacks/` | Textures, sounds, fonts, and UI tweaks; works on both vanilla and modded instances |
| **Shaders** | `shaderpacks/` | Requires a shader loader mod such as Iris (Fabric / NeoForge) or Oculus (Forge) |
| **Data packs** | `saves/<selected world>/datapacks/` | Prompted to **Choose a world for data packs** first (create a world in game first if the instance has none) |

### Automatic Dependency Resolution & Conflict Warnings

1. Search across **All platforms**, **Modrinth**, or **CurseForge**, and sort by **Relevance**, **Downloads**, **Follows**, **Newest**, or **Recently updated**.
2. When you click **Install**, TMCL lists compatible builds (tagged **Release**, **Beta**, or **Alpha**) and runs **Checking dependencies and conflicts…**:
   - **Required dependencies**: Missing required libraries are automatically added to the download plan alongside the main file.
   - **Incompatibility & missing-build protection**: If a resource declares itself incompatible with an already-installed mod (**Incompatible resources found, can't install**) or requires a dependency that has no build for your instance, TMCL blocks the broken install up front and tells you exactly which projects conflict.

### Handling CurseForge Third-Party Download Restrictions

Some CurseForge authors opt out of direct third-party launcher downloads (leaving `downloadUrl` empty in the API):

- When installing a resource or modpack, if the exact same file (verified by cryptographic hash) is published on Modrinth or an available mirror, TMCL fetches and hash-verifies it automatically;
- For any remaining restricted files, TMCL completes the rest of the installation and presents a clear list of files that **must be downloaded manually**, each with an **Open page** button so you can download them from CurseForge in your browser and drop them into the instance's matching folder.

## 2. Managing Installed Resources

Switch to the **Installed** tab inside an instance's **Resources** view to inspect every file in that category (matched against platform hashes automatically, or labeled **Local file** for custom jars/zips):

- **Enable / Disable (`.disabled`)**: Clicking **Disable** appends `.disabled` to the filename (e.g. `sodium.jar.disabled`) so Minecraft skips loading it without deleting the file—perfect for binary-searching mod issues. Click **Enable** to restore it.
- **Check for updates & one-click update**: Click **Check for updates** to query newer compatible builds for your instance's game version and loader. Update single items with **Update** or upgrade everything at once with **Update all**, automatically replacing older files.
- **Local import & drag-and-drop**: Click **Import local files** (or use **Import mods** / drag `.jar` and `.zip` files onto an instance) to copy local files in; duplicate filenames are safely skipped with a notice.
- **Permanent delete**: Clicking **Delete** removes that individual resource file directly from disk (note: single resource files do not go through the recycle bin).

## 3. Modpack Discovery, Installation & Export

### Standalone "Modpacks" Page & Native Filters

Click **Modpacks** in the left sidebar to discover and install complete modpacks as brand-new instances without needing an existing instance first:

- **Platform-native sorting**: Switch between **Modrinth** and **CurseForge** to use each platform's native sort options (Modrinth: *Relevance*, *Downloads*, *Followers*, *Newest*, *Recently updated*; CurseForge: *Featured*, *Popularity*, *Last updated*, *Name*, *Author*, *Total downloads*, *Release date*, etc., with **Ascending** / **Descending** direction where supported).
- **Rich filtering**:
  - Shared filters: **Game versions**, **Mod loaders**, and **Categories**.
  - Platform-specific & **Advanced filters**: On Modrinth, filter by **Environments** (e.g. *Client only*, *Client and server required*), **Licenses**, **Source availability** (*Open source* / *Closed source*), **Content disclosures**, and **Archive status** (*Include archived*, *Exclude archived*, *Archived only*). On CurseForge, filter by **Game version group**, **Project slug**, **Author ID**, **Primary author ID**, and **Project IDs**. Click **Reset filters** anytime to clear all criteria.
- Pick a modpack and file version to start installation: TMCL creates a fresh instance, downloads vanilla files, installs the required mod loader, downloads all pack files concurrently, and extracts `overrides/` (rolling back cleanly if an unrecoverable failure occurs).

### Installing Local Modpack Files (`.mrpack` & CurseForge `.zip`)

TMCL supports both **Modrinth modpacks (`.mrpack`)** and **CurseForge modpacks (`.zip`)**:

- Click **Install from file** in the top-right corner of the **Modpacks** page, or **drag and drop** a `.mrpack` / CurseForge `.zip` directly onto the **Modpacks** page;
- You can also drag and drop modpack archives directly onto the **Instances** page.

### Exporting an Instance as a `.mrpack` Modpack

To share your custom mod setup with friends or publish it online:

1. On the **Instances** page, open **More actions** → **Export** on your instance.
2. Set **Format** to **Modrinth modpack (`.mrpack`)** (requires an internet connection; **CurseForge modpack (`.zip`)** is also available when CurseForge is enabled).
3. Enter a **Modpack name**, **Version**, and optional **Summary**, and select which folders to bundle (world `saves/`, screenshots, and logs are unchecked by default to keep the pack small and private).
4. Click **Export**: TMCL hashes your mods, resource packs, and shaders—files recognized on Modrinth are recorded as lightweight verified download links in `modrinth.index.json`, while custom configs and unlisted files are packed into `overrides/`. The resulting `.mrpack` imports cleanly into TMCL, the Modrinth App, and Prism Launcher.
