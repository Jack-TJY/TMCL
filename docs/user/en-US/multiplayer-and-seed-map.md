# Multiplayer & Seed Map

[← Previous: Skins & Settings Sync](personalization-and-sync.md) · [Back to Overview](README.md) · [Next: Troubleshooting, Crash Analysis & Diagnostics →](troubleshooting-and-diagnostics.md) · [简体中文](../zh-CN/multiplayer-and-seed-map.md)

This guide explains how to host or join LAN worlds over the internet using TMCL's **Multiplayer** page, and how to explore biomes and structure coordinates offline with the built-in **Seed map**.

## 1. Multiplayer (LAN over Internet)

Open **Multiplayer** in the left sidebar to connect with friends across home or campus networks without needing a public IP address or router port forwarding. TMCL provides two modes: **Direct** (peer-to-peer) and **SakuraFrp** (TCP tunnel).

> **Before You Start**: The host and all guests must run the **exact same Minecraft version** (and identical server/client mod lists if playing a modded instance). Using official Microsoft accounts is recommended for smooth authentication and skin visibility.

---

### Mode 1: Direct P2P (Free, Account-Free & Cross-Launcher)

**Direct** mode combines **EasyTier** (LGPL-3.0, downloaded automatically on first use into `tmcl-data/p2p/easytier/`, SHA-256 verified, and run as an isolated `--no-tun` subprocess) with the community **Scaffolding** protocol:

- **Cross-launcher room codes**: Generates room codes formatted as `U/NNNN-NNNN-SSSS-SSSS` that interoperate directly with **HMCL**, **PCL CE**, and **Terracotta (陶瓦联机)**—friends on any of those launchers can join your TMCL room, and you can join theirs.
- **Strict port isolation**: Running without a virtual TUN adapter ensures **the host exposes only the active Minecraft LAN port and the Scaffolding signaling port** to peers—never your computer's file shares, remote desktop, or other local ports.

#### Hosting a Room

1. Enter your single-player world in Minecraft, press `Esc`, and click **Open to LAN**.
2. Switch to TMCL → **Multiplayer** → **Direct** → **Host a room**.
3. TMCL automatically detects your open **LAN world** port (if it does not appear immediately, click **Search again** or type the port shown in game chat).
4. Click **Host** and copy the generated `U/XXXX-XXXX-XXXX-XXXX` **Room code** to share with your friends. When finished playing, click **Close room** to disconnect guests and invalidate the code.

#### Joining a Room

1. Go to **Multiplayer** → **Direct** → **Join a room**.
2. Paste the host's `U/XXXX-XXXX-XXXX-XXXX` **Room code** (and optionally set your **Player name** for the room roster), then click **Join**.
3. Once connected, TMCL displays the room's player list, latency, and path type (**Direct** P2P or **Relayed** via a public node).
4. Launch the same Minecraft version and open **Multiplayer**: the world appears automatically under **LAN games**; if LAN broadcast discovery does not show it immediately, click **Direct Connection** and enter the local forwarding address shown in TMCL (`127.0.0.1:<port>`).

#### Customizing Public EasyTier Nodes

If community built-in discovery nodes are unreachable or slow on your ISP, open **Settings → Multiplayer**:

- Toggle **Use built-in public nodes** on or off;
- Add up to 16 **Custom nodes** (e.g. `tcp://host:port`, supporting `tcp`, `udp`, `ws`, `wss`, `quic`, `wg`, `http`, `https`, `txt`, and `srv`), which are tried ahead of the built-in nodes. For best results, the host and guests should add the same custom node.
- If strict symmetric NATs on both sides block hole-punching (`P2P_DIRECT_FAILED`) or relayed latency is too high, click **Use SakuraFrp** to switch to Mode 2.

---

### Mode 2: SakuraFrp (TCP Tunneling)

When direct P2P cannot punch through strict firewalls, **only the host** needs a verified [SakuraFrp (`natfrp.com`)](https://www.natfrp.com/) account. Guests do not need a SakuraFrp account or any extra software—they simply connect in Minecraft using an address.

#### Hosting with SakuraFrp

1. Go to **Multiplayer** → **SakuraFrp** → **Host a room**. On first use, click **Read and accept** to review the SakuraFrp terms of service.
2. **Save your access key**: Sign in to the SakuraFrp dashboard (`www.natfrp.com`), copy your **Access key** from the user information page, paste it into TMCL, and click **Save**. Your key is stored **exclusively in your OS system keychain** and is never written to plain-text config files.
3. Open your single-player world to LAN in Minecraft and note the port number printed in chat.
4. Enter that **Game port** in TMCL and pick an available **Node** close to you and your friends. *(Important: If you plan to post the server address publicly on forums, server lists, or large public chats, turn on **Public room** so TMCL restricts selection to nodes that permit public game servers under SakuraFrp rules.)*
5. Click **Start hosting**: TMCL downloads and verifies the official `frpc` binary, creates a temporary TCP tunnel (`TMCL temporary`) via the SakuraFrp API, and displays the public `host:port` address. Copy and send this address to your friends.
6. When done, click **Stop hosting**—TMCL stops `frpc` and automatically deletes the temporary tunnel so it does not consume your account's tunnel slot limit (you can also view or delete existing tunnels under **My tunnels**).

#### Joining a SakuraFrp Room

- Guests can join straight from Minecraft via **Multiplayer → Direct Connection** using the `host:port` address from the host;
- Optionally, guests can paste the address into TMCL under **Multiplayer → SakuraFrp → Join a room** and click **Test connection** first to verify whether both the tunnel node and the host's LAN world are responding.

---

## 2. Offline Seed Map

Open **Seed map** in the left sidebar to predict and browse **Minecraft: Java Edition** biomes and structure start coordinates completely offline—no external web embeds or third-party online queries required.

### Entering a Seed or Reading from a Local Save

- **Manual seed input**: Pick a **Game version** and **Dimension** (**Overworld**, **Nether**, or **The End**), enter a numeric **World seed** (e.g. `-123456789`) or any text string (hashed identically to Java's `String.hashCode()`), and click **View map**.
- **Load from an instance save**: In the always-expanded **Load seed or terrain from a save** bar at the top of the page, choose an **Instance** and **World save**, and click **Load this save**. TMCL reads the world seed, version, and saved chunk surface in **strictly read-only mode**, never altering your save files.

> **Prediction Scope**: The Seed map predicts natural world generation (biome slices sampled at `Y = 64` and natural structure start chunks) from the seed alone. Player builds, excavations, and modded terrain changes are not shown.

### Dimensions, Structure Layers & Coordinate Navigation

- **Version- & dimension-aware structure layers**: Switching between **Overworld**, **Nether**, and **The End** dynamically updates **Structure layers** to show only structures that genuinely generate in that version and dimension (such as Villages, Strongholds, Ancient cities, Trial chambers, Woodland mansions, Ocean monuments, Desert pyramids, Jungle temples, Pillager outposts, Shipwrecks, Ruined portals, and Abandoned camps in the Overworld; Nether fortresses, Bastion remnants, and Ruined portals in the Nether; and End cities in The End), rendered with crisp original pixel icons.
- **Zoom-persistent markers & clustering**: Drag to pan and scroll (or click **Zoom in** / **Zoom out**) across scales. When zoomed far out, dense nearby structures group into count badges rather than disappearing—click or activate any cluster to zoom in and expand individual markers.
- **Coordinate jump & keyboard navigation**:
  - Live **Center** coordinates, **Pointer** block coordinates, and scale (`blocks per pixel`) are shown continuously.
  - Enter integer `X` and `Z` coordinates (within `±30,000,000`) and click **Go to coordinates**, or click **Back to origin** to return to `(0, 0)`.
  - Full keyboard support: use Arrow keys to pan, `Tab` to focus structure markers, Left/Right arrows to step through markers and read exact **start chunk `(x, z)`** tooltips, and `Esc` to return focus to the map canvas.
