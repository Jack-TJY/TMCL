# Account Management

[← Previous: Installation & Getting Started](getting-started.md) · [Back to Overview](README.md) · [Next: Instances, Java & Mod Loaders →](instances-and-loaders.md) · [简体中文](../zh-CN/accounts.md)

Open **Accounts** in the left navigation bar to add, switch, and remove player accounts. TMCL lets you keep multiple accounts at once; whichever account is badged **Current** is used when launching the game (click **Use this account** on any other card to switch).

## 1. Why an Official Microsoft Account Matters

We strongly encourage players to purchase **Minecraft: Java Edition** and play with an official Microsoft account:

- **Support the developers**: Buying an official copy directly funds ongoing game updates and the broader ecosystem.
- **Join online multiplayer servers**: Public servers and friend servers running with account verification enabled (`online-mode=true`) authenticate players through official Mojang session servers.
- **Official skin and cape sync**: With a Microsoft account, you can upload custom skins and switch official capes directly from TMCL's [Skins](personalization-and-sync.md) page so everyone sees them online.

## 2. Signing In with Microsoft (Device Code Flow)

TMCL uses Microsoft's OAuth 2.0 **Device Code** flow so you never type your Microsoft password inside the launcher window:

1. On the **Accounts** page, click **Add account** → **Microsoft account**.
2. A dialog requests and displays a one-time sign-in code along with an expiration countdown:
   - Click **Copy code** to copy the one-time code to your clipboard.
   - Click **Open browser** (or manually open the verification URL shown in your default web browser).
3. Paste the one-time code in your browser, sign in with the **Microsoft account that owns Minecraft: Java Edition**, and approve the prompt.
4. Return to TMCL—it automatically completes the Xbox Live → XSTS → Minecraft entitlement and profile verification chain and adds your player profile.

> **Credential Security & Common Notices**
>
> - **OS Keychain storage**: Access and refresh tokens are stored exclusively in your operating system's native credential store (Windows Credential Manager, macOS Keychain, or Linux Secret Service). `tmcl.db` only stores your account ID, kind, player name, and UUID. Expired sessions are refreshed silently before launch.
> - **Self-built copies**: If you compiled TMCL from source without configuring `TMCL_MS_CLIENT_ID`, the UI displays **Microsoft sign-in unavailable**. Use an official release build or register your own Azure Client ID as documented in the repository `README.md`.
> - **Account setup errors**: If you see `AUTH_XSTS_NO_XBOX_ACCOUNT`, sign in once at `xbox.com` to create an Xbox profile; if you see `AUTH_MC_NO_PROFILE`, visit `minecraft.net` to set your Java Edition player name first; child accounts (`AUTH_XSTS_CHILD_ACCOUNT`) must be added to a Microsoft family group by an adult account with multiplayer permissions enabled.

## 3. External Sign-In (`authlib-injector` / Yggdrasil Skin Sites)

If you play on community servers that authenticate through a third-party Yggdrasil-compatible skin site (such as LittleSkin), add an **External** account:

1. On the **Accounts** page, click **Add account** → **External (skin site)**.
2. **Step 1 (Skin site)**: Enter the **Skin site address**—either its home page URL or its Yggdrasil API endpoint (for example, `littleskin.cn`)—and click **Next**. TMCL automatically probes and verifies Yggdrasil API metadata (returning `AUTH_AUTHLIB_SERVER_INVALID` if the site does not support external sign-in).
3. **Step 2 (Sign in)**: Enter your **Email or username** and **Password** for that skin site and click **Sign in** (make sure you have created at least one character profile on the skin site beforehand).
4. Whenever you launch an instance with an external account, TMCL automatically downloads and verifies `authlib-injector.jar` and injects the required `-javaagent` and prefetched Yggdrasil metadata arguments.

## 4. Offline Mode (For Local Testing Only)

> **Important Compliance & Usage Notice**
>
> Offline accounts are explicitly labeled **Offline · local testing only** throughout the launcher. Offline mode is **for local testing only**—such as mod or modpack development, local single-player redstone/building tests, or environments temporarily without internet access.
>
> Offline accounts **cannot join servers that verify official accounts** (`online-mode=true`) and have no online official skin or cape. For normal play and online multiplayer servers, please sign in with an official **Microsoft account** and support the official game.

To add a local testing account:

1. On the **Accounts** page, click **Add account** → **Offline account**.
2. Review the local-testing notice, enter a **Player name** of `3–16` ASCII letters, digits, or underscores (`^[A-Za-z0-9_]{3,16}$`), and click **Add**.
3. TMCL derives a deterministic v3 MD5 UUID (`OfflinePlayer:<name>`), matching the vanilla dedicated server offline UUID algorithm so local test world inventories remain consistent.

## 5. Removing Accounts

Click **Remove account** on any account card and confirm:

- Removing a **Microsoft** or **External** account also wipes its saved sign-in tokens from your computer's system keychain; using it again will require signing in fresh.
- Removing an **Offline** account simply removes the entry and never deletes any game instances or world saves.
