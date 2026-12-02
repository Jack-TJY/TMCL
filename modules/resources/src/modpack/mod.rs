//! 整合包：读取 Modrinth `.mrpack` 或 CurseForge 整合包 zip 并安装为新实例，或把实例导出为 `.mrpack`。
//!
//! - [`mrpack`]：解析与校验 `modrinth.index.json`，解压 `overrides/`；
//! - [`detect`]：按 zip 内容识别包类型（整合包、TMCL 实例包或其他启动器的实例）；
//! - [`curseforge`]：解析 CurseForge `manifest.json`，按 API 查出下载地址，列出需手动下载的文件；
//! - [`export`]：把实例导出为 `.mrpack`，能在 Modrinth 找到的文件写成下载链接，其余放进 `overrides/`；
//! - [`install`]：新建实例、安装加载器、下载文件，失败时回滚；
//! - [`source`]：在 Modrinth 搜索整合包，把本地文件 / URL / Modrinth 版本准备成本地文件。

pub mod curseforge;
pub mod detect;
pub mod export;
pub mod filter;
pub mod install;
pub mod mrpack;
pub mod source;

pub use curseforge::{DownloadVia, Fallbacks, ManualDownload, RedirectedDownload};
pub use detect::PackKind;
pub use export::{ExportSummary, ModpackExport};
pub use filter::{
    CurseforgeModpackFilter, ModpackArchiveFilter, ModpackCategoryOption, ModpackFilterOptions,
    ModpackGameVersionOption, ModpackLicenseOption, ModpackLoaderOption, ModpackSearchRequest,
    ModpackSort, ModpackSortOption, ModpackVersionQuery, ModpackVersionTypeOption,
    ModrinthModpackFilter,
};
pub use install::{ModpackInstaller, PreparedPack};
pub use mrpack::{ModpackFormat, ModpackInfo, Mrpack, PackFile};
pub use source::{FetchedPack, ModpackSource, ResourcePlatform};
