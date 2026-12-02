//! 整合包来源：在 Modrinth 或 CurseForge 搜索整合包、列出版本，把本地文件 / URL / Modrinth 版本 /
//! CurseForge 文件准备成本地整合包文件。

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use tmcl_common::{AppError, AppResult, ErrorCode, TaskCtx};
use tmcl_net::{DownloadItem, Downloader};
use ts_rs::TS;

pub use crate::browse::ResourcePlatform;
use crate::browse::{
    BrowseQuery, ResourceChannel, ResourceHit, ResourcePage, ResourceSort, ResourceVersion,
    is_not_found, usable_image_url,
};
use crate::curseforge::{
    self, ClassId, CurseForgeClient, FileFilter, MINECRAFT_GAME_ID, ModLoaderType,
    ModpackSearchQuery, ReleaseType, SortField, SortOrder,
};
use crate::modpack::filter::{
    ModpackFilterOptions, ModpackSearchRequest, ModpackSort, ModpackVersionQuery,
    build_curseforge_options, build_modrinth_options, clean_strings, parse_curseforge_loader,
};
use crate::modrinth::{ModrinthClient, ProjectType, SearchQuery, VersionFilter};

/// 下载整合包文件的阶段名。
pub const FETCH_STAGE: &str = "modpack_fetch";

/// 默认每页条数。
const DEFAULT_LIMIT: u32 = 20;

/// 要安装的整合包从哪里来。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum ModpackSource {
    /// 本地 `.mrpack` 文件的绝对路径。
    File {
        /// 文件路径。
        path: String,
    },
    /// `.mrpack` 的 http(s) 下载地址。
    Url {
        /// 下载地址。
        url: String,
    },
    /// Modrinth 整合包版本，来自 `resources_modpack_versions`。
    Modrinth {
        /// 版本 ID。
        version_id: String,
    },
    /// CurseForge 整合包文件，来自 `resources_modpack_versions`（`platform` 为 `curseforge`）。
    Curseforge {
        /// 项目 ID。
        project_id: u32,
        /// 文件 ID。
        file_id: u32,
    },
}

/// 准备好的本地整合包文件。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FetchedPack {
    /// 本地路径。
    pub path: PathBuf,
    /// 是否为下载到缓存目录的临时文件（安装结束后应删除）。
    pub temporary: bool,
}

impl FetchedPack {
    /// 删除临时文件；本地文件不动。
    pub fn cleanup(&self) {
        if self.temporary {
            let _ = std::fs::remove_file(&self.path);
        }
    }
}

/// 获取 Modrinth 整合包原生排序与筛选项元数据（内存缓存）。
pub async fn filters_modrinth(
    client: &ModrinthClient,
    ctx: &TaskCtx,
) -> AppResult<ModpackFilterOptions> {
    let tags = client.modpack_tags(ctx).await?;
    Ok(build_modrinth_options(tags))
}

/// 获取 CurseForge 整合包原生排序与筛选项元数据（仅内存缓存，严禁写盘）。
pub async fn filters_curseforge(
    client: &CurseForgeClient,
    ctx: &TaskCtx,
) -> AppResult<ModpackFilterOptions> {
    let meta = client.modpack_meta(ctx).await?;
    Ok(build_curseforge_options(meta))
}

/// 在 Modrinth 搜索整合包；`game_version` 给定时只返回支持该游戏版本的。
pub async fn search(
    client: &ModrinthClient,
    game_version: Option<&str>,
    query: &BrowseQuery,
    ctx: &TaskCtx,
) -> AppResult<ResourcePage> {
    let sort = match query.sort {
        ResourceSort::Relevance => ModpackSort::Relevance,
        ResourceSort::Downloads => ModpackSort::Downloads,
        ResourceSort::Follows => ModpackSort::Follows,
        ResourceSort::Newest => ModpackSort::Newest,
        ResourceSort::Updated => ModpackSort::Updated,
    };
    let req = ModpackSearchRequest {
        query: query.query.clone(),
        game_versions: game_version.map(ToOwned::to_owned).into_iter().collect(),
        sort: Some(sort),
        offset: query.offset,
        limit: query.limit,
        ..ModpackSearchRequest::default()
    };
    search_modpacks(client, &req, ctx).await
}

/// 在 Modrinth 按完整原生排序与筛选条件搜索整合包（固定 `project_type:modpack`）。
pub async fn search_modpacks(
    client: &ModrinthClient,
    req: &ModpackSearchRequest,
    ctx: &TaskCtx,
) -> AppResult<ResourcePage> {
    let search = SearchQuery {
        query: req.query.trim().to_owned(),
        project_type: Some(ProjectType::Modpack),
        game_versions: clean_strings(req.game_versions.clone()),
        loaders: clean_strings(req.loaders.clone()),
        categories: clean_strings(req.categories.clone()),
        environments: clean_strings(req.modrinth.environments.clone().unwrap_or_default()),
        open_source: req.modrinth.open_source,
        licenses: clean_strings(req.modrinth.licenses.clone().unwrap_or_default()),
        disclosure_types: clean_strings(req.modrinth.disclosure_types.clone().unwrap_or_default()),
        archived: req.modrinth.archived.unwrap_or_default().as_query_flag(),
        index: req.sort.unwrap_or(ModpackSort::Relevance).modrinth_index(),
        offset: req.offset,
        limit: if req.limit == 0 {
            DEFAULT_LIMIT
        } else {
            req.limit
        },
    };
    let response = client.search(&search, ctx).await?;
    Ok(ResourcePage {
        hits: response.hits.into_iter().map(Into::into).collect(),
        offset: response.offset,
        limit: response.limit,
        total_hits: response.total_hits,
        failed: Vec::new(),
    })
}

/// 列出整合包项目的版本，新版本在前；没有文件的版本被跳过，项目不存在时为空列表。
pub async fn versions(
    client: &ModrinthClient,
    project_id: &str,
    game_version: Option<&str>,
    ctx: &TaskCtx,
) -> AppResult<Vec<ResourceVersion>> {
    let filter = ModpackVersionQuery {
        game_versions: game_version.map(ToOwned::to_owned).into_iter().collect(),
        loaders: Vec::new(),
    };
    versions_filtered(client, project_id, &filter, ctx).await
}

/// 列出 Modrinth 整合包项目的版本，继承已选的游戏版本与加载器过滤条件。
pub async fn versions_filtered(
    client: &ModrinthClient,
    project_id: &str,
    query: &ModpackVersionQuery,
    ctx: &TaskCtx,
) -> AppResult<Vec<ResourceVersion>> {
    let filter = VersionFilter {
        loaders: clean_strings(query.loaders.clone()),
        game_versions: clean_strings(query.game_versions.clone()),
        featured: None,
        // 版本列表不显示更新日志；整合包版本多（如 Fabulously Optimized 有近 500 个），省下不少流量。
        without_changelog: true,
    };
    let versions = match client.project_versions(project_id, &filter, ctx).await {
        Ok(versions) => versions,
        Err(err) if is_not_found(&err) => Vec::new(),
        Err(err) => return Err(err),
    };
    Ok(versions
        .iter()
        .filter_map(ResourceVersion::from_version)
        .collect())
}

/// 在 CurseForge 搜索整合包；`game_version` 给定时只返回支持该游戏版本的。
pub async fn search_curseforge(
    client: &CurseForgeClient,
    game_version: Option<&str>,
    query: &BrowseQuery,
    ctx: &TaskCtx,
) -> AppResult<ResourcePage> {
    let sort = match query.sort {
        ResourceSort::Relevance => ModpackSort::Featured,
        ResourceSort::Downloads => ModpackSort::TotalDownloads,
        ResourceSort::Follows => ModpackSort::Popularity,
        ResourceSort::Newest => ModpackSort::ReleasedDate,
        ResourceSort::Updated => ModpackSort::LastUpdated,
    };
    let req = ModpackSearchRequest {
        query: query.query.clone(),
        game_versions: game_version.map(ToOwned::to_owned).into_iter().collect(),
        sort: Some(sort),
        offset: query.offset,
        limit: query.limit,
        ..ModpackSearchRequest::default()
    };
    search_curseforge_modpacks(client, &req, ctx).await
}

/// 在 CurseForge 按完整原生排序、方向与专属筛选条件搜索整合包（固定 `gameId=432, classId=4471`）。
pub async fn search_curseforge_modpacks(
    client: &CurseForgeClient,
    req: &ModpackSearchRequest,
    ctx: &TaskCtx,
) -> AppResult<ResourcePage> {
    let game_versions = clean_strings(req.game_versions.clone());
    let loaders = dedup_cf_loaders(&req.loaders);
    let category_ids = collect_cf_category_ids(&req.categories, &req.curseforge.category_ids);
    let sort = req.sort.unwrap_or(ModpackSort::Featured);
    let sort_order = sort.resolve_curseforge_order(req.sort_order);
    let project_ids =
        collect_cf_project_ids(req.curseforge.project_id, &req.curseforge.project_ids);

    if !project_ids.is_empty() {
        return lookup_curseforge_modpacks_by_id(
            client,
            &project_ids,
            req,
            &game_versions,
            &loaders,
            &category_ids,
            sort,
            sort_order,
            ctx,
        )
        .await;
    }

    let search = ModpackSearchQuery {
        query: req.query.trim().to_owned(),
        game_versions,
        game_version_type_id: req.curseforge.game_version_type_id,
        loaders,
        category_ids,
        slug: req.curseforge.slug.clone(),
        author_id: req.curseforge.author_id,
        primary_author_id: req.curseforge.primary_author_id,
        sort: sort.curseforge_field(),
        sort_order,
        offset: req.offset,
        limit: if req.limit == 0 {
            DEFAULT_LIMIT
        } else {
            req.limit
        },
    };
    let page = client.search_modpacks(&search, ctx).await?;
    Ok(ResourcePage {
        hits: page.data.into_iter().map(hit_from_mod).collect(),
        offset: page.pagination.index,
        limit: page.pagination.page_size,
        total_hits: page.pagination.total_count,
        failed: Vec::new(),
    })
}

#[allow(clippy::too_many_arguments)]
async fn lookup_curseforge_modpacks_by_id(
    client: &CurseForgeClient,
    project_ids: &[u32],
    req: &ModpackSearchRequest,
    game_versions: &[String],
    loaders: &[ModLoaderType],
    category_ids: &[u32],
    sort: ModpackSort,
    sort_order: SortOrder,
    ctx: &TaskCtx,
) -> AppResult<ResourcePage> {
    let raw = match project_ids {
        [id] => client.project(*id, ctx).await?.into_iter().collect(),
        ids => {
            let mut fetched = client.projects(ids, ctx).await?;
            // 默认保持请求的 ID 顺序。
            fetched.sort_by_key(|m| ids.iter().position(|x| *x == m.id).unwrap_or(usize::MAX));
            fetched
        }
    };
    let mut matched: Vec<curseforge::Mod> = raw
        .into_iter()
        .filter(|m| matches_cf_modpack(m, req, game_versions, loaders, category_ids))
        .collect();
    if matched.len() > 1 {
        sort_cf_mods_in_memory(&mut matched, sort, sort_order);
    }
    let total_hits = matched.len() as u64;
    let limit = if req.limit == 0 {
        DEFAULT_LIMIT
    } else {
        req.limit.min(50)
    };
    let hits = matched
        .into_iter()
        .skip(req.offset as usize)
        .take(limit as usize)
        .map(hit_from_mod)
        .collect();
    Ok(ResourcePage {
        hits,
        offset: req.offset,
        limit,
        total_hits,
        failed: Vec::new(),
    })
}

fn matches_cf_modpack(
    m: &curseforge::Mod,
    req: &ModpackSearchRequest,
    game_versions: &[String],
    loaders: &[ModLoaderType],
    category_ids: &[u32],
) -> bool {
    if m.game_id.is_some_and(|g| g != MINECRAFT_GAME_ID) || m.class_id != Some(ClassId::Modpacks) {
        return false;
    }
    let kw = req.query.trim().to_lowercase();
    if !kw.is_empty()
        && !m.name.to_lowercase().contains(&kw)
        && !m.slug.to_lowercase().contains(&kw)
        && !m.summary.to_lowercase().contains(&kw)
    {
        return false;
    }
    if let Some(slug) = req
        .curseforge
        .slug
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        && !m.slug.eq_ignore_ascii_case(slug)
    {
        return false;
    }
    if let Some(author_id) = req.curseforge.author_id
        && !m.authors.iter().any(|a| a.id == Some(author_id))
    {
        return false;
    }
    if let Some(primary_id) = req.curseforge.primary_author_id
        && m.authors.first().and_then(|a| a.id) != Some(primary_id)
    {
        return false;
    }
    if !category_ids.is_empty()
        && !category_ids
            .iter()
            .all(|cid| m.categories.iter().any(|c| c.id == *cid))
    {
        return false;
    }
    if !game_versions.is_empty()
        && !m
            .latest_files_indexes
            .iter()
            .any(|idx| game_versions.iter().any(|gv| gv == &idx.game_version))
    {
        return false;
    }
    if let Some(vt_id) = req.curseforge.game_version_type_id
        && !m
            .latest_files_indexes
            .iter()
            .any(|idx| idx.game_version_type_id == Some(vt_id))
    {
        return false;
    }
    if !loaders.is_empty()
        && !m
            .latest_files_indexes
            .iter()
            .any(|idx| idx.mod_loader.is_some_and(|l| loaders.contains(&l)))
    {
        return false;
    }
    true
}

fn sort_cf_mods_in_memory(mods: &mut [curseforge::Mod], sort: ModpackSort, order: SortOrder) {
    mods.sort_by(|a, b| {
        let cmp = match sort.curseforge_field() {
            SortField::TotalDownloads => a.download_count.total_cmp(&b.download_count),
            SortField::LastUpdated => a.date_modified.cmp(&b.date_modified),
            SortField::ReleasedDate => a.date_released.cmp(&b.date_released),
            SortField::Name => a.name.to_lowercase().cmp(&b.name.to_lowercase()),
            SortField::Author => {
                let aa = a.authors.first().map(|x| x.name.to_lowercase());
                let ba = b.authors.first().map(|x| x.name.to_lowercase());
                aa.cmp(&ba)
            }
            SortField::Category => {
                let ac = a.categories.first().map(|x| x.name.to_lowercase());
                let bc = b.categories.first().map(|x| x.name.to_lowercase());
                ac.cmp(&bc)
            }
            SortField::GameVersion => {
                let ag = a.latest_files_indexes.first().map(|x| &x.game_version);
                let bg = b.latest_files_indexes.first().map(|x| &x.game_version);
                ag.cmp(&bg)
            }
            _ => return std::cmp::Ordering::Equal,
        };
        match order {
            SortOrder::Asc => cmp,
            SortOrder::Desc => cmp.reverse(),
        }
    });
}

fn dedup_cf_loaders(loaders: &[String]) -> Vec<ModLoaderType> {
    let mut out = Vec::new();
    for raw in loaders {
        if let Some(loader) = parse_curseforge_loader(raw)
            && !out.contains(&loader)
        {
            out.push(loader);
        }
    }
    out
}

fn collect_cf_category_ids(categories: &[String], explicit: &Option<Vec<u32>>) -> Vec<u32> {
    let mut out = Vec::new();
    if let Some(ids) = explicit {
        for &id in ids {
            if id > 0 && !out.contains(&id) {
                out.push(id);
            }
        }
    }
    for raw in categories {
        if let Ok(id) = raw.trim().parse::<u32>()
            && id > 0
            && !out.contains(&id)
        {
            out.push(id);
        }
    }
    out
}

fn collect_cf_project_ids(single: Option<u32>, many: &Option<Vec<u32>>) -> Vec<u32> {
    let mut out = Vec::new();
    if let Some(id) = single.filter(|&id| id > 0) {
        out.push(id);
    }
    if let Some(ids) = many {
        for &id in ids {
            if id > 0 && !out.contains(&id) {
                out.push(id);
            }
        }
    }
    out
}

/// 列出 CurseForge 整合包项目的文件（最多 50 个），新文件在前；项目不存在时为空列表。
pub async fn versions_curseforge(
    client: &CurseForgeClient,
    project_id: &str,
    game_version: Option<&str>,
    ctx: &TaskCtx,
) -> AppResult<Vec<ResourceVersion>> {
    let query = ModpackVersionQuery {
        game_versions: game_version.map(ToOwned::to_owned).into_iter().collect(),
        loaders: Vec::new(),
    };
    versions_curseforge_filtered(client, project_id, &query, ctx).await
}

/// 列出 CurseForge 整合包项目的文件（最多 50 个），继承已选的游戏版本与加载器过滤条件。
pub async fn versions_curseforge_filtered(
    client: &CurseForgeClient,
    project_id: &str,
    query: &ModpackVersionQuery,
    ctx: &TaskCtx,
) -> AppResult<Vec<ResourceVersion>> {
    let Ok(id) = project_id.parse::<u32>() else {
        return Ok(Vec::new());
    };
    let game_versions = clean_strings(query.game_versions.clone());
    let loaders = dedup_cf_loaders(&query.loaders);
    let filter = FileFilter {
        game_version: (game_versions.len() == 1).then(|| game_versions[0].clone()),
        loader: (loaders.len() == 1).then(|| loaders[0]),
        limit: 50,
        ..FileFilter::default()
    };
    let page = match client.project_files(id, &filter, ctx).await {
        Ok(page) => page,
        Err(err) if is_not_found(&err) => return Ok(Vec::new()),
        Err(err) => return Err(err),
    };
    Ok(page
        .data
        .iter()
        .filter(|f| {
            f.is_available
                && (game_versions.len() <= 1
                    || f.minecraft_versions()
                        .iter()
                        .any(|gv| game_versions.contains(gv)))
                && (loaders.len() <= 1
                    || f.game_versions
                        .iter()
                        .filter_map(|v| ModLoaderType::from_label(v))
                        .any(|l| loaders.contains(&l)))
        })
        .map(version_from_file)
        .collect())
}

/// CurseForge 项目 → 搜索结果；ID 写成十进制字符串。
///
/// 缩略图为空或非 `http(s)` 时直接使用有效的原图作为 `icon_url`；两者均有效且不同时，
/// 原图写入 `icon_fallback_url` 供前端在缩略图加载失败时回退。
pub fn hit_from_mod(project: curseforge::Mod) -> ResourceHit {
    let thumb = project
        .logo
        .as_ref()
        .and_then(|l| l.thumbnail_url.as_deref())
        .and_then(usable_image_url);
    let original = project
        .logo
        .as_ref()
        .and_then(|l| l.url.as_deref())
        .and_then(usable_image_url);
    let (icon_url, icon_fallback_url) = match thumb {
        Some(t) => {
            let fallback = original.filter(|u| u != &t);
            (Some(t), fallback)
        }
        None => (original, None),
    };
    ResourceHit {
        platform: ResourcePlatform::Curseforge,
        project_id: project.id.to_string(),
        author: project
            .authors
            .first()
            .map(|a| a.name.clone())
            .unwrap_or_default(),
        icon_url,
        icon_fallback_url,
        downloads: project.download_count.max(0.0) as u64,
        follows: 0,
        categories: project.categories.iter().map(|c| c.slug.clone()).collect(),
        game_versions: project.game_versions(),
        slug: project.slug,
        title: project.name,
        description: project.summary,
        date_modified: project.date_modified,
        also_on: Vec::new(),
    }
}

/// CurseForge 文件 → 版本；版本 ID 为文件 ID 的十进制字符串。
pub fn version_from_file(file: &curseforge::File) -> ResourceVersion {
    ResourceVersion {
        id: file.id.to_string(),
        project_id: file.mod_id.to_string(),
        name: file.display_name.clone(),
        version_number: file.display_name.clone(),
        channel: match file.release_type {
            ReleaseType::Release => ResourceChannel::Release,
            ReleaseType::Beta => ResourceChannel::Beta,
            _ => ResourceChannel::Alpha,
        },
        date_published: file.file_date.clone(),
        downloads: 0,
        game_versions: file.minecraft_versions(),
        loaders: file.loaders(),
        file_name: file.file_name.clone(),
        file_size: file.file_length,
    }
}

pub(crate) fn sort_field(sort: ResourceSort) -> SortField {
    match sort {
        ResourceSort::Relevance => SortField::Featured,
        ResourceSort::Downloads => SortField::TotalDownloads,
        ResourceSort::Follows => SortField::Popularity,
        ResourceSort::Newest => SortField::ReleasedDate,
        ResourceSort::Updated => SortField::LastUpdated,
    }
}

/// 把来源准备成本地文件：本地文件原样使用；URL、Modrinth 版本与 CurseForge 文件下载到
/// `cache_dir/<任务 ID>.mrpack`（格式按内容识别，与扩展名无关）。
///
/// 本地文件不存在返回 `COMMON_IO`；URL 不是 http(s) 返回 `RESOURCES_MODPACK_INVALID`；
/// Modrinth 版本 / CurseForge 文件不存在返回 `RESOURCES_VERSION_NOT_FOUND`；CurseForge 作者禁止
/// 第三方下载返回 `RESOURCES_MANUAL_DOWNLOAD`（带网页地址 `url`）；`curseforge` 为 `None` 时
/// CurseForge 来源返回 `RESOURCES_CURSEFORGE_DISABLED`；下载失败返回 `NET_*`。
pub async fn fetch(
    source: &ModpackSource,
    client: &ModrinthClient,
    curseforge: Option<&CurseForgeClient>,
    downloader: &Downloader,
    cache_dir: &Path,
    ctx: &TaskCtx,
) -> AppResult<FetchedPack> {
    let item = match source {
        ModpackSource::File { path } => {
            let path = PathBuf::from(path);
            if !path.is_file() {
                return Err(AppError::new(ErrorCode::CommonIo)
                    .with_param("path", path.display())
                    .with_detail("modpack file not found"));
            }
            return Ok(FetchedPack {
                path,
                temporary: false,
            });
        }
        ModpackSource::Url { url } => {
            if !(url.starts_with("https://") || url.starts_with("http://")) {
                return Err(AppError::new(ErrorCode::ResourcesModpackInvalid)
                    .with_detail("modpack url must be http(s)"));
            }
            DownloadItem {
                url: url.clone(),
                path: temp_path(cache_dir, ctx),
                size: None,
                sha1: None,
            }
        }
        ModpackSource::Modrinth { version_id } => {
            let not_found = || {
                AppError::new(ErrorCode::ResourcesVersionNotFound).with_param("version", version_id)
            };
            let version = client
                .version(version_id, ctx)
                .await?
                .ok_or_else(not_found)?;
            let file = version.primary_file().ok_or_else(not_found)?;
            // 不用服务器给的文件名，按任务 ID 命名，避免并发安装互相覆盖。
            DownloadItem {
                path: temp_path(cache_dir, ctx),
                ..file.download_item(cache_dir)
            }
        }
        ModpackSource::Curseforge {
            project_id,
            file_id,
        } => {
            let client =
                curseforge.ok_or_else(|| AppError::new(ErrorCode::ResourcesCurseforgeDisabled))?;
            let file = client
                .file(*project_id, *file_id, ctx)
                .await?
                .ok_or_else(|| {
                    AppError::new(ErrorCode::ResourcesVersionNotFound)
                        .with_param("version", file_id)
                })?;
            match file.download_item(cache_dir) {
                Some(item) => DownloadItem {
                    path: temp_path(cache_dir, ctx),
                    ..item
                },
                None => {
                    let project = client.project(*project_id, ctx).await?;
                    let url = project.as_ref().map_or_else(
                        || format!("https://www.curseforge.com/projects/{project_id}"),
                        |p| p.file_page_url(*file_id),
                    );
                    let name = project.map_or(file.display_name, |p| p.name);
                    return Err(AppError::new(ErrorCode::ResourcesManualDownload)
                        .with_param("name", name)
                        .with_param("url", url));
                }
            }
        }
    };
    std::fs::create_dir_all(cache_dir).map_err(|e| crate::install::io_error(cache_dir, &e))?;
    let path = item.path.clone();
    let result = downloader.download_all(vec![item], FETCH_STAGE, ctx).await;
    let fetched = FetchedPack {
        path,
        temporary: true,
    };
    if let Err(err) = result {
        fetched.cleanup();
        return Err(err);
    }
    Ok(fetched)
}

fn temp_path(cache_dir: &Path, ctx: &TaskCtx) -> PathBuf {
    cache_dir.join(format!("{}.mrpack", ctx.id))
}
