# 糖块启动器（TMCL）合规复核与隐私说明

> 对应步骤：[PLAN.md](PLAN.md) `M3-07` · 协作与合规准则：[AGENTS.md §11、§14、§15](../AGENTS.md) · 代码签名与隐私政策：[CODE_SIGNING.md](CODE_SIGNING.md)

本文档是 **糖块启动器（The MineCraft Launcher，TMCL）** 在发布 `v1.0.0` 正式版前的全面合规复核报告与用户隐私说明，所有核查项均关联仓库内的真实源码、打包配置与契约文件，供维护者（`JIANYU TANG`）逐项复核签字。

---

## 1. 游戏文件分发核查（不分发游戏文件）

**合规准则**（[AGENTS.md §2.6、§15](../AGENTS.md)）：仓库、测试样本、构建产物与各平台安装包中不得包含或分发任何 Minecraft 客户端 JAR、游戏资源（纹理、音效、模型）、专有依赖库或其他受版权保护的游戏本体文件，也不修改游戏本体文件。

### 核查结论：通过（仓库与安装包零游戏本体文件）

1. **仓库与测试样本核查**：
   - 全仓扫描无任何被跟踪的 `.jar` 或 `.class` 文件。
   - `tests/fixtures/versions/` 仅存放用于离线解析测试的版本元数据 JSON（如 `a1.0.4.json`、`b1.7.3.json`、`1.7.10.json`、`1.12.2.json`、`1.16.5.json`、`1.20.1.json`、`26.3.json`、`26.4-snapshot-5.json` 及加载器继承元数据 JSON）。
   - `tests/fixtures/crash/` 仅存放已彻底脱敏的纯文本崩溃摘要与日志片段（`.txt`），用于 `tmcl-crash` 规则匹配测试。
   - `modules/seed/validation/` 仅存放种子基准坐标 JSON 与校验脚本，测试所需的官方服务端 JAR 须由开发者在本地自行提供，不入库、不随包分发（见 [modules/seed/README.md](../modules/seed/README.md)）。
2. **打包与安装程序核查**：
   - [src-tauri/tauri.conf.json](../src-tauri/tauri.conf.json) 的 `bundle` 配置仅打包前端静态产物（`../ui/dist`）、TMCL 主程序二进制、原创应用图标（`src-tauri/icons/*`）与根目录 `LICENSE`，未配置任何包含游戏文件的 `resources` 或 `externalBin`。
   - [.github/workflows/build.yml](../.github/workflows/build.yml) 从打标源码干净构建 Windows（`TMCL.exe` 便携包）、macOS（`TMCL.app` 便携包）与 Linux（`.AppImage` 便携包）免安装压缩包，构建过程不拉取也不嵌入任何 Minecraft 本体文件。
3. **运行时按需下载与完整性校验**：
   - 游戏版本清单、版本 JSON、`client.jar`、依赖库、Natives 与 Assets 均在用户创建或补全实例时，由 `core/game/`（`manifest.rs`、`version.rs`、`install.rs`、`libraries.rs`、`natives.rs`、`assets.rs`）调用 `core/net/` 下载引擎直接下载至用户本机数据目录 `<data_root>/shared/{versions,libraries,assets}/`。
   - 下载来源仅限 Mojang 官方端点（`piston-meta.mojang.com`、`piston-data.mojang.com`、`libraries.minecraft.net`、`resources.download.minecraft.net`）或用户选择的公开镜像（BMCLAPI），且每个文件均按官方版本元数据中的 SHA-1 与字节大小严格校验（不一致时返回 `NET_HASH_MISMATCH` 或自动回退官方源），启动器不对游戏本体文件做任何二进制篡改。

---

## 2. 商标、Logo、官方素材与产品命名核查

**合规准则**（[AGENTS.md §15](../AGENTS.md)）：不使用 Mojang Studios 或 Microsoft 的 Logo、图标、游戏贴图或其他官方素材；产品命名遵循维护者决定并在正式发布前由维护者完成命名风险签核。

### 2.1 图标、背景与界面素材核查：通过（100% 原创或开源图标库）

1. **应用图标**：`src-tauri/icons/` 下的多尺寸应用图标（`icon.ico`、`icon.icns`、`icon.png`、`32x32.png`、`128x128.png` 等）及关于页展示的 `ui/src/pages/about/logo.png` 均为 TMCL 原创糖块主题图标，不含草方块、苦力怕或任何 Mojang 官方视觉元素。
2. **内置主题背景**：`ui/src/assets/backgrounds/light.svg` 与 `dark.svg` 为项目原创几何渐变矢量图，随项目以 GPL-3.0 发布。
3. **种子地图结构图标**：`ui/src/pages/seed-map/structureIcons.ts` 及其引用的 `ui/src/pages/seed-map/icons/*.svg`（共 22 个结构图标，涵盖村庄、要塞、沙漠神殿、丛林神庙、海底遗迹、林地府邸、试炼密室、古代城市、下界要塞、堡垒遗迹、末地城、废弃营地等）均在 16×16 像素网格上由 TMCL 100% 原创绘制，未提取、描摹或复用任何 Minecraft 游戏纹理或精灵图；在引入 Seed Atlas 引擎源码时亦已剔除上游仓库中的游戏纹理图标。
4. **通用界面图标**：统一采用开源 MIT 许可的 `@vicons/fluent`（Fluent System Icons）。

### 2.2 产品命名核查（需维护者发布前签核）

依据 `2026-11-30` 维护者决定（记录于 [AGENTS.md §15](../AGENTS.md) 与 [PLAN.md §0](PLAN.md)）：

- **中文正式名称**：`糖块启动器`
- **英文正式名称**：`The MineCraft Launcher`
- **默认应用名与缩写**：`TMCL`（[src-tauri/tauri.conf.json](../src-tauri/tauri.conf.json) 中 `productName`、窗口默认标题 `title`、二进制文件名及 SignPath 签名策略均保持为 `TMCL`）
- **文档规范**：首次完整提及使用“糖块启动器（The MineCraft Launcher，TMCL）”，后文可使用 `TMCL`。
- **风险提示与待签核项**：英文全称 `The MineCraft Launcher` 包含 `MineCraft` 字样，可能涉及 Mojang Studios 的《Minecraft 商业使用指南》（Minecraft Usage Guidelines）中关于产品主名称不得以“Minecraft”作为核心名称、须采用“...[for] Minecraft”等从属表述的商标要求。按 `AGENTS.md §15` 约定，本项作为 `v1.0.0` 对外发布前的**维护者专项风险评估与签核项**（见第 7 节检查表）。

---

## 3. “非官方启动器”声明与离线模式标注核查

**合规准则**（[AGENTS.md §15](../AGENTS.md)）：所有对外说明、应用界面与安装包元数据均须明确注明“非官方启动器，与 Mojang Studios、Microsoft 无关”；离线账号须明确标注“仅限本地测试”，并默认引导正版登录。

### 3.1 “非官方启动器”声明覆盖位置（已逐一核实）

| 位置 | 文件路径 | 实际声明文本 |
| --- | --- | --- |
| 仓库首页（中文） | [README.md](../README.md) | `糖块启动器（TMCL）是非官方启动器，与 Mojang Studios 和 Microsoft 无关。` |
| 仓库首页（英文） | [README.md](../README.md) | `The MineCraft Launcher (TMCL) is an unofficial launcher and is not affiliated with Mojang Studios or Microsoft.` |
| 应用“关于”页与设置页（中文） | `ui/src/pages/about/AboutPage.vue`、`ui/src/locales/zh-CN/{about,settings}.json` | `糖块启动器（TMCL）是非官方启动器，与 Mojang Studios、Microsoft 无关。` |
| 应用“关于”页与设置页（英文） | `ui/src/pages/about/AboutPage.vue`、`ui/src/locales/en-US/{about,settings}.json` | `The MineCraft Launcher (TMCL) is an unofficial launcher and is not affiliated with Mojang Studios or Microsoft.` |
| 安装包元数据（`longDescription`） | [src-tauri/tauri.conf.json](../src-tauri/tauri.conf.json) | `The MineCraft Launcher (糖块启动器, TMCL) is an open-source, cross-platform launcher for Minecraft: Java Edition. It is an unofficial launcher and is not affiliated with Mojang Studios or Microsoft.` |
| 用户手册首页（中英双语） | [docs/user/zh-CN/README.md](user/zh-CN/README.md)、[docs/user/en-US/README.md](user/en-US/README.md) | 顶部“非官方合规声明 / Unofficial & Compliance Notice”提示框明确声明与 Mojang Studios、Microsoft 无关，且仅支持 Minecraft: Java 版。 |

### 3.2 离线模式标注与正版引导核查（已逐一核实）

1. **界面默认引导正版**：`ui/src/pages/accounts/AccountsPage.vue` 中“添加账号”下拉菜单与空状态操作按钮均将“微软正版账号”（`Microsoft account`）置于首位并以主按钮（`type="primary"`）高亮展示。
2. **离线账号标签与弹窗提示**：
   - `ui/src/locales/zh-CN/accounts.json`：账号类型标签显示为 `离线 · 仅限本地测试`；创建弹窗顶部展示提示：`离线账号仅限本地测试：无法进入开启正版验证的服务器，也没有正版皮肤。请支持正版游戏。`
   - `ui/src/locales/en-US/accounts.json`：账号类型标签显示为 `Offline · local testing only`；创建弹窗顶部展示提示：`Offline accounts are for local testing only: they can't join servers that verify accounts and have no official skin. Please support the official game.`
3. **文档说明一致**：[docs/user/zh-CN/accounts.md](user/zh-CN/accounts.md) 与 [docs/user/en-US/accounts.md](user/en-US/accounts.md) 专设“为什么需要微软正版账号”章节，并在离线模式章节以醒目提示框重申**仅限本地测试**。

---

## 4. 第三方服务与二进制组件条款逐条核对

启动器访问的全部外部端点登记于 [docs/contracts/endpoints.md](contracts/endpoints.md)，第三方二进制与原生组件登记于 [docs/contracts/third-party.md](contracts/third-party.md)。逐项条款核对如下：

### 4.1 Microsoft / Xbox Live / Minecraft Services（`core/auth/`、`modules/skin/`）

- **授权流程**：采用标准 Microsoft OAuth 2.0 设备码流程（`login.microsoftonline.com/consumers/oauth2/v2.0/devicecode`，scope `XboxLive.signin offline_access`），用户在系统浏览器中向微软官方页面输入一次性代码完成登录，启动器**不接触、不收集、不存储**用户的微软账号密码。
- **官方 API 审核**：维护者注册的 Azure 应用已于 `2026-10-24` 通过 Mojang 的 Minecraft API 使用审核，整条认证链路（MS → Xbox Live → XSTS → `login_with_xbox` → `/entitlements/mcstore` → `/minecraft/profile`）实测通过。
- **构建期 Client ID 隔离**：`TMCL_MS_CLIENT_ID` 绝不进入仓库，仅在构建期由 `core/auth/build.rs` 写入 `$OUT_DIR/ms_client_id`（避免出现在 `cargo build -vv` 参数中）；未配置时优雅禁用微软登录（`app_info.ms_login_enabled = false`），鼓励自行构建与分发的第三方开发者使用自己申请的 Client ID（已在 [README.md](../README.md) 说明）。
- **凭据安全**：微软刷新令牌与 Minecraft 访问令牌仅序列化存入操作系统原生密钥库（`keyring` crate，键名 `tmcl:account:<id>`），SQLite `tmcl.db` 仅保存账号 ID、类型、角色名与 UUID；删除账号时同步清除系统密钥库条目。

### 4.2 Modrinth API（`modules/resources/src/modrinth/`）

- **端点与版本**：仅调用公开的 `https://api.modrinth.com/v2` 与官方文件 CDN `https://cdn.modrinth.com`。
- **身份标识 `User-Agent`**：严格按 Modrinth API 文档要求，在 `ModrinthClient` 中设置可识别仓库与维护者的 `User-Agent: Jack-TJY/TMCL/<版本>`（`modules/resources/src/modrinth/client.rs`）。
- **速率限制遵守**：内置共享 `RateLimiter`，每次响应读取 `X-Ratelimit-Remaining` 与 `X-Ratelimit-Reset`；配额耗尽时主动等待窗口重置，收到 HTTP `429` 时按 `X-Ratelimit-Reset` 或 `Retry-After` 退避重试，任务取消时立即中止等待。
- **界面署名**：资源与整合包浏览界面标明 `数据来自 Modrinth` / `Data from Modrinth`（`ui/src/locales/*/resources.json`）。

### 4.3 CurseForge Core API（`modules/resources/src/curseforge/`）

- **构建期密钥保护与优雅隐藏**：`TMCL_CURSEFORGE_API_KEY` 由 `modules/resources/build.rs` 按字面读取写入 `$OUT_DIR/curseforge_api_key`，不进仓库、不进日志，HTTP 请求头标记 `set_sensitive(true)`；未注入 Key 的构建（如外部 PR 或无密钥本地编译）中 `curseforge::is_available()` 返回 `false`，前端自动隐藏 CurseForge 来源且不报错。
- **请求头与 CDN 规范**：调用 `https://api.curseforge.com/v1` 及通过 `curseforge::with_cdn_key` 访问 `*.forgecdn.net`（`edge.forgecdn.net`、`mediafilez.forgecdn.net`）下载文件时均携带 `x-api-key` 请求头，且绝不向任何非 `forgecdn.net` 域名（如第三方镜像）泄露 `x-api-key`（由 `core/net/src/client.rs` 的域名边界匹配测试保障）。
- **无磁盘缓存与直连要求**：严格遵守 CurseForge 第三方 API 条款——所有 API 搜索结果、项目详情与整合包筛选项元数据（`CurseForgeModpackMeta`，30 分钟内存 TTL）**仅保存在进程内存中，严禁写入磁盘或 SQLite 缓存**；客户端直接请求官方接口，不经过任何隐藏调用方身份的代理服务器。
- **尊重作者分发限制（`downloadUrl == null`）**：
  - 单文件/资源浏览场景：当作者关闭第三方分发导致 `downloadUrl` 为空时，返回 `RESOURCES_MANUAL_DOWNLOAD`，引导并仅允许通过 `resources_open_page`（严格校验 `https://www.curseforge.com/` 前缀与安全字符）在系统浏览器打开对应 CurseForge 文件页由用户手动下载。
  - 整合包与跨平台依赖补全场景（`modules/resources/src/modpack/curseforge.rs`、`cf_install.rs`）：优先按文件 SHA-1 在 Modrinth 官方库查询作者同步发布的完全相同文件；若启用了镜像回退（`MIRROR_BASE`，见 4.4 节说明）则尝试按 SHA-1 校验下载，仍无法获取的文件列入 `ManualDownload` 清单提示用户在网页手动下载。**注意**：`docs/contracts/endpoints.md` 已如实记录整合包场景下 `mod.mcimirror.top` 回退可能绕过作者在 CurseForge 上的第三方分发开关（`2026-10-30` 维护者已知悉），发布 `v1.0.0` 前需由维护者在检查表中最终确认是否保留该回退策略。

### 4.4 BMCLAPI 与 MCIM 下载镜像（`core/net/src/source.rs`）

- **BMCLAPI（`bmclapi2.bangbang93.com`）**：
  - 依据 [docs/research/mirrors.md](research/mirrors.md) 实测与条款核查，默认 `auto` 策略采用 `bmclapi-loaders`（Mojang 游戏本体与资源走官方源，Forge / NeoForge / Fabric 加载器元数据与 Maven 优先走 BMCLAPI，失败或 SHA-1 不符自动回退官方源）；用户亦可在设置中切换为全量 `BMCLAPI 镜像` 或纯 `官方源`。
  - 遵守 BMCLAPI 署名要求：在下载页显著标明 `由 BMCLAPI（bangbang93，bmclapidoc.bangbang93.com）提供镜像加速……文件版权归原站点所有`（`ui/src/locales/{zh-CN,en-US}/download.json`）。
  - 请求统一携带 `User-Agent: TMCL/<版本>`，不做任何二次协议封装。
- **MCIM（`mod.mcimirror.top`）**：
  - `core/net/src/source.rs` 中全局资源加速开关 `RESOURCE_MIRROR` 默认为 `None`（关闭）。
  - 若未来启用全局资源镜像或保留整合包受限文件回退，维护者需按 MCIM 仓库要求确认 `User-Agent`（`Jack-TJY/TMCL/<版本>`）白名单登记情况（见 [endpoints.md](contracts/endpoints.md)）。

### 4.5 SakuraFrp 樱花穿透（`modules/net-sakura/`）

- **集成方式**（[docs/research/sakurafrp.md](research/sakurafrp.md) 方案 A）：**不随安装包分发**闭源 `frpc` 二进制。用户首次使用樱花穿透时，TMCL 调用官方公开接口 `GET https://api.natfrp.com/v4/system/clients` 获取当前平台官方 `frpc` 下载地址、文件大小与 MD5，下载至 `<data_root>/cache/sakura-frpc/<ver>/` 并校验通过后，作为独立子进程运行（构成 GPL-3.0 第 5 条允许的独立程序调用，无许可证冲突）。
- **用户自有账号与密钥保护**：用户必须使用自己的 SakuraFrp 账号与访问密钥；密钥仅保存在操作系统原生密钥库（键名 `tmcl:sakura:access-key`），绝不写入 `config.json`、日志或诊断包。
- **服务条款、实名与公开服务器规则落实**：
  - 首次使用时通过 `GET /v4/system/policy?type=tos` 拉取并展示官方最新服务条款，需用户阅读同意后方可继续（`ui/src/locales/*/multiplayer.json`）。
  - 创建隧道前校验 `/v4/user/info` 的实名状态（`realname > 0`）；未实名返回 `SAKURA_REALNAME_REQUIRED` 并提示前往 SakuraFrp 官网完成实名，**TMCL 不接触也不收集任何实名身份信息**。
  - 界面提供“公开房间”开关并明确提示官方规则：勾选公开房间时，后端强制校验节点 `allows_public_game()`（`flag & 2048 != 0` 或多线专用节点），不满足时拒绝创建并返回 `SAKURA_NODE_NOT_PUBLIC`。
  - 停止联机或下次开房前（`cleanup_stale`）自动清理备注为 `TMCL temporary tunnel` 的离线临时隧道，避免占用用户隧道配额。
  - 界面文案全部原创编写，标明 `樱花穿透由 SakuraFrp（natfrp.com）提供，使用你自己的账号与流量`，未复制或改编 SakuraFrp 官方前端页面与文档。

### 4.6 EasyTier 与 Scaffolding P2P 联机（`modules/net-p2p/`）

- **许可证与分发边界**：EasyTier 采用 `LGPL-3.0` 许可证。TMCL **不静态或动态链接** EasyTier 库，也**不随安装包捆绑**其二进制；首次使用直连联机时从官方 GitHub Releases 下载固定版本 `v2.6.4` 压缩包，按 `modules/net-p2p/src/easytier.rs` 内置的平台字节大小与 SHA-256 严格校验后解压至 `<data_root>/p2p/easytier/v2.6.4/`，通过命令行与本地 RPC 作为未修改的独立子进程运行，完全符合 GPL-3.0 与 LGPL-3.0 条款。
- **开源声明展示**：应用“关于”页专设“运行时下载的组件”栏目（`AboutPage.vue`），明确列出 EasyTier 当前版本、`LGPL-3.0` 许可证及官方源码仓库地址 `https://github.com/EasyTier/EasyTier`。
- **互通协议与端口最小暴露安全边界**：
  - 自研实现 MIT 许可的 Scaffolding 联机协议（房间码 `U/NNNN-NNNN-SSSS-SSSS`），与 HMCL、PCL CE、陶瓦联机互通，无需内置 AGPL 许可的陶瓦二进制。
  - 房主与房客均以 `--no-tun` 启动（无需管理员权限或虚拟网卡）；网络密钥通过子进程环境变量 `ET_NETWORK_SECRET` 传入，不出现在进程命令行参数中。
  - 严格限制端口暴露（`modules/net-p2p/src/tunnel.rs`）：房主通过 `--tcp-whitelist` / `--udp-whitelist` **仅放行当前局域网 Minecraft 游戏端口与 Scaffolding 信令端口**；房客入站白名单设为 `0`（拒绝一切入站连接）。

### 4.7 `authlib-injector` 外置登录组件（`core/auth/src/authlib.rs`）

- **按需下载与校验**：`authlib-injector`（开源，MIT 许可）**不随安装包分发**；仅在用户使用外置登录（Yggdrasil 皮肤站）账号启动游戏时，从官方发布索引 `https://authlib-injector.yushi.moe/artifact/latest.json`（失败时回退 BMCLAPI 镜像）获取下载地址与 `checksums.sha256`，校验 SHA-256 一致后原子写入 `<data_root>/cache/authlib-injector/`。
- **按需挂载**：仅在外置登录会话启动时向 JVM 注入 `-javaagent:<jar>=<api_url>` 与预取元数据参数；微软正版与离线测试启动绝不挂载该组件。
- **契约一致性提醒**：建议维护者在后续契约维护 PR 中将 `authlib-injector` 补充登记至受保护文件 [docs/contracts/third-party.md](contracts/third-party.md) 的汇总表格（当前已在 [docs/contracts/endpoints.md](contracts/endpoints.md) `auth（M1-08）` 节完整登记来源与 SHA-256 校验规则）。

### 4.8 Seed Atlas / cubiomes 原生种子引擎（`modules/seed/`）

- **来源与许可证兼容性**：`modules/seed/vendor/seedatlas/` 引入上游 [DUzzL/Seed-Atlas](https://github.com/DUzzL/Seed-Atlas/tree/43e46eb90244a7cac4654b4fdb8d4f27b3fb6346/seedatlas-engine) 固定提交 `43e46eb90244a7cac4654b4fdb8d4f27b3fb6346`（上游源码归档 SHA-256 已登记于 [docs/contracts/third-party.md](contracts/third-party.md)），由 `modules/seed/build.rs` 通过 `cc` 编译静态链接进 `tmcl-seed`。原 `cubiomes` 代码为 MIT 许可（Cubitect），Seed Atlas 修改部分为 `GPL-3.0`，与 TMCL 主许可证 `GPL-3.0-only` 完全兼容。
- **版权声明保留与原版派生表剔除**：
  - `modules/seed/vendor/seedatlas/` 完整保留 `LICENSE`（MIT）、`LICENSE-GPLv3` 与 `LEGAL_NOTICE.md`，并由 `scripts/gen-licenses.mjs` 自动打包进关于页的“第三方许可证（原生组件）”列表中向用户展示全文。
  - 引入时已**彻底剔除**标注为由原版数据生成的 `terrain_splines.h` 及其样条解释器代码，确保随包静态链接的原生代码不含授权依据不明的原版派生数据表。

---

## 5. 开放源代码与第三方依赖许可证完整性

1. **项目开源许可证**：
   - 仓库根目录 [LICENSE](../LICENSE) 为完整的 GNU General Public License v3.0 正文。
   - [package.json](../package.json)、[src-tauri/tauri.conf.json](../src-tauri/tauri.conf.json) 与各 Rust crate 统一声明为 `GPL-3.0-only`。
2. **Rust 依赖许可证门禁（CI 强制执行）**：
   - [deny.toml](../deny.toml) 与 [scripts/about.toml](../scripts/about.toml) 严格对齐，仅允许与 `GPL-3.0` 兼容的开源许可证：`0BSD`、`Apache-2.0`、`Apache-2.0 WITH LLVM-exception`、`BSD-2-Clause`、`BSD-3-Clause`、`BSL-1.0`、`CC0-1.0`、`CDLA-Permissive-2.0`、`GPL-3.0-only`、`GPL-3.0-or-later`、`ISC`、`LGPL-2.1-or-later`、`LGPL-3.0-only`、`LGPL-3.0-or-later`、`MIT`、`MIT-0`、`MPL-2.0`、`Unicode-3.0`、`Unlicense`、`Zlib`。
   - 同时禁止未知 Git 依赖与未知 Registry，并对直接依赖执行 RustSec 安全公告审计（`cargo deny --locked check` 在 [.github/workflows/ci.yml](../.github/workflows/ci.yml) 中每次 PR 必跑）。
   - `.github/workflows/ci.yml` 同时在每次推送和 PR 上运行 `gitleaks git . --redact` 扫描完整提交历史，防止任何密钥误入仓库。
3. **应用内第三方许可证完整披露**：
   - `pnpm gen:licenses`（[scripts/gen-licenses.mjs](../scripts/gen-licenses.mjs)）汇总三部分随安装包分发的软件许可证明细与许可证原文，生成 `ui/src/pages/about/third-party-licenses.json`：
     1. **Rust（`cargo`）**：通过 `cargo-about` 提取 `src-tauri/Cargo.toml` 在三大目标平台上的全部运行时依赖及其许可证全文；
     2. **前端（`npm`）**：通过 `pnpm licenses list --prod --json` 提取 `ui/` 生产环境依赖及其包内 `LICENSE` / `COPYING` 全文；
     3. **原生组件（`native`）**：包含静态编译进 `tmcl-seed` 的 `Seed Atlas / cubiomes` 许可证与法律声明全文。
   - 用户可在应用“关于”页（`ui/src/pages/about/AboutPage.vue`）按名称或许可证实时检索并点击弹窗阅读每一份许可证原文。

---

## 6. 隐私说明（启动器收集什么、不收集什么）

本节面向普通用户与审计人员透明说明 TMCL 的数据处理边界，与 [docs/CODE_SIGNING.md](CODE_SIGNING.md) 中的隐私政策完全一致。

### 6.1 我们不收集什么（零遥测承诺）

- **零遥测、零统计、零广告**：TMCL 不集成任何第三方统计分析 SDK（无 Google Analytics、Sentry、友盟等）、无广告追踪器、无后台心跳上报。
- **零崩溃自动上传**：启动器自身的错误日志与游戏的崩溃报告（`tmcl-crash` 崩溃分析完全在本地离线按 JSON 规则库运行）**绝不会自动上传**到开发者或任何远程服务器。
- **零密码与身份信息留存**：微软正版登录在系统浏览器中由微软官方页面完成；外置登录密码仅在登录请求当次发往用户指定的皮肤站，不落盘；SakuraFrp 实名认证在 SakuraFrp 官网完成，TMCL 不接触任何身份证件或实名信息。

### 6.2 本机存储了哪些数据

除高敏感凭据外，所有启动器与游戏数据均存放在用户本机可见的数据根目录 `<data_root>`（Windows / Linux 便携安装为可执行文件同级 `tmcl-data/`，macOS 为 `TMCL.app` 同级 `tmcl-data/`，Linux `.deb` 系统包为 `$XDG_DATA_HOME/tmcl-data/` 或 `~/.local/share/tmcl-data/`，详见 [docs/contracts/data-layout.md](contracts/data-layout.md)）：

| 存储位置 | 内容 | 敏感度与生命周期 |
| --- | --- | --- |
| **操作系统原生密钥库**（Windows 凭据管理器 / macOS 钥匙串 / Linux Secret Service） | 微软账号刷新令牌与 Minecraft 访问令牌（`tmcl:account:<id>`）、外置登录会话令牌、SakuraFrp 访问密钥（`tmcl:sakura:access-key`） | 由操作系统按当前系统用户加密保护；在 TMCL 内删除对应账号或移除密钥时立即清除 |
| `<data_root>/config.json` | 界面语言、主题与毛玻璃外观、全局内存、下载源与并发数、P2P 节点配置、皮肤库路径 | 纯本地偏好设置，不含任何令牌或密钥 |
| `<data_root>/tmcl.db`（SQLite） | 账号非敏感索引（账号 ID、类型、角色名、UUID、外置皮肤站 API 地址）、实例索引缓存、版本清单与本项目 Release Notes 1 小时缓存 | 不含任何访问令牌、刷新令牌、密码或 CurseForge API 数据 |
| `<data_root>/ui/` | `layout.json`（首页组件栅格布局）与 `backgrounds/`（用户自行导入的背景图片） | 纯本地界面自定义数据；导出 `.tmcltheme` 外观方案时仅在用户主动操作下写入用户指定路径 |
| `<data_root>/instances/<id>/` | `instance.json` 实例配置与 `game/`（模组、资源包、光影、配置、单人存档、游戏日志）；种子地图与二维已保存存档地图均以**只读**方式解析本地 `level.dat` 与 Anvil `region/*.mca` | 用户个人游戏资产；删除实例时先移入 `<data_root>/trash/` 保留 7 天，卸载启动器时默认保留 `tmcl-data/`（除非用户在卸载向导主动勾选删除应用数据） |
| `<data_root>/skins/`、`sync/master.json` | 本地皮肤库 PNG 文件、跨实例 `options.txt` 设置同步主配置 | 纯本地文件 |
| `<data_root>/logs/`、`p2p/easytier*.log` | 启动器按天滚动的运行日志（最多保留最近 **7 天**）与 EasyTier 联机排查日志（最多 2 份、每份 ≤ 2 MB） | 写入前已自动抹除令牌与网络密钥 |

### 6.3 何时发起外部网络请求

TMCL 仅在用户使用对应功能时向相关第三方服务发起直接请求，完整地址清单见 [docs/contracts/endpoints.md](contracts/endpoints.md)：

1. **主页更新日志组件**：请求 GitHub API（`api.github.com/repos/Jack-TJY/TMCL/releases`）读取本项目公开版本列表（本地缓存 1 小时）。
2. **下载游戏、Java 运行时与模组加载器**：请求 Mojang 官方源、Adoptium API（Java 回退）、Fabric / Quilt / Forge / NeoForge 官方源，或用户所选的 BMCLAPI 镜像。
3. **账号登录与正版皮肤管理**：微软登录与正版皮肤上传/披风切换请求 Microsoft、Xbox Live、`api.minecraftservices.com` 与 `textures.minecraft.net`；外置登录请求用户自行填写的 Yggdrasil 皮肤站，并在首次启动外置账号时下载 `authlib-injector.jar`。
4. **浏览与安装资源 / 整合包**：请求 Modrinth（`api.modrinth.com`、`cdn.modrinth.com`）、已配置构建密钥时的 CurseForge（`api.curseforge.com`、`*.forgecdn.net`）及受限文件回退镜像（`mod.mcimirror.top`）。
5. **多人联机**：
   - **P2P 直连**：首次使用时从 GitHub Releases 下载 EasyTier，联机期间连接配置的 EasyTier 公共/自定义节点进行地址发现与 NAT 打洞（注：P2P 打洞建立直连过程中，同一房间内的对端与所连接的公共节点在网络协议层必然可见参与方的网络连接地址，游戏业务流量本身由房间码密钥经 AES-GCM / WireGuard 加密）。
   - **樱花穿透**：首次使用时从 SakuraFrp 官方接口下载服务条款与 `frpc`，联机期间使用用户自己的访问密钥调用 `api.natfrp.com/v4` 管理临时 TCP 隧道并连接所选穿透节点。

各第三方服务对网络请求的处理适用其各自的隐私政策。

### 6.4 日志、崩溃分析与诊断包的多层自动脱敏

为防止用户反馈问题时意外泄露凭据或个人身份信息，TMCL 在三个层面实施强制自动脱敏：

1. **实时日志写入脱敏（`core/common/src/log.rs` · `RedactingWriter`）**：
   - 全局 `tracing` 文件与终端输出均包裹 `RedactingMakeWriter`，实时将 JSON、查询串、HTTP 头与启动命令中的 `access_token`、`refresh_token`、`accessToken`、`refreshToken`、`Authorization`、`x-api-key` 以及 `--accessToken` 参数值替换为 `***`。
   - EasyTier 子进程输出在收集时即将房间网络密钥替换为 `***`（`modules/net-p2p/src/tunnel.rs`）。
2. **游戏崩溃报告分析脱敏（`modules/crash/src/analyze.rs` · `sanitize`）**：
   - 从游戏 `crash-reports/` 与 `logs/latest.log` 提取摘要或匹配行展示到界面前，自动执行令牌脱敏、`--uuid` 与 `token:` 抹除、用户主目录（`<home>`）、系统用户名路径（`<user>`）与邮箱（`<email>`）替换。
3. **导出诊断信息包全量脱敏（`core/common/src/diagnostics.rs` · `Scrubber` 与 `src-tauri/src/commands/diagnostics.rs`）**：
   - 仅在用户在“设置 → 导出诊断信息”中主动点击导出并选择保存路径时，才会在本机生成 `.zip` 诊断包（由用户自行检查后决定是否附在 Issue 中，启动器绝不自动上传）。
   - `accounts.json` 仅导出账号序号标签（`<account-1>`）、账号类型与皮肤站域名，不导出真实玩家名与 UUID；同时将所有已保存账号的**玩家名、带/不带连字符的 UUID、内部账号 ID** 注册进 `Scrubber`，在所有日志与配置文本中按整词替换为 `<player-N>`、`<uuid-N>`、`<account-N>`。
   - 本机用户主目录替换为 `<home>`，`/Users/<名>`、`/home/<名>`、`C:\Users\<名>`（含 JSON 转义形式）中的用户名替换为 `<user>`，路径外出现的本机系统用户名与计算机名（`USERNAME`/`USER`、`COMPUTERNAME`/`HOSTNAME`）按整词替换为 `<user>` 与 `<hostname>`，所有邮箱地址替换为 `<email>`。
   - 诊断包内附带的 `p2p/easytier.log` 与 `easytier.old.log` 额外经过 `strip_ips()` 处理，将所有合法的 IPv4 与 IPv6 地址（含方括号与网卡后缀形式）替换为 `<ip>`（仅保留端口号以便排查连通性）。

---

## 7. 1.0 正式版发布前维护者签核检查表

本表已由维护者 **JIANYU TANG** 在切出 `v1.0.0` 标签前逐项确认并签核：

| # | 签核项 | 核查依据 | 状态 |
| --- | --- | --- | --- |
| 1 | **不分发游戏文件**：确认仓库、`tests/fixtures/`、构建工作流与三平台发布压缩包不包含任何 Minecraft 客户端 JAR、官方纹理/音效或专有库文件。 | 本文第 1 节、`src-tauri/tauri.conf.json` | [x] 已签核（2026-12-10） |
| 2 | **无官方商标与素材**：确认应用图标、内置亮暗背景及种子地图 22 枚像素结构图标均为原创或兼容开源图标，未使用任何 Mojang / Microsoft Logo 或官方贴图；Seed Atlas 原生组件已剔除 `terrain_splines.h`。 | 本文第 2.1、4.8 节 | [x] 已签核（2026-12-10） |
| 3 | **产品命名商标风险确认**：确认中文名「糖块启动器」、默认二进制/窗口名 `TMCL` 与英文全称「The MineCraft Launcher」（含 `MineCraft` 字样）的对外发布命名策略及商标风险评估结论。 | 本文第 2.2 节、`AGENTS.md` §15 | [x] 已签核（2026-12-10） |
| 4 | **非官方声明与离线模式标注**：确认 `README.md`、关于页、设置页、安装包元数据与双语用户手册均已注明“非官方启动器，与 Mojang Studios、Microsoft 无关”，离线账号均已标注“仅限本地测试”并默认引导正版登录。 | 本文第 3 节 | [x] 已签核（2026-12-10） |
| 5 | **第三方服务条款复核**：确认 Microsoft OAuth、Modrinth、CurseForge（API 零落盘、CDN 带 key、确认整合包受限文件回退策略及 MCIM UA 白名单事项）、BMCLAPI（界面署名）、SakuraFrp（官方服务条款人工复核完成）、EasyTier（LGPL-3.0 独立子进程）与 `authlib-injector` 均符合对应条款。 | 本文第 4 节、`docs/research/sakurafrp.md` §2 | [x] 已签核（2026-12-10） |
| 6 | **开源许可证与第三方声明完整**：确认 `cargo deny --locked check`、`gitleaks` 通过，且本次发布依赖锁定后已重新执行 `pnpm gen:licenses` 更新关于页 `third-party-licenses.json`。 | 本文第 5 节、`deny.toml` | [x] 已签核（2026-12-10） |
| 7 | **隐私说明与脱敏有效**：确认无任何遥测/自动上报代码，且运行日志、崩溃分析面板与 `.zip` 诊断包导出的脱敏测试全部通过。 | 本文第 6 节 | [x] 已签核（2026-12-10） |
| 8 | **代码签名与分发形态核查**：SignPath.io 代码签名仍在申请中，`v1.0.0` 采用三平台免安装便携压缩包（Portable ZIP）发布并在发布页公开 SHA-256 校验值；`M3-04` 自动更新已排至 `v1.0.0` 之后实施，`v1.0.0` 无需配置 `TAURI_SIGNING_PRIVATE_KEY`。 | `docs/CODE_SIGNING.md`、`PLAN.md` M3-04 | [x] 已签核（2026-12-10） |
| 9 | **公测门槛 G3 收敛与文档齐备**：确认连续两个 Beta 版本无新增 P0/P1 缺陷（所有 P1/P2 模块已完成或明确延期），中英双语用户手册、`README.md` 与版本号已同步至 `1.0.0`，准予推送 `v1.0.0` tag。 | `PLAN.md` G3 & M3-07 | [x] 已签核（2026-12-10） |

- **维护者签核人**：`JIANYU TANG`（[@Jack-TJY](https://github.com/Jack-TJY)）
- **签核日期**：`2026-12-10`
