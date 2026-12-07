# 用户手册总览

**简体中文** | [English](../en-US/README.md)

欢迎使用 **糖块启动器（The MineCraft Launcher，TMCL）**。TMCL 是一款跨平台、界面现代化的 **Minecraft: Java 版** 启动器，将版本下载、多实例隔离、Java 运行时自动匹配、模组与整合包管理、3D 皮肤预览、跨版本设置同步、局域网联机穿透与种子预测地图整合在同一个客户端中。

> **非官方合规声明**
>
> TMCL 是开源（GPL-3.0）的非官方 Minecraft Java 版启动器，与 Mojang Studios、Microsoft 无关。
>
> - **游戏版本范围**：TMCL **仅支持 Minecraft: Java 版**，不支持 Minecraft 基岩版（Bedrock Edition）。
> - **正版支持**：TMCL 不包含也不分发任何游戏本体文件。日常游玩与进入正版联机服务器请使用已购买游戏的微软正版账号；离线模式**仅限本地测试**。

## 支持平台

| 操作系统 | 支持版本与架构 | 安装包格式 |
| --- | --- | --- |
| Windows | Windows 10 / 11（x64） | NSIS 安装程序（`.exe`，当前用户安装） |
| macOS | macOS 10.15 Catalina 及更高版本 | 磁盘映像（`.dmg`，内含 `TMCL.app`） |
| Linux | 主流 64 位发行版（x64） | `.AppImage` 或 Debian/Ubuntu 软件包（`.deb`） |

## 目录导航

1. **[安装与首次使用](getting-started.md)**
   各平台安装步骤、`tmcl-data/` 数据目录位置与写入权限说明、首次启动语言设置、首页可拖拽栅格组件编辑、外观与窗口材质（Mica / 磨砂玻璃）、自定义背景与 `.tmcltheme` 外观方案导入导出。
2. **[账号管理](accounts.md)**
   为什么需要微软正版账号、微软设备码登录流程、外置登录（`authlib-injector` / Yggdrasil 皮肤站）配置，以及**仅限本地测试**的离线模式说明。
3. **[实例、Java 与加载器](instances-and-loaders.md)**
   下载正式版 / 快照 / 远古版本、官方源与 BMCLAPI 镜像源切换、独立实例（`instances/<id>/game/`）创建与分组管理、Java 自动探测与按版本自动匹配、内存分配、Fabric / Quilt / Forge / NeoForge 安装切换及实例导入导出。
4. **[资源浏览与整合包](resources-and-modpacks.md)**
   在线浏览与安装 Mod、资源包、光影、数据包（Modrinth 与 CurseForge）、自动解析必需前置与冲突检测、CurseForge 手动下载指引、已安装资源的启用/禁用（`.disabled`）与一键更新、独立整合包页筛选与 `.mrpack` / CurseForge `.zip` 导入导出。
5. **[皮肤管理与设置同步](personalization-and-sync.md)**
   3D 皮肤与披风实时预览（走路 / 奔跑 / 挥手动作、Steve / Alex 模型）、正版皮肤上传与披风切换、本地皮肤库与共享目录、跨版本 `options.txt` 设置与按键同步（1.12.2 LWJGL2 键码与 1.13+ GLFW 键名双向自动转换、差异预览、自动备份与撤销）。
6. **[多人联机与种子地图](multiplayer-and-seed-map.md)**
   局域网开放世界后的「直连」（基于 EasyTier 与 Scaffolding 协议，生成 `U/NNNN-NNNN-SSSS-SSSS` 房间码，与 HMCL / PCL-CE / 陶瓦联机互通）与「樱花穿透（SakuraFrp）」TCP 隧道建房，以及离线主世界 / 下界 / 末地生物群系与结构种子地图。
7. **[常见问题、崩溃排查与诊断信息导出](troubleshooting-and-diagnostics.md)**
   常见报错与崩溃原因（Java 版本不匹配、内存溢出 OOM、缺少前置、Mod 冲突、显卡驱动与 GLFW 65542/65543、目录权限 `COMMON_DATA_DIR_UNAVAILABLE`、无密钥构建隐藏 CurseForge 等）、独立游戏日志窗口与脱敏诊断信息包（`.zip`）导出。
