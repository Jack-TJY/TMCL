# 常见问题、崩溃排查与诊断信息导出

[← 上一篇：多人联机与种子地图](multiplayer-and-seed-map.md) · [返回总览](README.md) · [English](../en-US/troubleshooting-and-diagnostics.md)

当游戏启动失败、中途异常崩溃或遇到网络与功能疑问时，可参考本文定位常见原因、使用独立游戏日志窗口排查，或一键导出脱敏诊断信息包提交反馈。

## 1. 常见启动与运行问题排查

TMCL 内置崩溃与异常规则分析器，并结合结构化错误码提示原因。以下是最高频的问题及解决办法：

### Java 版本或架构不匹配（`UnsupportedClassVersionError` / `ClassCastException` / `JAVA_*`）

- **现象**：启动报错 `UnsupportedClassVersionError`（用低版本 Java 启动了高版本游戏或高版本编译的 Mod），或在旧版 Forge（如 `1.12.2`）时报 `AppClassLoader cannot be cast to URLClassLoader`（误用了 Java 9+），或提示 `JAVA_ARCH_MISMATCH`（安装了 32 位 Java）。
- **解决**：打开实例的 **详情与设置 → Java**，将模式改回 **自动选择** 并保存，让 TMCL 自动匹配或下载对应 64 位 Java（`1.16.5` 及以前用 Java 8，`1.17` 用 Java 16，`1.18–1.20.4` 用 Java 17，`1.20.5+` / `26.x` 用 Java 21+）。

### 内存不足（`OutOfMemoryError` / Native Memory Allocation Failed）

- **现象**：游戏加载大量模组、高清材质或光影时崩溃，日志出现 `java.lang.OutOfMemoryError: Java heap space`、`GC overhead limit exceeded`、`Metaspace` 或 `Native memory allocation (malloc) failed`。
- **解决**：
  - 若报 `Java heap space`：打开实例 **详情与设置 → 内存**（或 **设置 → 游戏**），适当调高 **最大内存**（例如原版 `2048–4096` MiB，中大型整合包建议 `6144–8192` MiB）。
  - 若报 `Native memory allocation failed`（系统物理内存或虚拟内存耗尽）：反而说明分配给 JVM 的最大内存超过了电脑剩余可用物理内存，请适当**调低**实例最大内存、关闭后台占用大户，或在操作系统中开启自动管理分页文件（虚拟内存）。

### 缺少必需前置模组（如缺少 Fabric API）

- **现象**：日志中出现 `Mod resolution failed`、`Missing or unsupported mandatory dependencies`，或运行中抛出 `NoClassDefFoundError: net/fabricmc/fabric/api/...`。
- **解决**：打开该实例的 **资源管理 → 浏览与安装**，搜索缺失的前置模组（例如在 Fabric 实例中搜索并安装 **Fabric API**）或升级过旧的前置版本。通过 TMCL 在线安装模组时会自动解析并附带必需前置，尽量优先通过内置资源浏览器安装。

### 重复或冲突的 Mod（`DuplicateModsFoundException` / `MixinApplyError`）

- **现象**：启动阶段报 `DuplicateModsFoundException`（同一 Mod 装了两个不同版本文件）、Fabric 提示 `is incompatible with / breaks`，或出现 `MixinApplyError` / `InjectionError`。
- **解决**：进入实例的 **资源管理 → 已安装**，检查并删除重复的旧版 Mod，或在列表中将疑似冲突的 Mod 点击 **禁用**（追加 `.disabled` 后缀）二分排查；同时检查是否把 Forge 模组误放进了 Fabric 实例（或反之）。

### 显卡驱动崩溃与 OpenGL / GLFW 65542 / 65543 错误

- **现象**：弹窗或日志出现 `GLFW error 65542: WGL: The driver does not appear to support OpenGL`、`GLFW error 65543`（OpenGL 上下文版本不满足要求），或在驱动动态库（如 `nvoglv64.dll`、`atio6axx.dll`、`ig*icd64.dll`）处触发 `EXCEPTION_ACCESS_VIOLATION`。
- **解决**：
  1. 前往 NVIDIA、AMD 或 Intel 官网下载并更新最新的正式版显卡驱动（避免使用 Windows Update 自带的基础显示适配器驱动）。
  2. 双显卡笔记本请在系统“图形设置”或显卡控制面板中，将 TMCL 使用的 `javaw.exe`（位于 `tmcl-data/java/` 或你指定的 JDK 路径下）强制指定为**高性能独立显卡**。
  3. 若安装了光影或渲染优化 Mod（如 Sodium / Iris / VulkanMod / OptiFine）后才出现该崩溃，请先禁用对应 Mod 或更新至最新版。

### 下载超时或校验失败（`NET_TIMEOUT` / `NET_CONNECT` / `NET_HASH_MISMATCH`）

- **现象**：下载游戏版本、Java 或加载器依赖库时速度极慢、频繁超时或停滞。
- **解决**：前往 **设置 → 下载**，将 **下载源** 切换为 **自动** 或 **BMCLAPI 镜像**（海外用户若连国内镜像慢，可切换为 **官方源**），并将 **同时下载数** 调整为 `8–16` 后在任务中心点击 **重试**。

### 安装目录无写权限（`COMMON_DATA_DIR_UNAVAILABLE`）

- **现象**：启动 TMCL 时提示无法访问数据目录 `tmcl-data`。
- **原因与解决**：TMCL 固定在可执行文件旁（macOS 为 `TMCL.app` 同级目录，Linux `.AppImage` 为镜像文件同级目录）读写 `tmcl-data/`。如果你把 Windows 版手动装进了 `C:\Program Files` 等受系统保护的只读目录，普通用户权限将无法写入。请将 TMCL 重新安装或移动到当前用户有完整读写权限的文件夹（如用户目录或 `D:\Games\TMCL`）。

### 为什么界面里看不到 CurseForge 来源？

- **原因**：CurseForge 官方条款禁止将 API Key 明文写进开源代码仓库，必须在编译打包时通过环境变量 `TMCL_CURSEFORGE_API_KEY` 注入。
- **说明**：官方正式构建已注入密钥，可正常搜索和下载 CurseForge 资源与整合包；如果你下载的是 PR 自动测试产物或自己从源码编译且未提供密钥，TMCL 会自动隐藏所有 CurseForge 标签页以避免报错，Modrinth 与本地 `.mrpack` / `.zip` 整合包导入不受影响。

## 2. 独立游戏日志窗口

游戏运行期间出现异常，或崩溃弹窗提示 **“`<实例名>`”崩溃了** 时，点击弹窗上的 **查看日志**（或在 **实例** 页点击对应实例的 **游戏日志**），即可打开独立的游戏日志窗口：

- **实时流与状态**：顶部实时显示实例当前状态（**启动中**、**运行中**、**已退出**、**已崩溃** 及退出码）与已捕获行数。
- **关键字过滤**：在 **搜索日志** 输入框中输入 `ERROR`、`Exception`、`Mixin` 或特定 Mod ID，即可实时筛选匹配行（显示 `匹配行数 / 总行数`）。
- **复制与保存**：点击 **复制** 将日志复制到剪贴板，或点击 **导出** 将完整游戏日志保存为本地文本文件（日志中的 `--accessToken` 等敏感启动参数已自动替换为 `***`）。
- **强制结束进程**：当游戏窗口假死无响应（未响应）时，可在游戏日志窗口直接点击 **强制结束**，干净终止对应的 Java 游戏进程。

## 3. 导出脱敏诊断信息（提交 Bug 反馈）

如果你发现了 TMCL 本身的缺陷（例如启动器功能异常、P2P 联机连不上、下载器报错），在前往 GitHub 提交 Bug Issue 前，建议导出官方诊断包：

1. 打开左侧导航底部的 **设置**，找到 **存储**（或诊断区域）下的 **导出诊断信息**。
2. 点击 **导出**，选择保存位置，生成一份 `.zip` 诊断信息压缩包。

### 诊断包内包含什么？

- `system.json`：TMCL 版本号、操作系统版本、CPU 架构与线程数、WebView 版本、微软登录与 CurseForge 启用状态等。
- `config.json`：当前的启动器设置。
- `java.json`：本机探测到的 Java 版本、架构与供应商列表。
- `accounts.json` 与 `instances.json`：账号类型概况（不含任何令牌）与各实例的 `instance.json` 配置快照。
- `logs/tmcl.<日期>.log`：最近 7 天的启动器运行日志。
- `p2p/easytier.log` 与 `p2p/easytier.old.log`：最近两次 P2P 联机组件日志（若使用过直连联机）。

### 自动隐私脱敏保护

导出写入 `.zip` 前，TMCL 的 `Scrubber` 脱敏器会对包内**所有文件**执行严格清洗：

- 所有登录令牌（`access_token`、`refresh_token`、`Authorization`、`x-api-key`、网络密钥）一律替换为 `***`；
- 你的游戏玩家名、玩家 UUID、内部账号 ID 自动替换为匿名占位标签（如 `<player-1>`、`<uuid-1>`、`<account-1>`）；
- 你的操作系统登录用户名、用户主目录路径、计算机主机名与邮箱地址自动替换为 `<user>`、`<home>`、`<hostname>` 等脱敏标记；
- `p2p/easytier*.log` 中的所有 IPv4 / IPv6 公网与内网地址自动替换为 `<ip>`（仅保留端口号如 `<ip>:11010` 供排查连通性）。

尽管已完成自动化脱敏，提交到公开 GitHub Issue 前你仍可解压浏览确认，随后将该 `.zip` 附件连同复现步骤一并附上，帮助开发者快速定位问题。
