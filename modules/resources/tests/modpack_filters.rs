//! 整合包原生排序、筛选项元数据、搜索过滤与版本继承过滤的离线测试及 `#[ignore]` 联网核验测试。

#[allow(dead_code)]
mod support;

use std::time::Duration;

use serde_json::{Value, json};
use support::{MockServer, Response};
use tmcl_common::TaskCtx;
use tmcl_net::{HttpClient, RetryPolicy};
use tmcl_resources::curseforge::{
    self, ClassId, CurseForgeClient, MINECRAFT_GAME_ID, SortField, SortOrder,
};
use tmcl_resources::modpack::source;
use tmcl_resources::modrinth::ModrinthClient;
use tmcl_resources::{
    CurseforgeModpackFilter, ModpackArchiveFilter, ModpackSearchRequest, ModpackSort,
    ModpackVersionQuery, ModrinthModpackFilter, ResourcePlatform,
};

fn ctx() -> TaskCtx {
    TaskCtx::noop("modpack_filters_test")
}

fn modrinth(server: &MockServer) -> ModrinthClient {
    ModrinthClient::with_base(&HttpClient::new().unwrap(), &server.url("/v2"))
        .unwrap()
        .with_retry(RetryPolicy::with_delays([Duration::ZERO; 3]))
}

fn curseforge(server: &MockServer) -> CurseForgeClient {
    CurseForgeClient::with_base(
        &HttpClient::new().unwrap(),
        &server.url("/v1"),
        "test-api-key",
    )
    .unwrap()
    .with_retry(RetryPolicy::with_delays([Duration::ZERO; 3]))
}

#[tokio::test]
async fn modrinth_filters_keep_modpack_tags_and_cache_in_memory() {
    let server = MockServer::start(|req, _| match req.path() {
        "/v2/tag/game_version" => Response::json(
            json!([
                {"version": "1.21.1", "version_type": "release", "date": "2024-08-08T00:00:00Z", "major": true},
                {"version": "24w33a", "version_type": "snapshot", "date": "2024-08-15T00:00:00Z", "major": false}
            ])
            .to_string()
            .as_bytes(),
        ),
        "/v2/tag/loader" => Response::json(
            json!([
                {"name": "fabric", "supported_project_types": ["mod", "modpack"]},
                {"name": "canvas", "supported_project_types": ["shader"]},
                {"name": "neoforge", "supported_project_types": ["mod", "modpack"]}
            ])
            .to_string()
            .as_bytes(),
        ),
        "/v2/tag/category" => Response::json(
            json!([
                {"name": "optimization", "project_type": "modpack", "header": "categories"},
                {"name": "16x", "project_type": "resourcepack", "header": "resolutions"},
                {"name": "quests", "project_type": "modpack", "header": "categories"}
            ])
            .to_string()
            .as_bytes(),
        ),
        "/v2/tag/license" => Response::json(
            json!([{"short": "MIT", "name": "MIT License"}])
                .to_string()
                .as_bytes(),
        ),
        _ => Response::status(404),
    })
    .await;

    let client = modrinth(&server);
    let opts = source::filters_modrinth(&client, &ctx()).await.unwrap();
    assert_eq!(opts.platform, ResourcePlatform::Modrinth);
    assert_eq!(opts.sorts.len(), 5);
    assert!(opts.sorts.iter().all(|s| s.orders.is_empty()));
    assert_eq!(opts.game_versions.len(), 2);
    assert_eq!(opts.game_versions[0].version, "1.21.1");
    assert!(opts.game_versions[0].major);
    assert_eq!(
        opts.loaders
            .iter()
            .map(|l| l.id.as_str())
            .collect::<Vec<_>>(),
        ["fabric", "neoforge"]
    );
    assert_eq!(
        opts.categories
            .iter()
            .map(|c| c.id.as_str())
            .collect::<Vec<_>>(),
        ["optimization", "quests"]
    );
    assert_eq!(opts.categories[0].header.as_deref(), Some("categories"));
    assert_eq!(opts.licenses[0].id, "MIT");
    assert!(opts.environments.contains(&"client_only".to_owned()));
    assert!(!opts.disclosure_types.contains(&"archived".to_owned()));
    assert_eq!(server.requests().len(), 4);

    // 再次请求走内存缓存，不再发出 HTTP 请求。
    let cached = source::filters_modrinth(&client, &ctx()).await.unwrap();
    assert_eq!(cached, opts);
    assert_eq!(server.requests().len(), 4);
}

#[tokio::test]
async fn curseforge_filters_filter_syncable_mc_versions_and_cache_in_memory() {
    let server = MockServer::start(|req, _| match req.path() {
        "/v1/categories" => Response::json(
            json!({"data": [
                {"id": 4471, "name": "Modpacks", "slug": "modpacks", "isClass": true},
                {"id": 4472, "name": "Tech", "slug": "tech", "classId": 4471},
                {"id": 4478, "name": "Quests", "slug": "quests", "classId": 4471}
            ]})
            .to_string()
            .as_bytes(),
        ),
        "/v1/games/432/version-types" => Response::json(
            json!({"data": [
                {"id": 1, "gameId": 432, "name": "Bukkit", "slug": "bukkit", "isSyncable": true, "status": 1},
                {"id": 2, "gameId": 432, "name": "Java", "slug": "java", "isSyncable": false, "status": 1},
                {"id": 68441, "gameId": 432, "name": "Modloader", "slug": "modloader", "isSyncable": false, "status": 1},
                {"id": 75125, "gameId": 432, "name": "Minecraft 1.20", "slug": "minecraft-1-20", "isSyncable": true, "status": 1},
                {"id": 77784, "gameId": 432, "name": "Minecraft 1.21", "slug": "minecraft-1-21", "isSyncable": true, "status": 1}
            ]})
            .to_string()
            .as_bytes(),
        ),
        "/v1/games/432/versions" => Response::json(
            json!({"data": [
                {"type": 68441, "versions": ["Risugami's ModLoader", "Fabric", "Forge", "NeoForge", "Quilt"]},
                {"type": 75125, "versions": ["1.20.1", "1.20-Snapshot", "1.20.4"]},
                {"type": 77784, "versions": ["1.21", "1.21.1"]}
            ]})
            .to_string()
            .as_bytes(),
        ),
        _ => Response::status(404),
    })
    .await;

    let client = curseforge(&server);
    let opts = source::filters_curseforge(&client, &ctx()).await.unwrap();
    assert_eq!(opts.platform, ResourcePlatform::Curseforge);
    assert_eq!(opts.sorts.len(), 10);
    assert_eq!(opts.max_loaders, Some(5));
    assert_eq!(opts.max_categories, Some(10));
    assert_eq!(
        opts.version_types.iter().map(|v| v.id).collect::<Vec<_>>(),
        [77784, 75125]
    );
    assert_eq!(
        opts.game_versions
            .iter()
            .map(|v| v.version.as_str())
            .collect::<Vec<_>>(),
        ["1.21.1", "1.21", "1.20.4", "1.20.1", "1.20-Snapshot"]
    );
    assert_eq!(opts.game_versions[4].version_type, "snapshot");
    assert!(!opts.game_versions[4].major);
    assert_eq!(
        opts.loaders
            .iter()
            .map(|l| l.id.as_str())
            .collect::<Vec<_>>(),
        ["fabric", "forge", "neoforge", "quilt"]
    );
    assert_eq!(
        opts.categories
            .iter()
            .map(|c| (c.id.as_str(), c.name.as_str()))
            .collect::<Vec<_>>(),
        [("4472", "Tech"), ("4478", "Quests")]
    );
    assert_eq!(server.requests().len(), 3);

    let cached = source::filters_curseforge(&client, &ctx()).await.unwrap();
    assert_eq!(cached, opts);
    assert_eq!(server.requests().len(), 3);
}

#[tokio::test]
async fn modrinth_modpack_search_sends_all_facets_and_archive_modes() {
    let empty_search = br#"{"hits":[],"offset":0,"limit":20,"total_hits":0}"#;
    let server = MockServer::start(move |_, _| Response::json(empty_search)).await;
    let client = modrinth(&server);

    let req = ModpackSearchRequest {
        query: " create ".into(),
        game_versions: vec!["1.20.1".into(), "1.21.1".into()],
        loaders: vec!["fabric".into(), "neoforge".into()],
        categories: vec!["optimization".into(), "quests".into()],
        sort: Some(ModpackSort::Follows),
        offset: 20,
        limit: 15,
        modrinth: ModrinthModpackFilter {
            environments: Some(vec!["client_only".into(), "client_and_server".into()]),
            open_source: Some(true),
            licenses: Some(vec!["MIT".into()]),
            disclosure_types: Some(vec!["ai_content".into()]),
            archived: Some(ModpackArchiveFilter::Exclude),
        },
        ..ModpackSearchRequest::default()
    };
    source::search_modpacks(&client, &req, &ctx())
        .await
        .unwrap();

    let only_archived = ModpackSearchRequest {
        modrinth: ModrinthModpackFilter {
            archived: Some(ModpackArchiveFilter::Only),
            ..Default::default()
        },
        ..ModpackSearchRequest::default()
    };
    source::search_modpacks(&client, &only_archived, &ctx())
        .await
        .unwrap();

    let requests = server.requests();
    let q0 = requests[0].query();
    assert!(q0.contains(&("query".into(), "create".into())));
    assert!(q0.contains(&("index".into(), "follows".into())));
    assert!(q0.contains(&(
        "facets".into(),
        r#"[["project_type:modpack"],["versions:1.20.1","versions:1.21.1"],["categories:fabric","categories:neoforge"],["categories:optimization"],["categories:quests"],["environment:client_only","environment:client_and_server"],["open_source:true"],["license:MIT"],["disclosure_types:ai_content"],["disclosure_types!=archived"]]"#.into()
    )));

    let q1 = requests[1].query();
    assert!(q1.contains(&(
        "facets".into(),
        r#"[["project_type:modpack"],["disclosure_types:archived"]]"#.into()
    )));
}

#[tokio::test]
async fn curseforge_modpack_search_sends_array_filters_clamps_limits_and_exact_ids() {
    let modpack_1 = json!({
        "id": 925200, "gameId": 432, "name": "ATM10", "slug": "all-the-mods-10", "classId": 4471,
        "summary": "Kitchen sink", "downloadCount": 500.0,
        "authors": [{"id": 10, "name": "ATMTeam"}],
        "categories": [{"id": 4472, "name": "Tech", "slug": "tech"}],
        "latestFilesIndexes": [{"gameVersion": "1.21.1", "fileId": 1, "gameVersionTypeId": 77784, "modLoader": 6}]
    });
    let modpack_2 = json!({
        "id": 285109, "gameId": 432, "name": "RLCraft", "slug": "rlcraft", "classId": 4471,
        "summary": "Hardcore", "downloadCount": 1000.0,
        "authors": [{"id": 20, "name": "Shivaxi"}],
        "categories": [{"id": 4479, "name": "Hardcore", "slug": "hardcore"}],
        "latestFilesIndexes": [{"gameVersion": "1.12.2", "fileId": 2, "gameVersionTypeId": 628, "modLoader": 1}]
    });
    let non_modpack = json!({
        "id": 238222, "gameId": 432, "name": "JEI", "slug": "jei", "classId": 6,
        "summary": "Mod", "downloadCount": 9999.0
    });

    let server = MockServer::start(move |req, _| match (req.method.as_str(), req.path()) {
        ("GET", "/v1/mods/search") => Response::json(
            json!({
                "data": [modpack_1],
                "pagination": {"index": 0, "pageSize": 20, "resultCount": 1, "totalCount": 1}
            })
            .to_string()
            .as_bytes(),
        ),
        ("GET", "/v1/mods/925200") => {
            Response::json(json!({"data": modpack_1}).to_string().as_bytes())
        }
        ("GET", "/v1/mods/238222") => {
            Response::json(json!({"data": non_modpack}).to_string().as_bytes())
        }
        ("POST", "/v1/mods") => Response::json(
            json!({"data": [modpack_1, modpack_2, non_modpack]})
                .to_string()
                .as_bytes(),
        ),
        _ => Response::status(404),
    })
    .await;
    let client = curseforge(&server);

    // 1. 多选过滤 + 上限截断（6 个加载器截为 5 个，11 个分类截为 10 个）+ Name 默认升序
    let req = ModpackSearchRequest {
        query: "atm".into(),
        game_versions: vec!["1.20.1".into(), "1.21.1".into()],
        loaders: vec![
            "forge".into(),
            "neoforge".into(),
            "fabric".into(),
            "quilt".into(),
            "liteloader".into(),
            "cauldron".into(),
        ],
        categories: vec!["4472".into()],
        sort: Some(ModpackSort::Name),
        curseforge: CurseforgeModpackFilter {
            game_version_type_id: Some(77784),
            category_ids: Some((1..=11).collect()),
            slug: Some("all-the-mods-10".into()),
            author_id: Some(10),
            primary_author_id: Some(10),
            ..Default::default()
        },
        ..ModpackSearchRequest::default()
    };
    source::search_curseforge_modpacks(&client, &req, &ctx())
        .await
        .unwrap();

    let q = server.requests()[0].query();
    assert!(q.contains(&("gameVersions".into(), r#"["1.20.1","1.21.1"]"#.into())));
    assert!(q.contains(&("gameVersionTypeId".into(), "77784".into())));
    assert!(q.contains(&("modLoaderTypes".into(), "[1,6,4,5,3]".into())));
    assert!(q.contains(&("categoryIds".into(), "[1,2,3,4,5,6,7,8,9,10]".into())));
    assert!(q.contains(&("slug".into(), "all-the-mods-10".into())));
    assert!(q.contains(&("authorId".into(), "10".into())));
    assert!(q.contains(&("primaryAuthorId".into(), "10".into())));
    assert!(q.contains(&("sortField".into(), "4".into())));
    assert!(q.contains(&("sortOrder".into(), "asc".into())));

    // 2. 精确单个非整合包 ID（JEI classId=6）被过滤为空结果
    let non_pack_req = ModpackSearchRequest {
        curseforge: CurseforgeModpackFilter {
            project_id: Some(238222),
            ..Default::default()
        },
        ..ModpackSearchRequest::default()
    };
    let empty = source::search_curseforge_modpacks(&client, &non_pack_req, &ctx())
        .await
        .unwrap();
    assert!(empty.hits.is_empty());
    assert_eq!(empty.total_hits, 0);

    // 3. 批量精确 ID 查询：自动剔除 classId != 4471，并按下载量降序排列
    let multi_id_req = ModpackSearchRequest {
        sort: Some(ModpackSort::TotalDownloads),
        sort_order: Some(SortOrder::Desc),
        curseforge: CurseforgeModpackFilter {
            project_ids: Some(vec![925200, 285109, 238222]),
            ..Default::default()
        },
        ..ModpackSearchRequest::default()
    };
    let page = source::search_curseforge_modpacks(&client, &multi_id_req, &ctx())
        .await
        .unwrap();
    assert_eq!(page.total_hits, 2);
    assert_eq!(
        page.hits
            .iter()
            .map(|h| h.project_id.as_str())
            .collect::<Vec<_>>(),
        ["285109", "925200"]
    );
}

#[tokio::test]
async fn modpack_versions_inherit_game_versions_and_loaders() {
    let mr_versions = json!([{
        "id": "v1", "project_id": "MP", "name": "1.0", "version_number": "1.0",
        "version_type": "release", "game_versions": ["1.20.1"], "loaders": ["fabric"],
        "files": [{"hashes": {"sha1": "00"}, "url": "https://cdn.modrinth.com/a.mrpack", "filename": "a.mrpack", "primary": true, "size": 1}]
    }]);
    let cf_files = json!({
        "data": [
            {"id": 1, "modId": 925200, "displayName": "Neo 1.21.1", "fileName": "a.zip", "releaseType": 1, "fileLength": 10, "gameVersions": ["1.21.1", "NeoForge"]},
            {"id": 2, "modId": 925200, "displayName": "Forge 1.20.1", "fileName": "b.zip", "releaseType": 2, "fileLength": 10, "gameVersions": ["1.20.1", "Forge"]},
            {"id": 3, "modId": 925200, "displayName": "Fabric 1.19.2", "fileName": "c.zip", "releaseType": 3, "fileLength": 10, "gameVersions": ["1.19.2", "Fabric"]}
        ],
        "pagination": {"index": 0, "pageSize": 50, "resultCount": 3, "totalCount": 3}
    });

    let server = MockServer::start(move |req, _| match req.path() {
        "/v2/project/MP/version" => Response::json(mr_versions.to_string().as_bytes()),
        "/v1/mods/925200/files" => Response::json(cf_files.to_string().as_bytes()),
        _ => Response::status(404),
    })
    .await;

    let mr = modrinth(&server);
    let q = ModpackVersionQuery {
        game_versions: vec!["1.20.1".into(), "1.21.1".into()],
        loaders: vec!["fabric".into()],
    };
    let list = source::versions_filtered(&mr, "MP", &q, &ctx())
        .await
        .unwrap();
    assert_eq!(list.len(), 1);
    assert_eq!(
        server.requests()[0].query(),
        vec![
            ("loaders".into(), r#"["fabric"]"#.into()),
            ("game_versions".into(), r#"["1.20.1","1.21.1"]"#.into()),
            ("include_changelog".into(), "false".into()),
        ]
    );

    let cf = curseforge(&server);
    // 单版本 + 单加载器直接下推到 CurseForge 查询参数
    let single = ModpackVersionQuery {
        game_versions: vec!["1.21.1".into()],
        loaders: vec!["neoforge".into()],
    };
    source::versions_curseforge_filtered(&cf, "925200", &single, &ctx())
        .await
        .unwrap();
    assert_eq!(
        server.requests()[1].query(),
        vec![
            ("gameVersion".into(), "1.21.1".into()),
            ("modLoaderType".into(), "6".into()),
            ("pageSize".into(), "50".into()),
        ]
    );

    // 多游戏版本 + 多加载器：拉取最近 50 个文件后在内存精确继承过滤
    let multi = ModpackVersionQuery {
        game_versions: vec!["1.21.1".into(), "1.20.1".into()],
        loaders: vec!["neoforge".into(), "forge".into()],
    };
    let filtered = source::versions_curseforge_filtered(&cf, "925200", &multi, &ctx())
        .await
        .unwrap();
    assert_eq!(
        filtered.iter().map(|v| v.id.as_str()).collect::<Vec<_>>(),
        ["1", "2"]
    );
}

#[tokio::test]
#[ignore = "联网：核验 Modrinth 标签元数据与整合包归档/环境筛选真实行为"]
async fn online_modrinth_modpack_filters_and_archive() {
    let http = HttpClient::new().unwrap();
    let client = ModrinthClient::new(&http).unwrap();
    let ctx = ctx();

    let opts = source::filters_modrinth(&client, &ctx).await.unwrap();
    assert!(!opts.game_versions.is_empty());
    assert!(opts.loaders.iter().any(|l| l.id == "fabric"));
    assert!(opts.categories.iter().any(|c| c.id == "optimization"));
    assert!(!opts.licenses.is_empty());

    let all = source::search_modpacks(&client, &ModpackSearchRequest::default(), &ctx)
        .await
        .unwrap();
    let excluded = source::search_modpacks(
        &client,
        &ModpackSearchRequest {
            modrinth: ModrinthModpackFilter {
                archived: Some(ModpackArchiveFilter::Exclude),
                ..Default::default()
            },
            ..Default::default()
        },
        &ctx,
    )
    .await
    .unwrap();
    let only = source::search_modpacks(
        &client,
        &ModpackSearchRequest {
            modrinth: ModrinthModpackFilter {
                archived: Some(ModpackArchiveFilter::Only),
                ..Default::default()
            },
            ..Default::default()
        },
        &ctx,
    )
    .await
    .unwrap();
    assert!(all.total_hits > excluded.total_hits);
    assert!(only.total_hits > 0);
}

#[tokio::test]
#[ignore = "联网：需要带 CurseForge API Key 构建；核验全部 12 个 SortField × asc/desc 与元数据"]
async fn online_curseforge_all_12_sort_fields_and_filters() {
    if !curseforge::is_available() {
        eprintln!("本次构建没有 CurseForge API Key，跳过");
        return;
    }
    let http = HttpClient::new().unwrap();
    let client = CurseForgeClient::from_build(&http).unwrap().unwrap();
    let ctx = ctx();

    let opts = source::filters_curseforge(&client, &ctx).await.unwrap();
    assert!(!opts.categories.is_empty());
    assert!(!opts.version_types.is_empty());
    assert!(!opts.game_versions.is_empty());

    // 在 FTB Official Pack (categoryId=4487) 上实测全部 12 个官方 SortField × desc/asc。
    let all_fields = [
        SortField::Featured,
        SortField::Popularity,
        SortField::LastUpdated,
        SortField::Name,
        SortField::Author,
        SortField::TotalDownloads,
        SortField::Category,
        SortField::GameVersion,
        SortField::EarlyAccess,
        SortField::FeaturedReleased,
        SortField::ReleasedDate,
        SortField::Rating,
    ];
    let mut results = Vec::new();
    for field in all_fields {
        for order in [SortOrder::Desc, SortOrder::Asc] {
            let v: Value = client
                .get_value(
                    &["mods", "search"],
                    &[
                        ("gameId", MINECRAFT_GAME_ID.to_string()),
                        ("classId", ClassId::Modpacks.as_i64().to_string()),
                        ("categoryId", "4487".to_owned()),
                        ("sortField", field.as_i64().to_string()),
                        ("sortOrder", order.as_api_str().to_owned()),
                        ("pageSize", "3".to_owned()),
                    ],
                    &ctx,
                )
                .await
                .unwrap();
            let data = v["data"].as_array().unwrap();
            assert!(!data.is_empty(), "{field:?} {order:?}");
            if field == SortField::Rating {
                // Minecraft 整合包在 CurseForge 无评分数据（rating 为 null、thumbsUpCount 为 0）。
                assert!(data.iter().all(
                    |m| m["rating"].is_null() && m["thumbsUpCount"].as_u64().unwrap_or(0) == 0
                ));
            }
            let ids: Vec<u64> = data.iter().filter_map(|m| m["id"].as_u64()).collect();
            results.push((field, order, ids));
        }
    }
    let ids_for = |f: SortField, o: SortOrder| -> Vec<u64> {
        results
            .iter()
            .find(|(rf, ro, _)| *rf == f && *ro == o)
            .map(|(_, _, ids)| ids.clone())
            .unwrap()
    };
    // 实测结论核对：EarlyAccess (9) 完全退化为 Popularity (2)；TotalDownloads 升降序结果相反。
    assert_eq!(
        ids_for(SortField::EarlyAccess, SortOrder::Desc),
        ids_for(SortField::Popularity, SortOrder::Desc)
    );
    assert_ne!(
        ids_for(SortField::TotalDownloads, SortOrder::Desc),
        ids_for(SortField::TotalDownloads, SortOrder::Asc)
    );
}
