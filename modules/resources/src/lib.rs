//! tmcl-resources：Modrinth / CurseForge 客户端、资源浏览、整合包。
//!
//! 功能模块 crate，只依赖 `core/*`，不依赖 `tauri`，见 `docs/PLAN.md` 第 2 节。
//!
//! - [`modrinth`]：Modrinth API v2 客户端，含按文件哈希查询与更新检查，遵守速率限制。
//! - [`curseforge`]：CurseForge API v1 客户端，key 在构建期注入，没有 key 时整体隐藏。
//! - [`browse`]：按实例的游戏版本与加载器统一搜索 mod、资源包、光影、数据包。
//! - [`deps`]：递归解析必需前置，安装前检查不兼容。
//! - [`fabric_api`]：安装 Fabric 加载器时一同安装匹配的 Fabric API。
//! - [`install`]：生成安装计划并下载到实例的对应目录（Modrinth 或 CurseForge）。
//! - [`merged`]：合并 Modrinth 与 CurseForge 的资源搜索。
//! - [`modpack`]：Modrinth 整合包（`.mrpack`）安装为新实例，或把实例导出为 `.mrpack`。
//! - [`update`]：已安装资源的列表、启用/禁用、删除、检查更新与更新。

pub mod browse;
mod cf_install;
mod cross;
pub mod curseforge;
pub mod deps;
pub mod fabric_api;
mod gzip;
pub mod install;
pub mod merged;
pub mod modpack;
pub mod modrinth;
pub mod update;

pub use browse::{
    BrowseQuery, InstanceTarget, ResourceChannel, ResourceHit, ResourceKind, ResourcePage,
    ResourcePlatform, ResourceRef, ResourceSort, ResourceTarget, ResourceVersion,
};
pub use curseforge::SortOrder;
pub use deps::{Conflict, InstalledVersion, Resolution, Resolved, UnavailableDependency};
pub use install::{InstallPlan, InstallRequest, PlannedFile, ResourceInstaller};
pub use modpack::{
    CurseforgeModpackFilter, ModpackArchiveFilter, ModpackCategoryOption, ModpackExport,
    ModpackFilterOptions, ModpackFormat, ModpackGameVersionOption, ModpackInfo, ModpackInstaller,
    ModpackLicenseOption, ModpackLoaderOption, ModpackSearchRequest, ModpackSort,
    ModpackSortOption, ModpackSource, ModpackVersionQuery, ModpackVersionTypeOption,
    ModrinthModpackFilter, PackKind,
};
pub use update::{
    InstalledList, InstalledResource, ResourceImportResult, ResourceImportSkip,
    ResourceImportSkipReason, ResourceManager, ResourceSource, ResourceUpdate,
};
