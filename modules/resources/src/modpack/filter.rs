//! 整合包原生排序、平台筛选项元数据与共同/专属筛选条件。

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::browse::ResourcePlatform;
use crate::curseforge::{
    Category, CurseForgeModpackMeta, MAX_CATEGORY_FILTERS, MAX_LOADER_FILTERS, ModLoaderType,
    SortField, SortOrder,
};
use crate::modrinth::{ModpackTags, SearchIndex};

/// CurseForge 游戏版本组中代表加载器列表的分组短名（`id = 68441`）。
const CF_MODLOADER_SLUG: &str = "modloader";

/// Modrinth 整合包可用的 `environment` facet 取值（2026-12-01 实测核验）。
pub const MODRINTH_ENVIRONMENTS: &[&str] = &[
    "client_only",
    "client_and_server",
    "client_only_server_optional",
    "singleplayer_only",
    "server_only",
    "client_or_server",
    "client_or_server_prefers_both",
    "server_only_client_optional",
    "dedicated_server_only",
    "unknown",
];

/// Modrinth 整合包可用的内容披露（`disclosure_types`）取值（不含单独控制的 `archived`）。
pub const MODRINTH_DISCLOSURE_TYPES: &[&str] = &[
    "advertisements",
    "ai_content",
    "ai_content_assets",
    "ai_content_code",
    "ai_content_text",
    "derivative_work",
    "epilepsy_triggers",
    "paid_features",
    "system_interactions",
    "telemetry",
    "telemetry_always_active",
    "telemetry_opt_in",
];

/// 整合包搜索排序字段（覆盖 Modrinth 原生 5 项与 CurseForge 实测有效的 10 项）。
///
/// CurseForge 官方共 12 个 `SortField`，经对 `gameId=432, classId=4471` 真机核验（2026-12-01）：
/// - `9 EarlyAccess` 在整合包品类下无独立数据，`desc`/`asc` 结果与 `2 Popularity` 完全一致；
/// - `12 Rating` 在整合包品类下无评分数据（`rating` 为空、`thumbsUpCount` 为 0），`desc`/`asc` 顺序不变。
///
/// 因此不向界面提供这两项无效字段。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum ModpackSort {
    /// Modrinth：相关度（默认）。
    #[default]
    Relevance,
    /// Modrinth：下载量（亦兼容旧版 CurseForge 调用，映射为 `TotalDownloads`）。
    Downloads,
    /// Modrinth：关注数（旧版 CurseForge 调用映射为 `Popularity`）。
    Follows,
    /// Modrinth：发布时间（旧版 CurseForge 调用映射为 `ReleasedDate`）。
    Newest,
    /// Modrinth：更新时间（旧版 CurseForge 调用映射为 `LastUpdated`）。
    Updated,
    /// CurseForge（1）：精选（默认）。
    Featured,
    /// CurseForge（2）：热度。
    Popularity,
    /// CurseForge（3）：最近更新。
    LastUpdated,
    /// CurseForge（4）：名称。
    Name,
    /// CurseForge（5）：作者。
    Author,
    /// CurseForge（6）：总下载量。
    TotalDownloads,
    /// CurseForge（7）：主分类名称。
    Category,
    /// CurseForge（8）：游戏版本。
    GameVersion,
    /// CurseForge（10）：精选发布。
    FeaturedReleased,
    /// CurseForge（11）：首次发布时间。
    ReleasedDate,
}

impl ModpackSort {
    /// 转换为 Modrinth 搜索的 `index` 参数。
    pub fn modrinth_index(self) -> SearchIndex {
        match self {
            Self::Downloads | Self::TotalDownloads => SearchIndex::Downloads,
            Self::Follows => SearchIndex::Follows,
            Self::Newest | Self::ReleasedDate | Self::FeaturedReleased => SearchIndex::Newest,
            Self::Updated | Self::LastUpdated => SearchIndex::Updated,
            Self::Relevance
            | Self::Featured
            | Self::Popularity
            | Self::Name
            | Self::Author
            | Self::Category
            | Self::GameVersion => SearchIndex::Relevance,
        }
    }

    /// 转换为 CurseForge 搜索的 `sortField` 参数。
    pub fn curseforge_field(self) -> SortField {
        match self {
            Self::Featured | Self::Relevance => SortField::Featured,
            Self::Popularity | Self::Follows => SortField::Popularity,
            Self::LastUpdated | Self::Updated => SortField::LastUpdated,
            Self::Name => SortField::Name,
            Self::Author => SortField::Author,
            Self::TotalDownloads | Self::Downloads => SortField::TotalDownloads,
            Self::Category => SortField::Category,
            Self::GameVersion => SortField::GameVersion,
            Self::FeaturedReleased => SortField::FeaturedReleased,
            Self::ReleasedDate | Self::Newest => SortField::ReleasedDate,
        }
    }

    /// 该排序字段的默认方向。
    pub fn default_order(self) -> SortOrder {
        match self {
            Self::Name | Self::Author | Self::Category => SortOrder::Asc,
            _ => SortOrder::Desc,
        }
    }

    /// 在 CurseForge 上实际生效的方向；精选与精选发布仅降序具备实际业务语义。
    pub fn resolve_curseforge_order(self, requested: Option<SortOrder>) -> SortOrder {
        match self {
            Self::Featured | Self::FeaturedReleased | Self::Relevance => SortOrder::Desc,
            _ => requested.unwrap_or_else(|| self.default_order()),
        }
    }

    /// Modrinth 整合包可用的原生排序选项（平台不支持自定义升降序，`orders` 为空）。
    pub fn modrinth_options() -> Vec<ModpackSortOption> {
        [
            Self::Relevance,
            Self::Downloads,
            Self::Follows,
            Self::Newest,
            Self::Updated,
        ]
        .into_iter()
        .map(|value| ModpackSortOption {
            value,
            default_order: SortOrder::Desc,
            orders: Vec::new(),
        })
        .collect()
    }

    /// CurseForge 整合包实测有效的 10 个原生排序选项及其可用方向。
    pub fn curseforge_options() -> Vec<ModpackSortOption> {
        [
            Self::Featured,
            Self::Popularity,
            Self::TotalDownloads,
            Self::LastUpdated,
            Self::ReleasedDate,
            Self::FeaturedReleased,
            Self::GameVersion,
            Self::Name,
            Self::Author,
            Self::Category,
        ]
        .into_iter()
        .map(|value| {
            let default_order = value.default_order();
            let orders = match value {
                Self::Featured | Self::FeaturedReleased => vec![SortOrder::Desc],
                Self::Name | Self::Author | Self::Category => {
                    vec![SortOrder::Asc, SortOrder::Desc]
                }
                _ => vec![SortOrder::Desc, SortOrder::Asc],
            };
            ModpackSortOption {
                value,
                default_order,
                orders,
            }
        })
        .collect()
    }
}

/// 平台支持的一个原生排序选项。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
pub struct ModpackSortOption {
    /// 排序字段枚举值。
    pub value: ModpackSort,
    /// 默认排序方向。
    pub default_order: SortOrder,
    /// 可切换的排序方向；为空（如 Modrinth）或单元素（如精选）表示不可切换升降序。
    pub orders: Vec<SortOrder>,
}

/// Modrinth 归档项目筛选模式（实测 Modrinth 搜索默认包含归档项目）。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
pub enum ModpackArchiveFilter {
    /// 包含归档与未归档项目（Modrinth 平台默认行为）。
    #[default]
    Include,
    /// 排除归档项目（`disclosure_types!=archived`）。
    Exclude,
    /// 仅看归档项目（`disclosure_types:archived`）。
    Only,
}

impl ModpackArchiveFilter {
    /// 映射为 `modrinth::SearchQuery::archived`。
    pub fn as_query_flag(self) -> Option<bool> {
        match self {
            Self::Include => None,
            Self::Exclude => Some(false),
            Self::Only => Some(true),
        }
    }
}

/// Modrinth 整合包专属筛选条件。
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
pub struct ModrinthModpackFilter {
    /// 运行环境（`environment:<v>`，多选为“或”）。
    #[serde(default)]
    #[ts(optional)]
    pub environments: Option<Vec<String>>,
    /// 开源状态（`open_source:true` / `false`）。
    #[serde(default)]
    #[ts(optional)]
    pub open_source: Option<bool>,
    /// 许可证 SPDX 短名（`license:<id>`，多选为“或”）。
    #[serde(default)]
    #[ts(optional)]
    pub licenses: Option<Vec<String>>,
    /// 内容披露标识（`disclosure_types:<v>`，多选为“或”）。
    #[serde(default)]
    #[ts(optional)]
    pub disclosure_types: Option<Vec<String>>,
    /// 归档状态筛选（默认 `include`）。
    #[serde(default)]
    #[ts(optional)]
    pub archived: Option<ModpackArchiveFilter>,
}

/// CurseForge 整合包专属筛选条件。
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
pub struct CurseforgeModpackFilter {
    /// 游戏版本分组 ID（`gameVersionTypeId`）。
    #[serde(default)]
    #[ts(optional)]
    pub game_version_type_id: Option<u32>,
    /// 分类 ID（`categoryId` / `categoryIds`，多选为“且”，最多 10 项）。
    #[serde(default)]
    #[ts(optional)]
    pub category_ids: Option<Vec<u32>>,
    /// 精确项目短名（`slug`）。
    #[serde(default)]
    #[ts(optional)]
    pub slug: Option<String>,
    /// 作者用户 ID（`authorId`）。
    #[serde(default)]
    #[ts(optional)]
    pub author_id: Option<u32>,
    /// 主要作者用户 ID（`primaryAuthorId`）。
    #[serde(default)]
    #[ts(optional)]
    pub primary_author_id: Option<u32>,
    /// 精确项目 ID（单个；由于 `/mods/search` 忽略 `modId`，将走 `/mods/{id}` 并校验 `classId=4471`）。
    #[serde(default)]
    #[ts(optional)]
    pub project_id: Option<u32>,
    /// 精确项目 ID 列表（多个走 `POST /mods` 并校验 `classId=4471`）。
    #[serde(default)]
    #[ts(optional)]
    pub project_ids: Option<Vec<u32>>,
}

/// 游戏版本筛选项。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
pub struct ModpackGameVersionOption {
    /// 版本号（如 `1.20.1`）。
    pub version: String,
    /// 版本类型（`release`、`snapshot`、`beta`、`alpha`）。
    pub version_type: String,
    /// 是否为主要正式版本。
    pub major: bool,
    /// 所属 CurseForge 版本组 ID（仅 CurseForge 有值）。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub version_type_id: Option<u32>,
}

/// CurseForge 游戏版本组筛选项（`gameVersionTypeId`）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
pub struct ModpackVersionTypeOption {
    /// 版本组 ID。
    pub id: u32,
    /// 显示名称（如 `Minecraft 1.20`）。
    pub name: String,
    /// 短名（如 `minecraft-1-20`）。
    pub slug: String,
}

/// 加载器筛选项。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
pub struct ModpackLoaderOption {
    /// 查询标识（小写，如 `fabric`、`forge`、`neoforge`、`quilt`）。
    pub id: String,
    /// 显示名称（如 `Fabric`）。
    pub name: String,
}

/// 分类筛选项。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
pub struct ModpackCategoryOption {
    /// 查询标识：Modrinth 为分类名（如 `adventure`），CurseForge 为十进制分类 ID（如 `"4475"`）。
    pub id: String,
    /// 显示名称。
    pub name: String,
    /// 短名。
    pub slug: String,
    /// 分组标题（仅 Modrinth 有值，如 `categories`）。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub header: Option<String>,
}

/// 许可证筛选项（Modrinth）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
pub struct ModpackLicenseOption {
    /// SPDX 短标识（如 `MIT`）。
    pub id: String,
    /// 许可证全称。
    pub name: String,
}

/// `resources_modpack_filters` 返回的平台原生排序与筛选项元数据。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
pub struct ModpackFilterOptions {
    /// 对应平台。
    pub platform: ResourcePlatform,
    /// 原生排序选项（仅含实测有效的字段及方向）。
    pub sorts: Vec<ModpackSortOption>,
    /// 可选游戏版本（从新到旧）。
    pub game_versions: Vec<ModpackGameVersionOption>,
    /// 游戏版本分组（CurseForge 专属；Modrinth 为空）。
    pub version_types: Vec<ModpackVersionTypeOption>,
    /// 整合包适用的加载器。
    pub loaders: Vec<ModpackLoaderOption>,
    /// 整合包分类。
    pub categories: Vec<ModpackCategoryOption>,
    /// 运行环境选项（Modrinth 专属；CurseForge 为空）。
    pub environments: Vec<String>,
    /// 许可证选项（Modrinth 专属；CurseForge 为空）。
    pub licenses: Vec<ModpackLicenseOption>,
    /// 内容披露选项（Modrinth 专属，不含 `archived`；CurseForge 为空）。
    pub disclosure_types: Vec<String>,
    /// 加载器多选上限（CurseForge 为 5；Modrinth 不限，为 `None`）。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub max_loaders: Option<u32>,
    /// 分类多选上限（CurseForge 为 10；Modrinth 不限，为 `None`）。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub max_categories: Option<u32>,
}

/// 整合包搜索请求（供 `modpack::source` 执行平台查询）。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ModpackSearchRequest {
    /// 关键词。
    pub query: String,
    /// 游戏版本列表（多选“或”）。
    pub game_versions: Vec<String>,
    /// 加载器列表（多选“或”）。
    pub loaders: Vec<String>,
    /// 分类列表（多选“且”）。
    pub categories: Vec<String>,
    /// 排序字段。
    pub sort: Option<ModpackSort>,
    /// 排序方向（CurseForge 支持时生效）。
    pub sort_order: Option<SortOrder>,
    /// 分页偏移。
    pub offset: u32,
    /// 每页条数（0 为默认 20）。
    pub limit: u32,
    /// Modrinth 专属筛选。
    pub modrinth: ModrinthModpackFilter,
    /// CurseForge 专属筛选。
    pub curseforge: CurseforgeModpackFilter,
}

/// 选包后列出可安装文件版本时继承的过滤条件。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ModpackVersionQuery {
    /// 允许的游戏版本（为空表示不限）。
    pub game_versions: Vec<String>,
    /// 允许的加载器（小写，为空表示不限）。
    pub loaders: Vec<String>,
}

/// 去重并剔除空白字符串，保持原有顺序。
pub fn clean_strings(items: impl IntoIterator<Item = String>) -> Vec<String> {
    let mut out = Vec::new();
    for raw in items {
        let trimmed = raw.trim();
        if !trimmed.is_empty() && !out.iter().any(|s| s == trimmed) {
            out.push(trimmed.to_owned());
        }
    }
    out
}

/// 由 Modrinth 标签构建整合包筛选项元数据。
pub fn build_modrinth_options(tags: ModpackTags) -> ModpackFilterOptions {
    let game_versions = tags
        .game_versions
        .into_iter()
        .map(|g| ModpackGameVersionOption {
            version: g.version,
            version_type: g.version_type,
            major: g.major,
            version_type_id: None,
        })
        .collect();
    let loaders = tags
        .loaders
        .into_iter()
        .filter(|l| l.supported_project_types.iter().any(|t| t == "modpack"))
        .map(|l| {
            let name = display_loader_name(&l.name);
            ModpackLoaderOption { id: l.name, name }
        })
        .collect();
    let categories = tags
        .categories
        .into_iter()
        .filter(|c| c.project_type == "modpack")
        .map(|c| ModpackCategoryOption {
            id: c.name.clone(),
            slug: c.name.clone(),
            name: c.name,
            header: (!c.header.is_empty()).then_some(c.header),
        })
        .collect();
    let licenses = tags
        .licenses
        .into_iter()
        .map(|l| ModpackLicenseOption {
            id: l.short,
            name: l.name,
        })
        .collect();
    ModpackFilterOptions {
        platform: ResourcePlatform::Modrinth,
        sorts: ModpackSort::modrinth_options(),
        game_versions,
        version_types: Vec::new(),
        loaders,
        categories,
        environments: MODRINTH_ENVIRONMENTS
            .iter()
            .map(|s| (*s).to_owned())
            .collect(),
        licenses,
        disclosure_types: MODRINTH_DISCLOSURE_TYPES
            .iter()
            .map(|s| (*s).to_owned())
            .collect(),
        max_loaders: None,
        max_categories: None,
    }
}

/// 由 CurseForge 分类、版本组与版本列表构建整合包筛选项元数据。
pub fn build_curseforge_options(meta: CurseForgeModpackMeta) -> ModpackFilterOptions {
    let modloader_type_id = meta
        .version_types
        .iter()
        .find(|vt| vt.slug.eq_ignore_ascii_case(CF_MODLOADER_SLUG))
        .map(|vt| vt.id);

    let mut mc_types: Vec<_> = meta
        .version_types
        .into_iter()
        .filter(|vt| vt.is_syncable && vt.status == 1 && vt.slug.starts_with("minecraft-"))
        .collect();
    mc_types.sort_by_key(|vt| std::cmp::Reverse(version_sort_key(&vt.slug, &vt.name)));

    let mut game_versions = Vec::new();
    for vt in &mc_types {
        if let Some(group) = meta.versions_by_type.iter().find(|g| g.type_id == vt.id) {
            let mut vers = clean_strings(group.versions.clone());
            vers.sort_by_key(|v| std::cmp::Reverse(version_sort_key(&vt.slug, v)));
            for v in vers {
                if game_versions
                    .iter()
                    .any(|existing: &ModpackGameVersionOption| existing.version == v)
                {
                    continue;
                }
                let (version_type, major) = classify_cf_version(&vt.slug, &v);
                game_versions.push(ModpackGameVersionOption {
                    version: v,
                    version_type: version_type.to_owned(),
                    major,
                    version_type_id: Some(vt.id),
                });
            }
        }
    }

    let version_types = mc_types
        .into_iter()
        .map(|vt| ModpackVersionTypeOption {
            id: vt.id,
            name: vt.name,
            slug: vt.slug,
        })
        .collect();

    let loaders = extract_cf_loaders(&meta.versions_by_type, modloader_type_id);
    let categories = meta
        .categories
        .into_iter()
        .filter(is_modpack_subcategory)
        .map(|c| ModpackCategoryOption {
            id: c.id.to_string(),
            name: c.name,
            slug: c.slug,
            header: None,
        })
        .collect();

    ModpackFilterOptions {
        platform: ResourcePlatform::Curseforge,
        sorts: ModpackSort::curseforge_options(),
        game_versions,
        version_types,
        loaders,
        categories,
        environments: Vec::new(),
        licenses: Vec::new(),
        disclosure_types: Vec::new(),
        max_loaders: Some(MAX_LOADER_FILTERS as u32),
        max_categories: Some(MAX_CATEGORY_FILTERS as u32),
    }
}

fn is_modpack_subcategory(c: &Category) -> bool {
    !c.is_class.unwrap_or(false) && c.id != 4471
}

fn extract_cf_loaders(
    groups: &[crate::curseforge::GameVersionsByType],
    modloader_type_id: Option<u32>,
) -> Vec<ModpackLoaderOption> {
    let mut found = Vec::new();
    if let Some(id) = modloader_type_id
        && let Some(group) = groups.iter().find(|g| g.type_id == id)
    {
        for label in &group.versions {
            if let Some(loader) = ModLoaderType::from_label(label)
                && let Some(id_str) = loader.as_loader_str()
                && !found.iter().any(|o: &ModpackLoaderOption| o.id == id_str)
            {
                found.push(ModpackLoaderOption {
                    id: id_str.to_owned(),
                    name: display_loader_name(id_str),
                });
            }
        }
    }
    if found.is_empty() {
        for id_str in ["forge", "neoforge", "fabric", "quilt"] {
            found.push(ModpackLoaderOption {
                id: id_str.to_owned(),
                name: display_loader_name(id_str),
            });
        }
    }
    found
}

/// 加载器标准显示名。
pub fn display_loader_name(id: &str) -> String {
    match id {
        "fabric" => "Fabric".to_owned(),
        "forge" => "Forge".to_owned(),
        "neoforge" => "NeoForge".to_owned(),
        "quilt" => "Quilt".to_owned(),
        "liteloader" => "LiteLoader".to_owned(),
        "cauldron" => "Cauldron".to_owned(),
        other => other.to_owned(),
    }
}

/// 解析加载器标识为 CurseForge `ModLoaderType`（兼容大小写，含旧版 Cauldron / LiteLoader）。
pub fn parse_curseforge_loader(name: &str) -> Option<ModLoaderType> {
    match name.trim().to_ascii_lowercase().as_str() {
        "forge" => Some(ModLoaderType::Forge),
        "cauldron" => Some(ModLoaderType::Cauldron),
        "liteloader" => Some(ModLoaderType::LiteLoader),
        "fabric" => Some(ModLoaderType::Fabric),
        "quilt" => Some(ModLoaderType::Quilt),
        "neoforge" => Some(ModLoaderType::NeoForge),
        _ => None,
    }
}

fn classify_cf_version(group_slug: &str, version: &str) -> (&'static str, bool) {
    let lower = version.to_ascii_lowercase();
    if lower.contains("snapshot") || lower.contains("-pre") || lower.contains("-rc") {
        ("snapshot", false)
    } else if lower.starts_with("beta") || group_slug.contains("beta") {
        ("beta", false)
    } else if lower.starts_with("alpha") || group_slug.contains("alpha") {
        ("alpha", false)
    } else {
        ("release", true)
    }
}

/// 用于把 Minecraft 版本从新到旧排序的比较键：正式版分组优先于快照与 Beta，版本号按数值段比较。
fn version_sort_key(group_slug: &str, text: &str) -> (u8, Vec<u32>, u8) {
    let lower = text.to_ascii_lowercase();
    let group_tier = if group_slug.contains("beta")
        || lower.starts_with("beta")
        || group_slug.contains("alpha")
        || lower.starts_with("alpha")
    {
        0
    } else if group_slug.contains("snapshot") {
        1
    } else {
        2
    };
    let release_tier =
        if lower.contains("snapshot") || lower.contains("-pre") || lower.contains("-rc") {
            0
        } else {
            1
        };
    let nums: Vec<u32> = text
        .split(|c: char| !c.is_ascii_digit())
        .filter(|s| !s.is_empty())
        .filter_map(|s| s.parse::<u32>().ok())
        .collect();
    (group_tier, nums, release_tier)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn curseforge_sort_options_exclude_ineffective_fields() {
        let opts = ModpackSort::curseforge_options();
        assert_eq!(opts.len(), 10);
        // 确认精选与精选发布仅暴露 desc，其余 8 项同时暴露升序和降序。
        let featured = opts
            .iter()
            .find(|o| o.value == ModpackSort::Featured)
            .unwrap();
        assert_eq!(featured.orders, vec![SortOrder::Desc]);
        let feat_rel = opts
            .iter()
            .find(|o| o.value == ModpackSort::FeaturedReleased)
            .unwrap();
        assert_eq!(feat_rel.orders, vec![SortOrder::Desc]);
        let name = opts.iter().find(|o| o.value == ModpackSort::Name).unwrap();
        assert_eq!(name.default_order, SortOrder::Asc);
        assert_eq!(name.orders, vec![SortOrder::Asc, SortOrder::Desc]);
        assert_eq!(
            ModpackSort::Featured.resolve_curseforge_order(Some(SortOrder::Asc)),
            SortOrder::Desc
        );
        assert_eq!(
            ModpackSort::TotalDownloads.resolve_curseforge_order(Some(SortOrder::Asc)),
            SortOrder::Asc
        );
    }

    #[test]
    fn modrinth_sort_options_have_fixed_platform_order() {
        let opts = ModpackSort::modrinth_options();
        assert_eq!(opts.len(), 5);
        assert!(opts.iter().all(|o| o.orders.is_empty()));
    }
}
