//! TMCL 应用壳：只做参数转换、状态持有和事件转发，不写业务逻辑。
//!
//! 命令与事件的约定见 `docs/contracts/ipc.md`。

#[cfg(test)]
mod bindings;
mod commands;
mod events;
mod state;
mod tasks;

use tauri::Runtime;
use tauri::ipc::Invoke;
use tmcl_common::{LogOptions, init_logging};

use crate::state::AppState;

/// 所有命令：按模块分组，组内按字母排序，一行一个命令（AGENTS.md §5.2）。
fn handlers<R: Runtime>() -> impl Fn(Invoke<R>) -> bool + Send + Sync + 'static {
    tauri::generate_handler![
        // app
        commands::app::app_demo_task,
        commands::app::app_info,
        commands::app::app_releases,
        // appearance
        commands::appearance::appearance_export_theme,
        commands::appearance::appearance_import_background,
        commands::appearance::appearance_import_theme,
        commands::appearance::appearance_read_background,
        // auth
        commands::auth::auth_add_authlib,
        commands::auth::auth_add_offline,
        commands::auth::auth_authlib_server,
        commands::auth::auth_list,
        commands::auth::auth_ms_begin,
        commands::auth::auth_ms_open_verification,
        commands::auth::auth_remove,
        commands::auth::auth_set_default,
        // crash
        commands::crash::crash_analyze,
        // diagnostics
        commands::diagnostics::diagnostics_export,
        // game
        commands::game::game_install,
        commands::game::game_version_list,
        // instance
        commands::instance::instance_create,
        commands::instance::instance_delete,
        commands::instance::instance_duplicate,
        commands::instance::instance_export,
        commands::instance::instance_game_entries,
        commands::instance::instance_get,
        commands::instance::instance_import,
        commands::instance::instance_list,
        commands::instance::instance_open_dir,
        commands::instance::instance_refresh,
        commands::instance::instance_rename,
        commands::instance::instance_save,
        // java
        commands::java::java_list,
        // launch
        commands::launch::launch_kill,
        commands::launch::launch_running,
        commands::launch::launch_start,
        // layout
        commands::layout::layout_get,
        commands::layout::layout_save,
        // loader
        commands::loader::loader_install,
        commands::loader::loader_list,
        // p2p
        commands::p2p::p2p_host,
        commands::p2p::p2p_info,
        commands::p2p::p2p_join,
        commands::p2p::p2p_lan_worlds,
        commands::p2p::p2p_status,
        commands::p2p::p2p_stop,
        // resources
        commands::resources::resources_check_updates,
        commands::resources::resources_import,
        commands::resources::resources_install,
        commands::resources::resources_install_plan,
        commands::resources::resources_installed,
        commands::resources::resources_modpack_export,
        commands::resources::resources_modpack_filters,
        commands::resources::resources_modpack_inspect,
        commands::resources::resources_modpack_install,
        commands::resources::resources_modpack_search,
        commands::resources::resources_modpack_versions,
        commands::resources::resources_open_page,
        commands::resources::resources_pack_detect,
        commands::resources::resources_remove,
        commands::resources::resources_search,
        commands::resources::resources_search_any,
        commands::resources::resources_set_enabled,
        commands::resources::resources_sources,
        commands::resources::resources_targets,
        commands::resources::resources_update,
        commands::resources::resources_versions,
        commands::resources::resources_worlds,
        // sakura
        commands::sakura::sakura_clear_key,
        commands::sakura::sakura_delete_tunnel,
        commands::sakura::sakura_nodes,
        commands::sakura::sakura_ping,
        commands::sakura::sakura_save_key,
        commands::sakura::sakura_start,
        commands::sakura::sakura_status,
        commands::sakura::sakura_stop,
        commands::sakura::sakura_terms,
        commands::sakura::sakura_tunnels,
        commands::sakura::sakura_user,
        // seed
        commands::seed::seed_list_saves,
        commands::seed::seed_map_query,
        commands::seed::seed_saved_bounds,
        commands::seed::seed_saved_map,
        commands::seed::seed_versions,
        // settings
        commands::settings::settings_get,
        commands::settings::settings_get_language,
        commands::settings::settings_open_data_dir,
        commands::settings::settings_set,
        commands::settings::settings_set_language,
        // skin
        commands::skin::skin_file_read,
        commands::skin::skin_library_add_texture,
        commands::skin::skin_library_import,
        commands::skin::skin_library_list,
        commands::skin::skin_library_location,
        commands::skin::skin_library_open_dir,
        commands::skin::skin_library_read,
        commands::skin::skin_library_remove,
        commands::skin::skin_library_set_location,
        commands::skin::skin_library_update,
        commands::skin::skin_open_site,
        commands::skin::skin_profile,
        commands::skin::skin_set_cape,
        commands::skin::skin_site_url,
        commands::skin::skin_texture,
        commands::skin::skin_upload,
        // sync
        commands::sync::sync_apply,
        commands::sync::sync_capture,
        commands::sync::sync_get_auto,
        commands::sync::sync_get_master,
        commands::sync::sync_preview,
        commands::sync::sync_restore,
        commands::sync::sync_save_master,
        commands::sync::sync_set_auto,
        // task
        commands::task::task_cancel,
        commands::task::task_list,
    ]
}

/// 在给定的 builder 上注册状态与命令；测试中配合 mock runtime 使用。
fn setup<R: Runtime>(builder: tauri::Builder<R>, state: AppState) -> tauri::Builder<R> {
    builder.manage(state).invoke_handler(handlers())
}

/// 构建并运行 Tauri 应用。
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    // 文件对话框：导入导出实例时由前端经 `ui/src/api/dialog.ts` 调用，只开放打开与保存两项权限。
    let builder = tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        // 游戏日志等辅助窗口依赖主窗口提供数据：主窗口关闭即退出应用，不留下孤立的窗口。
        .on_window_event(|window, event| {
            if window.label() == "main" && matches!(event, tauri::WindowEvent::Destroyed) {
                // 退出前结束 frpc 并删除樱花临时隧道，结束 EasyTier。
                if let Some(state) = tauri::Manager::try_state::<AppState>(window) {
                    commands::sakura::stop_on_exit(&state.sakura, &state.sakura_api);
                    commands::p2p::stop_on_exit(&state.p2p);
                }
                tauri::Manager::app_handle(window).exit(0);
            }
        });
    let state = AppState::new();
    // 守卫持有到 `run` 返回；数据目录不可用时没有文件日志，相关命令会各自返回错误。
    let _log_guard = state
        .data()
        .ok()
        .and_then(|paths| init_logging(&paths.logs_dir(), &LogOptions::default()).ok());
    tracing::info!(
        version = env!("CARGO_PKG_VERSION"),
        os = std::env::consts::OS,
        "TMCL 启动"
    );
    commands::p2p::cleanup_on_start(&state);
    setup(builder, state)
        .run(tauri::generate_context!())
        .expect("error while running TMCL");
}

#[cfg(test)]
mod tests {
    use std::sync::mpsc;
    use std::time::Duration;

    use serde_json::{Value, json};
    use std::sync::Arc;
    use tauri::ipc::InvokeResponseBody;
    use tauri::test::{
        INVOKE_KEY, MockRuntime, get_ipc_response, mock_builder, mock_context, noop_assets,
    };
    use tauri::webview::InvokeRequest;
    use tauri::{Listener, Manager};
    use tmcl_common::{AppError, DataPaths, ErrorCode, TaskFinished, TaskProgress, TaskState};

    use tmcl_auth::MemorySecretStore;
    use tmcl_net::testing::{Fault, TestServer};

    use super::*;
    use crate::events::{TASK_FINISHED, TASK_PROGRESS};

    fn mock_app() -> (tauri::App<MockRuntime>, tauri::WebviewWindow<MockRuntime>) {
        mock_app_with(AppState::new())
    }

    fn mock_app_with(
        state: AppState,
    ) -> (tauri::App<MockRuntime>, tauri::WebviewWindow<MockRuntime>) {
        let app = setup(mock_builder(), state)
            .build(mock_context(noop_assets()))
            .unwrap();
        let webview = tauri::WebviewWindowBuilder::new(&app, "main", Default::default())
            .build()
            .unwrap();
        (app, webview)
    }

    fn invoke(
        webview: &tauri::WebviewWindow<MockRuntime>,
        cmd: &str,
        body: Value,
    ) -> Result<Value, Value> {
        invoke_body(webview, cmd, body).map(|body| body.deserialize::<Value>().unwrap())
    }

    /// 同 [`invoke`]，返回未解析的响应体，供返回二进制的命令使用。
    fn invoke_body(
        webview: &tauri::WebviewWindow<MockRuntime>,
        cmd: &str,
        body: Value,
    ) -> Result<InvokeResponseBody, Value> {
        get_ipc_response(
            webview,
            InvokeRequest {
                cmd: cmd.into(),
                callback: tauri::ipc::CallbackFn(0),
                error: tauri::ipc::CallbackFn(1),
                // mock runtime 按平台使用不同的本地来源。
                url: if cfg!(windows) {
                    "http://tauri.localhost"
                } else {
                    "tauri://localhost"
                }
                .parse()
                .unwrap(),
                body: body.into(),
                headers: Default::default(),
                invoke_key: INVOKE_KEY.to_owned(),
            },
        )
    }

    #[test]
    fn seed_map_query_over_ipc_delivers_to_requesting_channel_and_finishes() {
        let dir = tempfile::tempdir().unwrap();
        let state = AppState::with_data(Ok(DataPaths::at(dir.path())));
        let (tx, rx) = mpsc::channel();
        let app = setup(
            mock_builder().channel_interceptor(move |_, cb, index, body| {
                if let InvokeResponseBody::Json(json) = body {
                    tx.send((cb.0, index, serde_json::from_str::<Value>(json).unwrap()))
                        .unwrap();
                }
                true
            }),
            state,
        )
        .build(mock_context(noop_assets()))
        .unwrap();
        let webview = tauri::WebviewWindowBuilder::new(&app, "main", Default::default())
            .build()
            .unwrap();
        let (end_tx, end_rx) = mpsc::channel();
        app.listen(TASK_FINISHED, move |event| {
            end_tx
                .send(serde_json::from_str::<TaskFinished>(event.payload()).unwrap())
                .unwrap();
        });
        let request = json!({
            "results": "__CHANNEL__:42",
            "args": {"version":"26.3", "seed":"0", "query": {
                "type":"structures", "kind":"abandoned_camp",
                "bounds":{"min_x":11,"min_z":-11,"max_x":11,"max_z":-11}
            }}
        });
        let started = invoke(&webview, "seed_map_query", request).unwrap();
        let (cb, index, msg) = rx.recv_timeout(Duration::from_secs(10)).unwrap();
        assert_eq!((cb, index), (42, 0));
        assert_eq!(msg["starts"], json!([{"chunk_x":11,"chunk_z":-11}]));
        let done = end_rx.recv_timeout(Duration::from_secs(10)).unwrap();
        assert_eq!(started["task_id"], json!(done.task_id));
        assert_eq!(done.state, TaskState::Succeeded);

        let tile = json!({"x":-1,"z":0,"zoom":0});
        let started = invoke(
            &webview,
            "seed_map_query",
            json!({
                "results":"__CHANNEL__:43", "args":{
                    "version":"1.12.2", "seed":"0", "query":{"type":"tiles","tiles":[tile]}
                }
            }),
        )
        .unwrap();
        let (cb, index, msg) = rx.recv_timeout(Duration::from_secs(10)).unwrap();
        assert_eq!((cb, index), (43, 0));
        assert_eq!(msg["type"], "tile");
        assert_eq!(msg["tile"], tile);
        let png: Vec<u8> = serde_json::from_value(msg["png"].clone()).unwrap();
        assert!(png.starts_with(b"\x89PNG\r\n\x1a\n"));
        let persisted = dir
            .path()
            .join("cache/seed-map/seedatlas-y64-v2/1.12.2/overworld/0/0/-1_0.png");
        assert_eq!(png, std::fs::read(persisted).unwrap());
        let done = end_rx.recv_timeout(Duration::from_secs(10)).unwrap();
        assert_eq!(started["task_id"], json!(done.task_id));
        assert_eq!(done.state, TaskState::Succeeded);
    }

    #[test]
    fn seed_saved_bounds_and_map_over_ipc() {
        let dir = tempfile::tempdir().unwrap();
        let paths = DataPaths::at(dir.path());
        let state = AppState::with_data(Ok(paths.clone()));
        let (tx, rx) = mpsc::channel();
        let app = setup(
            mock_builder().channel_interceptor(move |_, cb, index, body| {
                if let InvokeResponseBody::Json(json) = body {
                    tx.send((cb.0, index, serde_json::from_str::<Value>(json).unwrap()))
                        .unwrap();
                }
                true
            }),
            state,
        )
        .build(mock_context(noop_assets()))
        .unwrap();
        let webview = tauri::WebviewWindowBuilder::new(&app, "main", Default::default())
            .build()
            .unwrap();
        let (end_tx, end_rx) = mpsc::channel();
        app.listen(TASK_FINISHED, move |event| {
            end_tx
                .send(serde_json::from_str::<TaskFinished>(event.payload()).unwrap())
                .unwrap();
        });

        let created = invoke(
            &webview,
            "instance_create",
            json!({ "args": { "name": "SavedMapTest", "game_version": "26.3" } }),
        )
        .unwrap();
        let id = created["id"].as_str().unwrap();
        let region_dir = paths
            .instance_game_dir(id)
            .join("saves")
            .join("WorldA")
            .join("region");
        std::fs::create_dir_all(&region_dir).unwrap();

        // Build a minimal uncompressed (scheme=3) 26.3 chunk at (0, 0) with uniform grass_block.
        let mut nbt = Vec::new();
        let push_str = |out: &mut Vec<u8>, s: &str| {
            out.extend_from_slice(&(s.len() as u16).to_be_bytes());
            out.extend_from_slice(s.as_bytes());
        };
        nbt.push(10);
        push_str(&mut nbt, "");
        nbt.push(3);
        push_str(&mut nbt, "DataVersion");
        nbt.extend_from_slice(&4189i32.to_be_bytes());
        nbt.push(8);
        push_str(&mut nbt, "Status");
        push_str(&mut nbt, "minecraft:full");
        nbt.push(9);
        push_str(&mut nbt, "sections");
        nbt.push(10);
        nbt.extend_from_slice(&1i32.to_be_bytes());
        nbt.push(1);
        push_str(&mut nbt, "Y");
        nbt.push(4);
        nbt.push(10);
        push_str(&mut nbt, "block_states");
        nbt.push(9);
        push_str(&mut nbt, "palette");
        nbt.push(10);
        nbt.extend_from_slice(&1i32.to_be_bytes());
        nbt.push(8);
        push_str(&mut nbt, "Name");
        push_str(&mut nbt, "minecraft:grass_block");
        nbt.push(0); // end palette item
        nbt.push(0); // end block_states
        nbt.push(0); // end section
        nbt.push(0); // end root

        let mut mca = vec![0u8; 12288];
        mca[0..4].copy_from_slice(&((2u32 << 8) | 1).to_be_bytes());
        let exact_len = (nbt.len() + 1) as u32;
        mca[8192..8196].copy_from_slice(&exact_len.to_be_bytes());
        mca[8196] = 3;
        mca[8197..8197 + nbt.len()].copy_from_slice(&nbt);
        let mca_path = region_dir.join("r.0.0.mca");
        std::fs::write(&mca_path, &mca).unwrap();

        let bounds = invoke(
            &webview,
            "seed_saved_bounds",
            json!({ "args": { "instance": id, "world": "WorldA", "dimension": "overworld" } }),
        )
        .unwrap();
        assert_eq!(bounds["allocated_chunks"], 1);
        assert_eq!(bounds["region_files"], 1);
        assert_eq!(
            bounds["chunk_bounds"],
            json!({ "min_x": 0, "min_z": 0, "max_x": 0, "max_z": 0 })
        );

        let err = invoke(
            &webview,
            "seed_saved_bounds",
            json!({ "args": { "instance": id, "world": "../WorldA" } }),
        )
        .unwrap_err();
        assert_eq!(err["code"], ErrorCode::SeedInvalidInput.as_str());

        let tile = json!({ "x": 0, "z": 0, "zoom": 0 });
        let started = invoke(
            &webview,
            "seed_saved_map",
            json!({
                "results": "__CHANNEL__:44",
                "args": { "instance": id, "world": "WorldA", "tiles": [tile] }
            }),
        )
        .unwrap();
        let (cb, index, msg) = rx.recv_timeout(Duration::from_secs(10)).unwrap();
        assert_eq!((cb, index), (44, 0));
        assert_eq!(msg["tile"], tile);
        assert_eq!(msg["generated_pixels"], 256);
        let png: Vec<u8> = serde_json::from_value(msg["png"].clone()).unwrap();
        assert!(png.starts_with(b"\x89PNG\r\n\x1a\n"));
        let done = end_rx.recv_timeout(Duration::from_secs(10)).unwrap();
        assert_eq!(started["task_id"], json!(done.task_id));
        assert_eq!(done.state, TaskState::Succeeded);
        assert_eq!(std::fs::read(&mca_path).unwrap(), mca);
    }

    #[test]
    fn app_info_over_ipc() {
        let (_app, webview) = mock_app();
        let info = invoke(&webview, "app_info", json!({})).unwrap();
        assert_eq!(info["os"], std::env::consts::OS);
        assert_eq!(info["ms_login_enabled"], tmcl_auth::ms_login_enabled());
    }

    #[test]
    fn app_releases_over_ipc() {
        let releases = json!([
            { "tag_name": "v0.1.0-alpha.1", "name": "Alpha 1", "draft": false,
              "prerelease": true, "published_at": "2026-10-25T08:00:00Z",
              "html_url": "https://github.com/Jack-TJY/TMCL/releases/tag/v0.1.0-alpha.1" },
            { "tag_name": "v0.1.1", "name": null, "draft": false, "prerelease": false,
              "published_at": "2026-11-01T08:00:00Z",
              "html_url": "https://github.com/Jack-TJY/TMCL/releases/tag/v0.1.1" },
            { "tag_name": "v0.2.0", "name": "draft", "draft": true, "prerelease": false,
              "published_at": null, "html_url": "u" }
        ]);
        let server = tauri::async_runtime::block_on(TestServer::start([(
            "/releases",
            releases.to_string().into_bytes(),
        )]));
        let dir = tempfile::tempdir().unwrap();
        let mut state = AppState::with_data(Ok(DataPaths::at(dir.path())));
        state.releases_url = server.url("/releases");
        let (_app, webview) = mock_app_with(state);

        let list = invoke(&webview, "app_releases", json!({})).unwrap();
        let tags: Vec<&str> = list["releases"]
            .as_array()
            .unwrap()
            .iter()
            .map(|r| r["tag"].as_str().unwrap())
            .collect();
        assert_eq!(tags, ["v0.1.1", "v0.1.0-alpha.1"]);
        assert_eq!(list["releases"][0]["name"], "");
        assert_eq!(list["releases"][1]["prerelease"], true);

        // 1 小时内走 SQLite 缓存，不再联网。
        server.fail("/releases", [Fault::Status(500)]);
        let again = invoke(&webview, "app_releases", json!({})).unwrap();
        assert_eq!(again, list);
        assert_eq!(server.hits(), 1);
    }

    #[test]
    fn app_releases_without_cache_reports_error() {
        let server = tauri::async_runtime::block_on(TestServer::start([(
            "/releases",
            b"{\"message\": \"Not Found\"}".to_vec(),
        )]));
        let dir = tempfile::tempdir().unwrap();
        let mut state = AppState::with_data(Ok(DataPaths::at(dir.path())));
        state.releases_url = server.url("/releases");
        let (_app, webview) = mock_app_with(state);

        let err: AppError =
            serde_json::from_value(invoke(&webview, "app_releases", json!({})).unwrap_err())
                .unwrap();
        assert_eq!(err.code, ErrorCode::CommonJson);
    }

    #[test]
    fn invalid_args_return_structured_error() {
        let (_app, webview) = mock_app();
        let body = json!({ "args": { "steps": 0, "step_ms": 0 } });
        let err = invoke(&webview, "app_demo_task", body).unwrap_err();
        let err: AppError = serde_json::from_value(err).unwrap();
        assert_eq!(err.code, ErrorCode::CommonInternal);
    }

    #[test]
    fn demo_task_emits_progress_and_finished() {
        let (app, webview) = mock_app();
        let (progress_tx, progress_rx) = mpsc::channel();
        let (finished_tx, finished_rx) = mpsc::channel();
        app.listen(TASK_PROGRESS, move |event| {
            let progress: TaskProgress = serde_json::from_str(event.payload()).unwrap();
            progress_tx.send(progress).unwrap();
        });
        app.listen(TASK_FINISHED, move |event| {
            let finished: TaskFinished = serde_json::from_str(event.payload()).unwrap();
            finished_tx.send(finished).unwrap();
        });

        let body = json!({ "args": { "steps": 2, "step_ms": 0, "fail_at": 2 } });
        let started = invoke(&webview, "app_demo_task", body).unwrap();
        let finished = finished_rx.recv_timeout(Duration::from_secs(10)).unwrap();

        assert_eq!(started["task_id"], json!(finished.task_id));
        assert_eq!(finished.state, TaskState::Failed);
        assert_eq!(finished.error.unwrap().params["step"], "2");
        let first = progress_rx.try_recv().unwrap();
        assert_eq!(
            (first.task_id, first.done, first.total),
            (finished.task_id, 0, 2)
        );
    }

    /// 订阅 `task:finished`，返回接收端。
    fn finished_events(app: &tauri::App<MockRuntime>) -> mpsc::Receiver<TaskFinished> {
        let (tx, rx) = mpsc::channel();
        app.listen(TASK_FINISHED, move |event| {
            let finished: TaskFinished = serde_json::from_str(event.payload()).unwrap();
            let _ = tx.send(finished);
        });
        rx
    }

    #[test]
    fn task_list_and_cancel_over_ipc() {
        let (app, webview) = mock_app();
        let finished_rx = finished_events(&app);

        let body = json!({ "args": { "steps": 100, "step_ms": 50 } });
        let started = invoke(&webview, "app_demo_task", body).unwrap();
        let task_id = started["task_id"].clone();

        let list = invoke(&webview, "task_list", json!({})).unwrap();
        assert_eq!(list["tasks"][0]["task_id"], task_id);
        assert_eq!(list["tasks"][0]["status"], "running");
        assert_eq!(list["tasks"][0]["kind"], "app_demo");

        let cancel = json!({ "args": { "task_id": task_id } });
        let result = invoke(&webview, "task_cancel", cancel.clone()).unwrap();
        assert_eq!(result["cancelled"], true);
        let finished = finished_rx.recv_timeout(Duration::from_secs(10)).unwrap();
        assert_eq!(finished.state, TaskState::Cancelled);

        let list = invoke(&webview, "task_list", json!({})).unwrap();
        assert_eq!(list["tasks"][0]["status"], "cancelled");
        assert!(list["tasks"][0]["finished_at"].is_number());
        let again = invoke(&webview, "task_cancel", cancel).unwrap();
        assert_eq!(again["cancelled"], false);
    }

    const MANIFEST: &str = r#"{
        "latest": {"release": "1.20.1", "snapshot": "23w31a"},
        "versions": [
            {"id": "23w31a", "type": "snapshot", "url": "http://127.0.0.1:1/23w31a.json",
             "releaseTime": "2023-08-01T00:00:00+00:00",
             "sha1": "1111111111111111111111111111111111111111"},
            {"id": "1.20.1", "type": "release", "url": "http://127.0.0.1:1/1.20.1.json",
             "releaseTime": "2023-06-12T13:25:51+00:00",
             "sha1": "38d412af3b247e485c7f7e50ac25febc4e79ab1d"}
        ]
    }"#;

    /// 本地清单服务器 + 临时数据目录。
    fn game_app() -> (
        tauri::App<MockRuntime>,
        tauri::WebviewWindow<MockRuntime>,
        TestServer,
        tempfile::TempDir,
    ) {
        let server = tauri::async_runtime::block_on(TestServer::start([(
            "/manifest.json",
            MANIFEST.as_bytes().to_vec(),
        )]));
        let dir = tempfile::tempdir().unwrap();
        let mut state = AppState::with_data(Ok(DataPaths::at(dir.path())));
        state.game.manifest_url = server.url("/manifest.json");
        let (app, webview) = mock_app_with(state);
        (app, webview, server, dir)
    }

    #[test]
    fn game_version_list_over_ipc() {
        let (_app, webview, server, _dir) = game_app();
        let list = invoke(&webview, "game_version_list", json!({})).unwrap();
        assert_eq!(list["latest_release"], "1.20.1");
        assert_eq!(list["versions"][0]["id"], "23w31a");
        assert_eq!(list["versions"][0]["kind"], "snapshot");
        assert_eq!(
            list["versions"][1]["release_time"],
            "2023-06-12T13:25:51+00:00"
        );
        assert!(list["stale"].is_null());
        // 第二次读取命中 SQLite 缓存，不再请求服务器。
        let again = invoke(&webview, "game_version_list", json!({})).unwrap();
        assert_eq!(again, list);
        assert_eq!(server.hits(), 1);
        // 刷新时强制联网；失败则退回缓存并给出原因。
        server.fail("/manifest.json", (0..10).map(|_| Fault::Status(503)));
        let stale = invoke(
            &webview,
            "game_version_list",
            json!({ "args": { "refresh": true } }),
        )
        .unwrap();
        assert_eq!(stale["versions"], list["versions"]);
        assert_eq!(stale["stale"]["code"], "NET_HTTP_STATUS");
        assert!(server.hits() > 1);
    }

    #[test]
    fn game_install_reports_failure_through_task() {
        let (app, webview, _server, _dir) = game_app();
        let finished_rx = finished_events(&app);

        let bad = invoke(
            &webview,
            "game_install",
            json!({ "args": { "version_id": "../x" } }),
        );
        let err: AppError = serde_json::from_value(bad.unwrap_err()).unwrap();
        assert_eq!(err.code, ErrorCode::CommonInternal);

        let body = json!({ "args": { "version_id": "9.9.9" } });
        let started = invoke(&webview, "game_install", body).unwrap();
        let finished = finished_rx.recv_timeout(Duration::from_secs(10)).unwrap();
        assert_eq!(started["task_id"], json!(finished.task_id));
        assert_eq!(finished.state, TaskState::Failed);
        assert_eq!(finished.error.unwrap().code, ErrorCode::GameVersionNotFound);
    }

    /// 调用一个返回 `TaskStarted` 的命令并等它结束。
    fn run_task(
        webview: &tauri::WebviewWindow<MockRuntime>,
        finished_rx: &mpsc::Receiver<TaskFinished>,
        cmd: &str,
        body: Value,
    ) -> TaskFinished {
        let started = invoke(webview, cmd, body).unwrap();
        let finished = finished_rx.recv_timeout(Duration::from_secs(10)).unwrap();
        assert_eq!(started["task_id"], json!(finished.task_id));
        finished
    }

    fn instance_ids(webview: &tauri::WebviewWindow<MockRuntime>) -> Vec<String> {
        let list = invoke(webview, "instance_list", json!({})).unwrap();
        list["instances"]
            .as_array()
            .unwrap()
            .iter()
            .map(|i| i["id"].as_str().unwrap().to_owned())
            .collect()
    }

    #[test]
    fn instance_crud_over_ipc() {
        let dir = tempfile::tempdir().unwrap();
        let (_app, webview) = mock_app_with(AppState::with_data(Ok(DataPaths::at(dir.path()))));
        assert!(instance_ids(&webview).is_empty());

        let body = json!({ "args": { "name": " 生存 ", "game_version": "1.20.1",
            "loader": { "kind": "fabric", "version": "0.16.5" } } });
        let created = invoke(&webview, "instance_create", body).unwrap();
        let id = created["id"].clone();
        assert_eq!(created["name"], "生存");
        assert_eq!(instance_ids(&webview), [id.as_str().unwrap()]);

        let renamed = invoke(
            &webview,
            "instance_rename",
            json!({ "args": { "id": id, "name": "新名字" } }),
        )
        .unwrap();
        assert_eq!(renamed["name"], "新名字");

        let mut config = invoke(&webview, "instance_get", json!({ "args": { "id": id } })).unwrap();
        config["memory"]["max_mb"] = json!(8192);
        let saved = invoke(
            &webview,
            "instance_save",
            json!({ "args": { "config": config } }),
        )
        .unwrap();
        assert_eq!(saved["memory"]["max_mb"], 8192);

        let bad = invoke(
            &webview,
            "instance_rename",
            json!({ "args": { "id": id, "name": "" } }),
        );
        let err: AppError = serde_json::from_value(bad.unwrap_err()).unwrap();
        assert_eq!(err.code, ErrorCode::InstanceInvalidName);

        invoke(&webview, "instance_delete", json!({ "args": { "id": id } })).unwrap();
        assert!(instance_ids(&webview).is_empty());
        let missing = invoke(&webview, "instance_get", json!({ "args": { "id": id } }));
        let err: AppError = serde_json::from_value(missing.unwrap_err()).unwrap();
        assert_eq!(err.code, ErrorCode::InstanceNotFound);
    }

    #[test]
    fn instance_tasks_over_ipc() {
        let dir = tempfile::tempdir().unwrap();
        let paths = DataPaths::at(dir.path().join("tmcl-data"));
        let (app, webview) = mock_app_with(AppState::with_data(Ok(paths.clone())));
        let finished_rx = finished_events(&app);

        let body = json!({ "args": { "name": "源", "game_version": "1.20.1" } });
        let id = invoke(&webview, "instance_create", body).unwrap()["id"].clone();
        let game = paths.instance_game_dir(id.as_str().unwrap());
        std::fs::create_dir_all(game.join("saves/world")).unwrap();
        std::fs::create_dir_all(game.join("mods")).unwrap();
        std::fs::write(game.join("mods/a.jar"), b"jar").unwrap();
        std::fs::write(game.join("saves/world/level.dat"), b"dat").unwrap();

        let entries = invoke(
            &webview,
            "instance_game_entries",
            json!({ "args": { "id": id } }),
        )
        .unwrap();
        assert_eq!(entries["entries"], json!(["mods", "saves"]));

        let body = json!({ "args": { "id": id, "name": "副本", "include_saves": false } });
        let finished = run_task(&webview, &finished_rx, "instance_duplicate", body);
        assert_eq!(finished.state, TaskState::Succeeded);
        assert_eq!(instance_ids(&webview).len(), 2);

        let pack = dir.path().join("out.tmclpack");
        let body = json!({ "args": { "id": id, "dest": pack, "include": ["mods"] } });
        let finished = run_task(&webview, &finished_rx, "instance_export", body);
        assert_eq!(finished.state, TaskState::Succeeded);
        assert!(pack.is_file());

        let body = json!({ "args": { "pack": pack } });
        let finished = run_task(&webview, &finished_rx, "instance_import", body);
        assert_eq!(finished.state, TaskState::Succeeded);
        assert_eq!(instance_ids(&webview).len(), 3);

        let not_pack = dir.path().join("bad.tmclpack");
        std::fs::write(&not_pack, b"not a zip").unwrap();
        let body = json!({ "args": { "pack": not_pack } });
        let finished = run_task(&webview, &finished_rx, "instance_import", body);
        assert_eq!(finished.error.unwrap().code, ErrorCode::InstancePackInvalid);

        let relative = invoke(
            &webview,
            "instance_import",
            json!({ "args": { "pack": "x.tmclpack" } }),
        );
        assert!(relative.is_err());
    }

    #[test]
    fn instance_refresh_marks_corrupted() {
        let dir = tempfile::tempdir().unwrap();
        let paths = DataPaths::at(dir.path());
        let (_app, webview) = mock_app_with(AppState::with_data(Ok(paths.clone())));
        let body = json!({ "args": { "name": "a", "game_version": "1.20.1" } });
        let id = invoke(&webview, "instance_create", body).unwrap()["id"].clone();

        std::fs::write(paths.instance_file(id.as_str().unwrap()), b"{ broken").unwrap();
        let list = invoke(&webview, "instance_refresh", json!({})).unwrap();
        assert_eq!(list["instances"][0]["id"], id);
        assert_eq!(list["instances"][0]["error"], "INSTANCE_CORRUPTED");
    }

    #[test]
    fn instance_open_dir_rejects_unknown_instance() {
        let dir = tempfile::tempdir().unwrap();
        let (_app, webview) = mock_app_with(AppState::with_data(Ok(DataPaths::at(dir.path()))));
        let err = invoke(
            &webview,
            "instance_open_dir",
            json!({ "args": { "id": "missing" } }),
        )
        .unwrap_err();
        assert_eq!(err["code"], "INSTANCE_NOT_FOUND");
    }

    #[test]
    fn layout_get_and_save_over_ipc() {
        let dir = tempfile::tempdir().unwrap();
        let paths = DataPaths::at(dir.path());
        let (_app, webview) = mock_app_with(AppState::with_data(Ok(paths.clone())));

        let empty = invoke(&webview, "layout_get", json!({})).unwrap();
        assert_eq!(empty["widgets"], Value::Null);

        let widgets = json!([{ "uid": "a", "type": "start-game", "x": 0, "y": 0, "w": 6, "h": 4,
            "settings": { "instance": null } }]);
        invoke(
            &webview,
            "layout_save",
            json!({ "args": { "widgets": widgets } }),
        )
        .unwrap();
        assert!(paths.ui_layout_file().is_file());
        let saved = invoke(&webview, "layout_get", json!({})).unwrap();
        assert_eq!(saved["widgets"], widgets);
        assert_eq!(saved["skipped"], 0);

        let bad = json!([{ "uid": "a", "type": "x", "x": 11, "y": 0, "w": 2, "h": 1 }]);
        let err = invoke(
            &webview,
            "layout_save",
            json!({ "args": { "widgets": bad } }),
        );
        assert_eq!(err.unwrap_err()["code"], "COMMON_INTERNAL");
    }

    #[test]
    fn appearance_import_read_and_missing_background_over_ipc() {
        let dir = tempfile::tempdir().unwrap();
        let paths = DataPaths::at(dir.path().join("data"));
        let (_app, webview) = mock_app_with(AppState::with_data(Ok(paths.clone())));
        let source = dir.path().join("photo.png");
        let png = b"\x89PNG\r\n\x1a\n-image-bytes".to_vec();
        std::fs::write(&source, &png).unwrap();

        let body = json!({ "args": { "path": source.display().to_string() } });
        let imported = invoke(&webview, "appearance_import_background", body).unwrap();
        let image = imported["image"].as_str().unwrap();
        assert!(paths.ui_backgrounds_dir().join(image).is_file());

        // 读取命令返回原始字节，前端得到 ArrayBuffer。
        let body = json!({ "args": { "image": image } });
        match invoke_body(&webview, "appearance_read_background", body).unwrap() {
            InvokeResponseBody::Raw(bytes) => assert_eq!(bytes, png),
            other => panic!("应返回二进制，实际为 {other:?}"),
        }

        let body = json!({ "args": { "image": "bg-0.png" } });
        let err = invoke(&webview, "appearance_read_background", body).unwrap_err();
        assert_eq!(err["code"], "APPEARANCE_IMAGE_MISSING");

        let theme_pack = dir.path().join("sample.tmcltheme");
        let relative_err = invoke(
            &webview,
            "appearance_export_theme",
            json!({ "args": { "dest": "rel.tmcltheme" } }),
        )
        .unwrap_err();
        assert_eq!(relative_err["code"], "COMMON_INTERNAL");

        invoke(
            &webview,
            "appearance_export_theme",
            json!({ "args": { "dest": theme_pack.display().to_string() } }),
        )
        .unwrap();
        assert!(theme_pack.is_file());

        let imported_theme = invoke(
            &webview,
            "appearance_import_theme",
            json!({ "args": { "path": theme_pack.display().to_string() } }),
        )
        .unwrap();
        assert_eq!(imported_theme["layout_updated"], false);
        assert_eq!(imported_theme["settings"]["theme"], "system");

        let bad_pack = dir.path().join("invalid.tmcltheme");
        std::fs::write(&bad_pack, b"broken").unwrap();
        let bad_err = invoke(
            &webview,
            "appearance_import_theme",
            json!({ "args": { "path": bad_pack.display().to_string() } }),
        )
        .unwrap_err();
        assert_eq!(bad_err["code"], "APPEARANCE_THEME_INVALID");
    }

    #[test]
    fn settings_get_and_set_over_ipc() {
        let dir = tempfile::tempdir().unwrap();
        let (app, webview) = mock_app_with(AppState::with_data(Ok(DataPaths::at(dir.path()))));

        let snapshot = invoke(&webview, "settings_get", json!({})).unwrap();
        assert_eq!(snapshot["data_dir"], dir.path().display().to_string());
        assert_eq!(snapshot["config_backup"], Value::Null);
        let mut settings = snapshot["settings"].clone();
        assert_eq!(settings["theme"], "system");
        assert_eq!(settings["appearance"]["window_material"], true);

        settings["theme"] = json!("dark");
        settings["appearance"]["accent"] = json!("#0078D4");
        settings["download"]["max_concurrency"] = json!(4);
        let saved = invoke(
            &webview,
            "settings_set",
            json!({ "args": { "settings": settings } }),
        )
        .unwrap();
        assert_eq!(saved, settings);
        let state = app.state::<AppState>();
        assert_eq!(state.downloader().unwrap().options().concurrency, 4);

        let again = invoke(&webview, "settings_get", json!({})).unwrap();
        assert_eq!(again["settings"], settings);

        settings["memory"]["max_mb"] = json!(1);
        let bad = invoke(
            &webview,
            "settings_set",
            json!({ "args": { "settings": settings } }),
        );
        let err: AppError = serde_json::from_value(bad.unwrap_err()).unwrap();
        assert_eq!(err.code, ErrorCode::CommonInternal);
        assert_eq!(err.params["max_mb"], "false");
    }

    #[test]
    fn settings_language_over_ipc() {
        let dir = tempfile::tempdir().unwrap();
        let (_app, webview) = mock_app_with(AppState::with_data(Ok(DataPaths::at(dir.path()))));

        // 首次启动还没有 config.json。
        let first = invoke(&webview, "settings_get_language", json!({})).unwrap();
        assert_eq!(first, json!({ "language": null }));

        invoke(
            &webview,
            "settings_set_language",
            json!({ "args": { "language": "zh-CN" } }),
        )
        .unwrap();
        let saved = invoke(&webview, "settings_get_language", json!({})).unwrap();
        assert_eq!(saved, json!({ "language": "zh-CN" }));

        // 整体保存其他设置不改界面语言。
        let mut settings = invoke(&webview, "settings_get", json!({})).unwrap()["settings"].clone();
        settings["theme"] = json!("dark");
        invoke(
            &webview,
            "settings_set",
            json!({ "args": { "settings": settings } }),
        )
        .unwrap();
        let kept = invoke(&webview, "settings_get_language", json!({})).unwrap();
        assert_eq!(kept, saved);

        for bad in ["zh_CN", "", "x".repeat(36).as_str()] {
            let err: AppError = serde_json::from_value(
                invoke(
                    &webview,
                    "settings_set_language",
                    json!({ "args": { "language": bad } }),
                )
                .unwrap_err(),
            )
            .unwrap();
            assert_eq!(err.code, ErrorCode::CommonInternal, "{bad}");
        }
        let unchanged = invoke(&webview, "settings_get_language", json!({})).unwrap();
        assert_eq!(unchanged, saved);
    }

    /// 打开数据目录的成功路径会启动系统文件管理器，CI 中只测数据目录不可用时的错误透传。
    #[test]
    fn settings_open_data_dir_without_data_dir() {
        let state = AppState::with_data(Err(AppError::new(ErrorCode::CommonDataDirUnavailable)));
        let (_app, webview) = mock_app_with(state);
        let err: AppError = serde_json::from_value(
            invoke(&webview, "settings_open_data_dir", json!({})).unwrap_err(),
        )
        .unwrap();
        assert_eq!(err.code, ErrorCode::CommonDataDirUnavailable);
    }

    #[test]
    fn sync_capture_preview_apply_restore_over_ipc() {
        let dir = tempfile::tempdir().unwrap();
        let paths = DataPaths::at(dir.path());
        let (_app, webview) = mock_app_with(AppState::with_data(Ok(paths.clone())));
        let create = |name: &str, version: &str| {
            let body = json!({ "args": { "name": name, "game_version": version } });
            invoke(&webview, "instance_create", body).unwrap()["id"].clone()
        };
        let source = create("新", "1.20.1");
        let target = create("旧", "1.12.2");
        let target_game = paths.instance_game_dir(target.as_str().unwrap());
        std::fs::write(
            paths
                .instance_game_dir(source.as_str().unwrap())
                .join("options.txt"),
            "version:3465
key_key.jump:key.keyboard.j
fov:0.5
",
        )
        .unwrap();
        let original = "version:1343
key_key.jump:57
fov:0.0
";
        let err = invoke(
            &webview,
            "sync_capture",
            json!({ "args": { "instance_id": target } }),
        )
        .unwrap_err();
        assert_eq!(err["code"], "SYNC_SOURCE_NO_OPTIONS");
        assert_eq!(err["params"]["id"], target);
        std::fs::write(target_game.join("options.txt"), original).unwrap();

        let empty = invoke(&webview, "sync_get_master", json!({})).unwrap();
        assert_eq!(empty["profile"], Value::Null);
        let targets = json!({ "args": { "instance_ids": [target], "categories": ["keys"] } });
        let err = invoke(&webview, "sync_preview", targets.clone()).unwrap_err();
        assert_eq!(err["code"], "SYNC_NO_MASTER");
        let err = invoke(&webview, "sync_apply", targets.clone()).unwrap_err();
        assert_eq!(err["code"], "SYNC_NO_MASTER");
        let err = invoke(
            &webview,
            "sync_capture",
            json!({ "args": { "instance_id": "missing" } }),
        );
        assert_eq!(err.unwrap_err()["code"], "INSTANCE_NOT_FOUND");

        let master = invoke(
            &webview,
            "sync_capture",
            json!({ "args": { "instance_id": source } }),
        )
        .unwrap();
        assert_eq!(master["source_version"], "1.20.1");
        assert_eq!(
            master["options"],
            json!([{ "key": "key_key.jump", "value": "key.keyboard.j" },
                { "key": "fov", "value": "0.5" }])
        );
        let saved = invoke(&webview, "sync_get_master", json!({})).unwrap();
        assert_eq!(saved["profile"], master);

        let preview = invoke(&webview, "sync_preview", targets.clone()).unwrap();
        assert_eq!(
            preview["targets"][0]["changes"],
            json!([{ "key": "key_key.jump", "category": "keys", "old": "57", "new": "36" }])
        );
        assert_eq!(preview["targets"][0]["has_backup"], false);

        let applied = invoke(&webview, "sync_apply", targets.clone()).unwrap();
        assert_eq!(applied["targets"][0]["changed"], 1);
        assert!(applied["targets"][0]["backup"].is_string());
        let written = std::fs::read_to_string(target_game.join("options.txt")).unwrap();
        assert_eq!(
            written,
            "version:1343
key_key.jump:36
fov:0.0
"
        );

        let body = json!({ "args": { "instance_id": target } });
        let restored = invoke(&webview, "sync_restore", body.clone()).unwrap();
        assert_eq!(restored["restored"], true);
        let back = std::fs::read_to_string(target_game.join("options.txt")).unwrap();
        assert_eq!(back, original);
        assert_eq!(
            invoke(&webview, "sync_restore", body).unwrap()["restored"],
            false
        );

        let options = json!([{ "key": "fov", "value": "1.0" }]);
        let edited = invoke(
            &webview,
            "sync_save_master",
            json!({ "args": { "options": options } }),
        )
        .unwrap();
        assert_eq!(edited["source_instance"], Value::Null);
        let bad = json!([{ "key": "a:b", "value": "1" }]);
        let err = invoke(
            &webview,
            "sync_save_master",
            json!({ "args": { "options": bad } }),
        );
        assert_eq!(err.unwrap_err()["code"], "SYNC_MASTER_INVALID");

        let auto = invoke(&webview, "sync_get_auto", json!({})).unwrap();
        assert_eq!(auto["enabled"], false);
        let on = json!({ "enabled": true, "categories": ["keys"] });
        let saved = invoke(&webview, "sync_set_auto", json!({ "args": on })).unwrap();
        assert_eq!(saved, on);
        assert_eq!(invoke(&webview, "sync_get_auto", json!({})).unwrap(), on);
    }

    fn state_with_memory_secrets(dir: &std::path::Path) -> (AppState, Arc<MemorySecretStore>) {
        let secrets = Arc::new(MemorySecretStore::default());
        let mut state = AppState::with_data(Ok(DataPaths::at(dir)));
        state.secrets = secrets.clone();
        (state, secrets)
    }

    #[test]
    fn auth_accounts_over_ipc() {
        let dir = tempfile::tempdir().unwrap();
        let (state, secrets) = state_with_memory_secrets(dir.path());
        let (_app, webview) = mock_app_with(state);

        let list = invoke(&webview, "auth_list", json!({})).unwrap();
        assert_eq!(list, json!({ "accounts": [], "default_id": null }));

        let dev = invoke(
            &webview,
            "auth_add_offline",
            json!({ "args": { "name": "Dev" } }),
        )
        .unwrap();
        assert_eq!(dev["kind"], "offline");
        assert_eq!(dev["uuid"], "380df991-f603-344c-a090-369bad2a924a");
        assert_eq!(dev["server"], Value::Null);
        let notch = invoke(
            &webview,
            "auth_add_offline",
            json!({ "args": { "name": "Notch" } }),
        )
        .unwrap();

        let list = invoke(&webview, "auth_list", json!({})).unwrap();
        assert_eq!(list["accounts"].as_array().unwrap().len(), 2);
        assert_eq!(list["default_id"], notch["id"]);

        invoke(
            &webview,
            "auth_set_default",
            json!({ "args": { "id": dev["id"] } }),
        )
        .unwrap();
        let list = invoke(&webview, "auth_list", json!({})).unwrap();
        assert_eq!(list["default_id"], dev["id"]);

        invoke(
            &webview,
            "auth_remove",
            json!({ "args": { "id": dev["id"] } }),
        )
        .unwrap();
        let list = invoke(&webview, "auth_list", json!({})).unwrap();
        assert_eq!(list["default_id"], notch["id"]);

        for (cmd, args) in [
            ("auth_set_default", json!({ "id": "missing" })),
            ("auth_remove", json!({ "id": "missing" })),
        ] {
            let err: AppError =
                serde_json::from_value(invoke(&webview, cmd, json!({ "args": args })).unwrap_err())
                    .unwrap();
            assert_eq!(err.code, ErrorCode::AuthAccountNotFound, "{cmd}");
        }
        let err: AppError = serde_json::from_value(
            invoke(
                &webview,
                "auth_add_offline",
                json!({ "args": { "name": "a b" } }),
            )
            .unwrap_err(),
        )
        .unwrap();
        assert_eq!(err.code, ErrorCode::AuthOfflineInvalidName);
        assert!(secrets.keys().is_empty());
    }

    #[test]
    fn auth_authlib_server_rejects_non_skin_site() {
        let rt = tokio::runtime::Runtime::new().unwrap();
        let server = rt.block_on(TestServer::start([("/", b"<html></html>".to_vec())]));
        let (_app, webview) = mock_app();
        let body = json!({ "args": { "api_url": server.url("/") } });
        let err: AppError =
            serde_json::from_value(invoke(&webview, "auth_authlib_server", body).unwrap_err())
                .unwrap();
        assert_eq!(err.code, ErrorCode::AuthAuthlibServerInvalid);
    }

    /// 本地服务器同时作为皮肤站首页与 Yggdrasil API 根（TestServer 不区分请求方法）。
    fn authlib_server() -> TestServer {
        let profile = json!({ "id": "0b6f4c2a9d3e4f8a8b1c2d3e4f5a6b7c", "name": "Steve" });
        let metadata = json!({
            "meta": { "serverName": "Test Skin", "implementationName": "test" },
            "skinDomains": ["127.0.0.1"],
            "signaturePublickey": "-----BEGIN PUBLIC KEY-----\n-----END PUBLIC KEY-----\n"
        });
        let session = json!({
            "accessToken": "test-access",
            "clientToken": "test-client",
            "availableProfiles": [profile],
            "selectedProfile": profile,
        });
        tauri::async_runtime::block_on(TestServer::start([
            ("/", metadata.to_string().into_bytes()),
            ("/authserver/authenticate", session.to_string().into_bytes()),
        ]))
    }

    #[test]
    fn auth_add_authlib_over_ipc() {
        let server = authlib_server();
        let api_url = server.url("");
        let dir = tempfile::tempdir().unwrap();
        let (state, secrets) = state_with_memory_secrets(dir.path());
        let (_app, webview) = mock_app_with(state);

        let body = json!({ "args": { "api_url": server.url("/") } });
        let resolved = invoke(&webview, "auth_authlib_server", body).unwrap();
        assert_eq!(resolved, json!({ "api_url": api_url, "name": "Test Skin" }));

        invoke(
            &webview,
            "auth_add_offline",
            json!({ "args": { "name": "Dev" } }),
        )
        .unwrap();
        let body = json!({ "args": { "api_url": server.url("/"),
            "username": "steve@example.com", "password": "secret" } });
        let account = invoke(&webview, "auth_add_authlib", body).unwrap();
        assert_eq!(account["kind"], "authlib");
        assert_eq!(account["name"], "Steve");
        assert_eq!(account["uuid"], "0b6f4c2a-9d3e-4f8a-8b1c-2d3e4f5a6b7c");
        assert_eq!(account["server"], resolved);

        let list = invoke(&webview, "auth_list", json!({})).unwrap();
        assert_eq!(list["accounts"].as_array().unwrap().len(), 2);
        assert_eq!(list["default_id"], account["id"]);
        let stored = tmcl_auth::accounts::secret(secrets.as_ref(), account["id"].as_str().unwrap())
            .unwrap()
            .unwrap();
        assert!(stored.contains("test-access"));
        assert!(!stored.contains("secret"), "密码不应保存");
    }

    /// 本地服务器模拟整条微软登录链路（TestServer 不区分请求方法）。
    fn ms_server() -> TestServer {
        let profile = r#"{"id":"0b6f4c2a9d3e4f8a8b1c2d3e4f5a6b7c","name":"Steve"}"#;
        let xbl = r#"{"Token":"test-xbl","DisplayClaims":{"xui":[{"uhs":"0"}]}}"#;
        let routes: [(&str, &str); 7] = [
            (
                "/oauth/devicecode",
                r#"{"user_code":"TMCLTEST","device_code":"test-device","verification_uri":"https://www.microsoft.com/link","expires_in":900,"interval":0}"#,
            ),
            (
                "/oauth/token",
                r#"{"access_token":"test-ms","refresh_token":"test-refresh"}"#,
            ),
            ("/xbl/user/authenticate", xbl),
            ("/xsts/xsts/authorize", xbl),
            (
                "/mc/authentication/login_with_xbox",
                r#"{"access_token":"test-mc","expires_in":86400}"#,
            ),
            (
                "/mc/entitlements/mcstore",
                r#"{"items":[{"name":"game_minecraft"}]}"#,
            ),
            ("/mc/minecraft/profile", profile),
        ];
        tauri::async_runtime::block_on(TestServer::start(
            routes.map(|(path, body)| (path, body.as_bytes().to_vec())),
        ))
    }

    #[test]
    fn auth_ms_login_over_ipc() {
        let server = ms_server();
        let dir = tempfile::tempdir().unwrap();
        let (mut state, secrets) = state_with_memory_secrets(dir.path());
        let endpoints = tmcl_auth::Endpoints::with_bases(
            &server.url("/oauth"),
            &server.url("/xbl"),
            &server.url("/xsts"),
            &server.url("/mc"),
        );
        state.ms = tmcl_auth::MsClient::new("00000000-0000-0000-0000-000000000000", endpoints);
        let (app, webview) = mock_app_with(state);
        let finished_rx = finished_events(&app);
        let (code_tx, code_rx) = mpsc::channel();
        app.listen(crate::events::AUTH_DEVICE_CODE, move |event| {
            let _ = code_tx.send(serde_json::from_str::<Value>(event.payload()).unwrap());
        });

        let started = invoke(&webview, "auth_ms_begin", json!({})).unwrap();
        let code = code_rx.recv_timeout(Duration::from_secs(10)).unwrap();
        assert_eq!(
            code,
            json!({ "task_id": started["task_id"], "user_code": "TMCLTEST",
                "verification_uri": "https://www.microsoft.com/link", "expires_in": 900 })
        );
        let finished = finished_rx.recv_timeout(Duration::from_secs(10)).unwrap();
        assert_eq!(finished.state, TaskState::Succeeded, "{:?}", finished.error);

        let list = invoke(&webview, "auth_list", json!({})).unwrap();
        let account = &list["accounts"][0];
        assert_eq!(account["kind"], "microsoft");
        assert_eq!(account["name"], "Steve");
        assert_eq!(account["uuid"], "0b6f4c2a-9d3e-4f8a-8b1c-2d3e4f5a6b7c");
        assert_eq!(list["default_id"], account["id"]);
        let id = account["id"].as_str().unwrap();
        let stored = tmcl_auth::accounts::secret(secrets.as_ref(), id)
            .unwrap()
            .unwrap();
        assert!(stored.contains("test-mc") && stored.contains("test-refresh"));
    }

    #[test]
    fn auth_ms_disabled_and_page_check() {
        let mut state = AppState::new();
        state.ms = Err(AppError::new(ErrorCode::AuthMsDisabled));
        let (_app, webview) = mock_app_with(state);
        let err: AppError =
            serde_json::from_value(invoke(&webview, "auth_ms_begin", json!({})).unwrap_err())
                .unwrap();
        assert_eq!(err.code, ErrorCode::AuthMsDisabled);
        let body = json!({ "args": { "uri": "https://evil.test/link" } });
        let err: AppError = serde_json::from_value(
            invoke(&webview, "auth_ms_open_verification", body).unwrap_err(),
        )
        .unwrap();
        assert_eq!(err.code, ErrorCode::CommonInternal);
    }

    #[test]
    fn launch_with_unknown_account_id() {
        let dir = tempfile::tempdir().unwrap();
        let (state, _) = state_with_memory_secrets(dir.path());
        let (_app, webview) = mock_app_with(state);
        let body = json!({ "args": { "name": "x", "game_version": "1.20.1" } });
        let id = invoke(&webview, "instance_create", body).unwrap()["id"].clone();
        let body = json!({ "args": { "instance_id": id,
            "account": { "kind": "account", "id": "missing" } } });
        let err: AppError =
            serde_json::from_value(invoke(&webview, "launch_start", body).unwrap_err()).unwrap();
        assert_eq!(err.code, ErrorCode::AuthAccountNotFound);
    }

    #[test]
    fn launch_rejects_unknown_instance_and_bad_name() {
        let dir = tempfile::tempdir().unwrap();
        let (_app, webview) = mock_app_with(AppState::with_data(Ok(DataPaths::at(dir.path()))));
        let body = json!({ "args": { "instance_id": "00000000-0000-0000-0000-000000000000",
            "account": { "kind": "offline", "name": "Dev" } } });
        let err: AppError =
            serde_json::from_value(invoke(&webview, "launch_start", body).unwrap_err()).unwrap();
        assert_eq!(err.code, ErrorCode::InstanceNotFound);

        let body = json!({ "args": { "name": "x", "game_version": "1.20.1" } });
        let id = invoke(&webview, "instance_create", body).unwrap()["id"].clone();
        let body = json!({ "args": { "instance_id": id,
            "account": { "kind": "offline", "name": "a b" } } });
        let err: AppError =
            serde_json::from_value(invoke(&webview, "launch_start", body).unwrap_err()).unwrap();
        assert_eq!(err.code, ErrorCode::AuthOfflineInvalidName);

        let kill = json!({ "args": { "instance_id": id } });
        assert_eq!(
            invoke(&webview, "launch_kill", kill).unwrap()["killed"],
            false
        );
        let running = invoke(&webview, "launch_running", json!({})).unwrap();
        assert_eq!(running["games"], json!([]));
    }

    #[test]
    fn failed_launch_task_releases_the_instance() {
        let dir = tempfile::tempdir().unwrap();
        let paths = DataPaths::at(dir.path());
        let (app, webview) = mock_app_with(AppState::with_data(Ok(paths.clone())));
        let finished_rx = finished_events(&app);
        // 无需下载任何文件的自定义版本 + 无效的手动 Java：任务在选择 Java 时失败。
        let version_dir = paths.shared_versions_dir().join("custom");
        std::fs::create_dir_all(&version_dir).unwrap();
        std::fs::write(
            version_dir.join("custom.json"),
            r#"{"id":"custom","type":"release","mainClass":"Main","libraries":[]}"#,
        )
        .unwrap();
        let body = json!({ "args": { "name": "x", "game_version": "custom" } });
        let mut config = invoke(&webview, "instance_create", body).unwrap();
        config["java"] = json!({ "mode": "path", "path": dir.path().join("no-java") });
        invoke(
            &webview,
            "instance_save",
            json!({ "args": { "config": config } }),
        )
        .unwrap();

        let body = json!({ "args": { "instance_id": config["id"],
            "account": { "kind": "offline", "name": "Dev" } } });
        for _ in 0..2 {
            let started = invoke(&webview, "launch_start", body.clone()).unwrap();
            let finished = finished_rx.recv_timeout(Duration::from_secs(10)).unwrap();
            assert_eq!(started["task_id"], json!(finished.task_id));
            assert_eq!(finished.state, TaskState::Failed);
            assert_eq!(finished.error.unwrap().code, ErrorCode::JavaProbeFailed);
        }
        let list = invoke(&webview, "task_list", json!({})).unwrap();
        assert_eq!(list["tasks"][0]["kind"], "launch");
    }
    /// 本地加载器元数据服务器 + 临时数据目录，带一个继承自本地自定义版本 `custom` 的实例。
    fn loader_app() -> (
        tauri::App<MockRuntime>,
        tauri::WebviewWindow<MockRuntime>,
        TestServer,
        tempfile::TempDir,
        Value,
    ) {
        let server = tauri::async_runtime::block_on(TestServer::start([(
            "/fabric/v2/versions/loader/custom",
            br#"[{"loader":{"version":"0.17.0","stable":false}},
                 {"loader":{"version":"0.16.5","stable":true}}]"#
                .to_vec(),
        )]));
        let dir = tempfile::tempdir().unwrap();
        let paths = DataPaths::at(dir.path());
        let version_dir = paths.shared_versions_dir().join("custom");
        std::fs::create_dir_all(&version_dir).unwrap();
        std::fs::write(
            version_dir.join("custom.json"),
            r#"{"id":"custom","type":"release","mainClass":"Main","libraries":[]}"#,
        )
        .unwrap();
        let mut state = AppState::with_data(Ok(paths));
        state.game.manifest_url = server.url("/manifest.json");
        state.loader.fabric_meta = server.url("/fabric");
        state.modrinth = tmcl_resources::modrinth::ModrinthClient::with_base(
            &tmcl_net::HttpClient::new().unwrap(),
            &server.url("/v2"),
        );
        let (app, webview) = mock_app_with(state);
        let body = json!({ "args": { "name": "x", "game_version": "custom" } });
        let config = invoke(&webview, "instance_create", body).unwrap();
        (app, webview, server, dir, config)
    }

    #[test]
    fn loader_list_over_ipc() {
        let (_app, webview, _server, _dir, _config) = loader_app();
        let body = json!({ "args": { "kind": "fabric", "game_version": "custom" } });
        let list = invoke(&webview, "loader_list", body).unwrap();
        assert_eq!(list["versions"][0]["version"], "0.17.0");
        assert_eq!(list["versions"][1]["recommended"], true);
        // 元数据服务器不认识的版本（404）视为不支持：空列表。
        let body = json!({ "args": { "kind": "fabric", "game_version": "9.9" } });
        let list = invoke(&webview, "loader_list", body).unwrap();
        assert_eq!(list["versions"], json!([]));
        let body = json!({ "args": { "kind": "forge", "game_version": "1.5.2" } });
        let err: AppError =
            serde_json::from_value(invoke(&webview, "loader_list", body).unwrap_err()).unwrap();
        assert_eq!(err.code, ErrorCode::LoaderUnsupportedVersion);
        let body = json!({ "args": { "kind": "fabric", "game_version": "../x" } });
        let err: AppError =
            serde_json::from_value(invoke(&webview, "loader_list", body).unwrap_err()).unwrap();
        assert_eq!(err.code, ErrorCode::CommonInternal);
    }

    #[test]
    fn loader_install_sets_loader_only_on_success() {
        let (app, webview, server, _dir, config) = loader_app();
        let finished_rx = finished_events(&app);
        let id = config["id"].clone();

        let body = json!({ "args": { "instance_id": "missing", "kind": "fabric",
            "version": "0.16.5" } });
        let err: AppError =
            serde_json::from_value(invoke(&webview, "loader_install", body).unwrap_err()).unwrap();
        assert_eq!(err.code, ErrorCode::InstanceNotFound);

        // profile 不存在：任务失败，实例仍是原版。
        let body = json!({ "args": { "instance_id": id, "kind": "fabric", "version": "0.16.5" } });
        let finished = run_task(&webview, &finished_rx, "loader_install", body.clone());
        assert_eq!(finished.state, TaskState::Failed);
        assert_eq!(
            finished.error.unwrap().code,
            ErrorCode::LoaderVersionNotFound
        );
        let get = json!({ "args": { "id": id } });
        assert_eq!(
            invoke(&webview, "instance_get", get.clone()).unwrap()["loader"],
            Value::Null
        );

        server.route(
            "/fabric/v2/versions/loader/custom/0.16.5/profile/json",
            br#"{"id":"fabric-loader-0.16.5-custom","inheritsFrom":"custom","type":"release",
                 "mainClass":"net.fabricmc.loader.impl.launch.knot.KnotClient","libraries":[]}"#
                .to_vec(),
        );
        let finished = run_task(&webview, &finished_rx, "loader_install", body);
        assert_eq!(finished.state, TaskState::Succeeded, "{:?}", finished.error);
        let loader = invoke(&webview, "instance_get", get).unwrap()["loader"].clone();
        assert_eq!(loader, json!({ "kind": "fabric", "version": "0.16.5" }));
        let list = invoke(&webview, "task_list", json!({})).unwrap();
        assert_eq!(list["tasks"][0]["kind"], "loader_install");
    }

    #[test]
    fn loader_install_adds_fabric_api_when_asked() {
        let (app, webview, server, dir, config) = loader_app();
        let finished_rx = finished_events(&app);
        let probe = dir.path().join("probe.jar");
        std::fs::write(&probe, JAR).unwrap();
        let sha1 = tauri::async_runtime::block_on(tmcl_net::sha1_file(&probe)).unwrap();
        let name = "fabric-api-0.1.0+custom.jar";
        let version = json!({ "id": "fa1", "project_id": "P7dR8mSH", "name": "Fabric API",
            "version_number": "0.1.0+custom", "version_type": "release",
            "game_versions": ["custom"], "loaders": ["fabric"],
            "files": [{ "hashes": { "sha1": sha1 }, "url": server.url(&format!("/cdn/{name}")),
                "filename": name, "primary": true, "size": JAR.len() }] });
        let filter = [
            ("loaders", r#"["fabric"]"#),
            ("game_versions", r#"["custom"]"#),
            ("include_changelog", "false"),
        ];
        let versions_path = modrinth_target("/v2/project/P7dR8mSH/version", &filter);
        server.route(format!("/cdn/{name}"), JAR.to_vec());
        server.route(
            "/fabric/v2/versions/loader/custom/0.16.5/profile/json",
            br#"{"id":"fabric-loader-0.16.5-custom","inheritsFrom":"custom","type":"release",
                 "mainClass":"net.fabricmc.loader.impl.launch.knot.KnotClient","libraries":[]}"#
                .to_vec(),
        );
        let (tx, warnings) = mpsc::channel();
        app.listen(crate::events::LOADER_FABRIC_API_FAILED, move |event| {
            let payload: Value = serde_json::from_str(event.payload()).unwrap();
            tx.send(payload).unwrap();
        });
        let id = config["id"].as_str().unwrap();
        let body = json!({ "args": { "instance_id": id, "kind": "fabric", "version": "0.16.5",
            "with_fabric_api": true } });
        let mods = DataPaths::at(dir.path()).instance_game_dir(id).join("mods");

        // Modrinth 返回无法解析的响应：加载器照常装好并写回，另推送一次警告。
        server.route(versions_path.clone(), b"not json".to_vec());
        let finished = run_task(&webview, &finished_rx, "loader_install", body.clone());
        assert_eq!(finished.state, TaskState::Succeeded, "{:?}", finished.error);
        let warning = warnings.recv_timeout(Duration::from_secs(10)).unwrap();
        assert_eq!(warning["task_id"], json!(finished.task_id));
        assert_eq!(warning["instance_id"], id);
        assert_eq!(warning["instance_name"], "x");
        assert!(warning["error"]["code"].is_string());
        let get = json!({ "args": { "id": id } });
        let loader = invoke(&webview, "instance_get", get).unwrap()["loader"].clone();
        assert_eq!(loader, json!({ "kind": "fabric", "version": "0.16.5" }));
        assert!(!mods.join(name).exists());

        server.route(versions_path, json!([version]).to_string().into_bytes());
        let finished = run_task(&webview, &finished_rx, "loader_install", body);
        assert_eq!(finished.state, TaskState::Succeeded, "{:?}", finished.error);
        assert_eq!(std::fs::read(mods.join(name)).unwrap(), JAR);
        assert!(warnings.try_recv().is_err());
    }

    /// 本地服务器上 Modrinth 请求的路径加查询串，编码方式与客户端相同。
    fn modrinth_target(path: &str, query: &[(&str, &str)]) -> String {
        let mut url = tauri::Url::parse(&format!("http://test{path}")).unwrap();
        if query.is_empty() {
            return url.path().to_owned();
        }
        url.query_pairs_mut().extend_pairs(query);
        format!("{}?{}", url.path(), url.query().unwrap())
    }

    const JAR: &[u8] = b"fake mod jar";
    const JAR_V2: &[u8] = b"fake mod jar, version 2";

    /// 本地 Modrinth（API 与 CDN）+ 临时数据目录，带一个 Fabric 1.20.1 实例。
    /// 项目 `P` 有版本 `v1`（`a.jar`）与更新的 `v2`（`a-2.jar`）。
    fn resources_app() -> (
        tauri::App<MockRuntime>,
        tauri::WebviewWindow<MockRuntime>,
        TestServer,
        tempfile::TempDir,
        Value,
    ) {
        let dir = tempfile::tempdir().unwrap();
        let sha1 = |body: &[u8]| {
            let probe = dir.path().join("probe.jar");
            std::fs::write(&probe, body).unwrap();
            tauri::async_runtime::block_on(tmcl_net::sha1_file(&probe)).unwrap()
        };
        let (sha1, sha1_new) = (sha1(JAR), sha1(JAR_V2));
        let server = tauri::async_runtime::block_on(TestServer::start([
            ("/cdn/a.jar", JAR.to_vec()),
            ("/cdn/a-2.jar", JAR_V2.to_vec()),
        ]));
        let version_of = |id: &str, date: &str, name: &str, hash: &str, size: usize| {
            json!({ "id": id, "project_id": "P", "name": id, "version_number": id,
                "version_type": "release", "game_versions": ["1.20.1"], "date_published": date,
                "loaders": ["fabric"], "dependencies": [],
                "files": [{ "hashes": { "sha1": hash }, "url": server.url(&format!("/cdn/{name}")),
                    "filename": name, "primary": true, "size": size }] })
        };
        let version = version_of("v1", "2024-01-01T00:00:00Z", "a.jar", &sha1, JAR.len());
        let newer = version_of(
            "v2",
            "2024-02-01T00:00:00Z",
            "a-2.jar",
            &sha1_new,
            JAR_V2.len(),
        );
        let project = json!({ "id": "P", "slug": "p", "project_type": "mod", "title": "Mod A",
            "client_side": "required", "server_side": "optional", "license": { "id": "MIT" } });
        let hit = json!({ "project_id": "P", "project_type": "mod", "slug": "p", "title": "Mod A",
            "client_side": "required", "server_side": "optional", "downloads": 5,
            "versions": ["1.20.1"] });
        let facets = r#"[["project_type:mod"],["versions:1.20.1"],["categories:fabric"]]"#;
        let filter = [
            ("loaders", r#"["fabric"]"#),
            ("game_versions", r#"["1.20.1"]"#),
        ];
        for (path, body) in [
            ("/v2/version/v1".to_owned(), version.clone()),
            (
                "/v2/version_files".to_owned(),
                json!({ sha1.clone(): version }),
            ),
            (
                "/v2/version_files/update".to_owned(),
                json!({ sha1: newer }),
            ),
            (
                modrinth_target("/v2/projects", &[("ids", r#"["P"]"#)]),
                json!([project]),
            ),
            (
                modrinth_target("/v2/project/P/version", &filter),
                json!([version]),
            ),
            (
                modrinth_target("/v2/project/P/version", &[("include_changelog", "false")]),
                json!([version]),
            ),
            (
                modrinth_target(
                    "/v2/search",
                    &[
                        ("query", "sod"),
                        ("facets", facets),
                        ("index", "relevance"),
                        ("limit", "20"),
                    ],
                ),
                json!({ "hits": [hit], "offset": 0, "limit": 20, "total_hits": 1 }),
            ),
            (
                modrinth_target(
                    "/v2/search",
                    &[
                        ("query", "sod"),
                        ("facets", r#"[["project_type:mod"]]"#),
                        ("index", "relevance"),
                        ("limit", "20"),
                    ],
                ),
                json!({ "hits": [hit], "offset": 0, "limit": 20, "total_hits": 1 }),
            ),
        ] {
            server.route(path, body.to_string().into_bytes());
        }
        let mut state = AppState::with_data(Ok(DataPaths::at(dir.path().join("data"))));
        state.modrinth = tmcl_resources::modrinth::ModrinthClient::with_base(
            &tmcl_net::HttpClient::new().unwrap(),
            &server.url("/v2"),
        );
        let (app, webview) = mock_app_with(state);
        let body = json!({ "args": { "name": "x", "game_version": "1.20.1",
            "loader": { "kind": "fabric", "version": "0.16.5" } } });
        let config = invoke(&webview, "instance_create", body).unwrap();
        (app, webview, server, dir, config)
    }

    #[test]
    fn resources_search_and_versions_over_ipc() {
        let (_app, webview, _server, _dir, config) = resources_app();
        let id = config["id"].clone();
        let body = json!({ "args": { "instance_id": id, "kind": "mod", "query": "sod" } });
        let page = invoke(&webview, "resources_search", body).unwrap();
        assert_eq!(page["hits"][0]["title"], "Mod A");
        assert_eq!(page["total_hits"], 1);

        let body = json!({ "args": { "instance_id": id, "kind": "mod", "project_id": "P" } });
        let list = invoke(&webview, "resources_versions", body).unwrap();
        assert_eq!(list["versions"][0]["id"], "v1");
        assert_eq!(list["versions"][0]["channel"], "release");
        assert_eq!(list["versions"][0]["file_name"], "a.jar");
        // 项目不存在：空列表。
        let body = json!({ "args": { "instance_id": id, "kind": "mod", "project_id": "Q" } });
        let list = invoke(&webview, "resources_versions", body).unwrap();
        assert_eq!(list["versions"], json!([]));

        let body = json!({ "args": { "kind": "mod", "query": "sod" } });
        let page = invoke(&webview, "resources_search_any", body).unwrap();
        assert_eq!(page["hits"][0]["game_versions"], json!(["1.20.1"]));

        let body = json!({ "args": { "project_id": "P" } });
        let list = invoke(&webview, "resources_targets", body).unwrap();
        assert_eq!(
            list["targets"],
            json!([{ "game_version": "1.20.1", "loaders": ["fabric"] }])
        );

        let body = json!({ "args": { "instance_id": "missing", "kind": "mod", "query": "" } });
        let err: AppError =
            serde_json::from_value(invoke(&webview, "resources_search", body).unwrap_err())
                .unwrap();
        assert_eq!(err.code, ErrorCode::InstanceNotFound);
    }

    #[test]
    fn resources_install_plan_and_install_over_ipc() {
        let (app, webview, _server, dir, config) = resources_app();
        let finished_rx = finished_events(&app);
        let id = config["id"].clone();
        let args = json!({ "args": { "instance_id": id, "kind": "mod", "version_id": "v1" } });
        let plan = invoke(&webview, "resources_install_plan", args.clone()).unwrap();
        assert_eq!(plan["files"][0]["title"], "Mod A");
        assert_eq!(plan["files"][0]["file_name"], "a.jar");
        assert_eq!(plan["files"][0]["required_by"], Value::Null);
        assert_eq!(plan["conflicts"], json!([]));
        assert_eq!(plan["unavailable"], json!([]));

        let finished = run_task(&webview, &finished_rx, "resources_install", args);
        assert_eq!(finished.state, TaskState::Succeeded, "{:?}", finished.error);
        let game = DataPaths::at(dir.path().join("data")).instance_game_dir(id.as_str().unwrap());
        assert_eq!(
            std::fs::read(game.join("mods/a.jar")).unwrap(),
            b"fake mod jar"
        );
        let list = invoke(&webview, "task_list", json!({})).unwrap();
        assert_eq!(list["tasks"][0]["kind"], "resources_install");

        let missing = json!({ "args": { "instance_id": id, "kind": "mod", "version_id": "zz" } });
        let err: AppError = serde_json::from_value(
            invoke(&webview, "resources_install_plan", missing.clone()).unwrap_err(),
        )
        .unwrap();
        assert_eq!(err.code, ErrorCode::ResourcesVersionNotFound);
        let finished = run_task(&webview, &finished_rx, "resources_install", missing);
        assert_eq!(finished.state, TaskState::Failed);
        assert_eq!(
            finished.error.unwrap().code,
            ErrorCode::ResourcesVersionNotFound
        );

        let datapack = json!({ "args": { "instance_id": id, "kind": "datapack",
            "version_id": "v1", "world": "Nope" } });
        let err: AppError = serde_json::from_value(
            invoke(&webview, "resources_install_plan", datapack).unwrap_err(),
        )
        .unwrap();
        assert_eq!(err.code, ErrorCode::ResourcesWorldNotFound);
        let unknown = json!({ "args": { "instance_id": "missing", "kind": "mod",
            "version_id": "v1" } });
        let err: AppError =
            serde_json::from_value(invoke(&webview, "resources_install", unknown).unwrap_err())
                .unwrap();
        assert_eq!(err.code, ErrorCode::InstanceNotFound);
    }

    /// 一个原版 `fake` 整合包（一个 mod + overrides），打包成 zip 字节。
    fn modpack_bytes(mod_url: &str, mod_sha1: &str) -> Vec<u8> {
        use std::io::Write;
        let index = json!({ "formatVersion": 1, "game": "minecraft", "versionId": "1.0",
            "name": "Pack A", "dependencies": { "minecraft": "fake" },
            "files": [{ "path": "mods/a.jar", "hashes": { "sha1": mod_sha1 },
                "downloads": [mod_url], "fileSize": JAR.len() }] });
        let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
        let options = zip::write::SimpleFileOptions::default();
        zip.start_file("modrinth.index.json", options).unwrap();
        zip.write_all(index.to_string().as_bytes()).unwrap();
        zip.start_file("overrides/config/a.toml", options).unwrap();
        zip.write_all(b"x = 1").unwrap();
        zip.finish().unwrap().into_inner()
    }

    #[test]
    fn curseforge_modpacks_over_ipc_and_hidden_without_key() {
        let dir = tempfile::tempdir().unwrap();
        let server =
            tauri::async_runtime::block_on(TestServer::start(Vec::<(String, Vec<u8>)>::new()));
        let hit = json!({ "id": 925200, "name": "Pack B", "slug": "pack-b", "classId": 4471,
            "summary": "s", "downloadCount": 10.0, "authors": [{ "name": "a" }],
            "logo": { "thumbnailUrl": "https://media.forgecdn.net/b.png" } });
        let file = json!({ "id": 77, "modId": 925200, "displayName": "Pack B 1.0",
            "fileName": "Pack B-1.0.zip", "releaseType": 2, "fileLength": 3,
            "gameVersions": ["1.20.1", "Forge"], "fileDate": "2024-01-01T00:00:00Z" });
        for (path, body) in [
            (
                modrinth_target(
                    "/v1/mods/search",
                    &[
                        ("gameId", "432"),
                        ("classId", "4471"),
                        ("searchFilter", "pack"),
                        ("sortField", "1"),
                        ("sortOrder", "desc"),
                        ("pageSize", "20"),
                    ],
                ),
                json!({ "data": [hit],
                    "pagination": { "index": 0, "pageSize": 20, "resultCount": 1, "totalCount": 1 } }),
            ),
            (
                modrinth_target("/v1/mods/925200/files", &[("pageSize", "50")]),
                json!({ "data": [file],
                    "pagination": { "index": 0, "pageSize": 50, "resultCount": 1, "totalCount": 1 } }),
            ),
        ] {
            server.route(path, body.to_string().into_bytes());
        }

        let mut state = AppState::with_data(Ok(DataPaths::at(dir.path().join("data"))));
        state.curseforge = Some(
            tmcl_resources::curseforge::CurseForgeClient::with_base(
                &tmcl_net::HttpClient::new().unwrap(),
                &server.url("/v1"),
                "test-api-key",
            )
            .unwrap(),
        );
        let (_app, webview) = mock_app_with(state);
        let sources = invoke(&webview, "resources_sources", json!({})).unwrap();
        assert_eq!(sources["curseforge"], true);
        let body = json!({ "args": { "platform": "curseforge", "query": "pack" } });
        let page = invoke(&webview, "resources_modpack_search", body).unwrap();
        assert_eq!(page["hits"][0]["project_id"], "925200");
        assert_eq!(
            page["hits"][0]["icon_url"],
            "https://media.forgecdn.net/b.png"
        );
        let body = json!({ "args": { "platform": "curseforge", "project_id": "925200" } });
        let list = invoke(&webview, "resources_modpack_versions", body).unwrap();
        assert_eq!(list["versions"][0]["id"], "77");
        assert_eq!(list["versions"][0]["channel"], "beta");
        assert_eq!(list["versions"][0]["loaders"], json!(["forge"]));

        let mut state = AppState::with_data(Ok(DataPaths::at(dir.path().join("data2"))));
        state.curseforge = None;
        let (app, webview) = mock_app_with(state);
        let finished_rx = finished_events(&app);
        let sources = invoke(&webview, "resources_sources", json!({})).unwrap();
        assert_eq!(sources["curseforge"], false);
        let body = json!({ "args": { "platform": "curseforge", "query": "pack" } });
        let err = invoke(&webview, "resources_modpack_search", body).unwrap_err();
        assert_eq!(err["code"], "RESOURCES_CURSEFORGE_DISABLED");
        let body = json!({ "args": { "platform": "curseforge" } });
        let err = invoke(&webview, "resources_modpack_filters", body).unwrap_err();
        assert_eq!(err["code"], "RESOURCES_CURSEFORGE_DISABLED");
        let body = json!({ "args": { "source":
            { "kind": "curseforge", "project_id": 925200, "file_id": 77 } } });
        let finished = run_task(&webview, &finished_rx, "resources_modpack_install", body);
        assert_eq!(finished.state, TaskState::Failed);
        assert_eq!(
            finished.error.unwrap().code,
            ErrorCode::ResourcesCurseforgeDisabled
        );
    }

    #[test]
    fn resources_modpack_filters_and_native_search_over_ipc() {
        let dir = tempfile::tempdir().unwrap();
        let server =
            tauri::async_runtime::block_on(TestServer::start(Vec::<(String, Vec<u8>)>::new()));
        let cf_hit = json!({ "id": 925200, "gameId": 432, "name": "ATM10", "slug": "atm-10",
            "classId": 4471, "summary": "s", "downloadCount": 50.0, "authors": [{ "id": 7, "name": "a" }],
            "latestFilesIndexes": [{ "gameVersion": "1.21.1", "fileId": 77, "modLoader": 6 }] });
        let cf_file = json!({ "id": 77, "modId": 925200, "displayName": "ATM10 1.0",
            "fileName": "ATM10-1.0.zip", "releaseType": 1, "fileLength": 3,
            "gameVersions": ["1.21.1", "NeoForge"], "fileDate": "2024-01-01T00:00:00Z" });
        for (path, body) in [
            (
                "/v2/tag/game_version".to_owned(),
                json!([{ "version": "1.21.1", "version_type": "release", "date": "2024-08-08T00:00:00Z", "major": true }]),
            ),
            (
                "/v2/tag/loader".to_owned(),
                json!([{ "name": "fabric", "supported_project_types": ["mod", "modpack"] }]),
            ),
            (
                "/v2/tag/category".to_owned(),
                json!([{ "name": "quests", "project_type": "modpack", "header": "categories" }]),
            ),
            (
                "/v2/tag/license".to_owned(),
                json!([{ "short": "MIT", "name": "MIT License" }]),
            ),
            (
                modrinth_target(
                    "/v2/search",
                    &[
                        ("query", "fo"),
                        (
                            "facets",
                            r#"[["project_type:modpack"],["versions:1.21.1"],["categories:fabric"],["categories:quests"],["environment:client_only"],["open_source:true"],["license:MIT"],["disclosure_types!=archived"]]"#,
                        ),
                        ("index", "updated"),
                        ("limit", "20"),
                    ],
                ),
                json!({ "hits": [], "offset": 0, "limit": 20, "total_hits": 0 }),
            ),
            (
                modrinth_target("/v1/categories", &[("gameId", "432"), ("classId", "4471")]),
                json!({ "data": [{ "id": 4472, "name": "Tech", "slug": "tech", "classId": 4471 }] }),
            ),
            (
                "/v1/games/432/version-types".to_owned(),
                json!({ "data": [{ "id": 77784, "gameId": 432, "name": "Minecraft 1.21", "slug": "minecraft-1-21", "isSyncable": true, "status": 1 }] }),
            ),
            (
                "/v1/games/432/versions".to_owned(),
                json!({ "data": [{ "type": 77784, "versions": ["1.21.1"] }] }),
            ),
            (
                modrinth_target(
                    "/v1/mods/search",
                    &[
                        ("gameId", "432"),
                        ("classId", "4471"),
                        ("gameVersion", "1.21.1"),
                        ("modLoaderType", "6"),
                        ("categoryId", "4472"),
                        ("sortField", "4"),
                        ("sortOrder", "asc"),
                        ("pageSize", "20"),
                    ],
                ),
                json!({ "data": [cf_hit], "pagination": { "index": 0, "pageSize": 20, "resultCount": 1, "totalCount": 1 } }),
            ),
            ("/v1/mods/925200".to_owned(), json!({ "data": cf_hit })),
            (
                modrinth_target(
                    "/v1/mods/925200/files",
                    &[
                        ("gameVersion", "1.21.1"),
                        ("modLoaderType", "6"),
                        ("pageSize", "50"),
                    ],
                ),
                json!({ "data": [cf_file], "pagination": { "index": 0, "pageSize": 50, "resultCount": 1, "totalCount": 1 } }),
            ),
        ] {
            server.route(path, body.to_string().into_bytes());
        }

        let mut state = AppState::with_data(Ok(DataPaths::at(dir.path().join("data"))));
        let http = tmcl_net::HttpClient::new().unwrap();
        state.modrinth =
            tmcl_resources::modrinth::ModrinthClient::with_base(&http, &server.url("/v2"));
        state.curseforge = Some(
            tmcl_resources::curseforge::CurseForgeClient::with_base(
                &http,
                &server.url("/v1"),
                "test-api-key",
            )
            .unwrap(),
        );
        let (_app, webview) = mock_app_with(state);

        let mr_opts = invoke(&webview, "resources_modpack_filters", json!({})).unwrap();
        assert_eq!(mr_opts["platform"], "modrinth");
        assert_eq!(mr_opts["loaders"][0]["id"], "fabric");
        assert_eq!(mr_opts["categories"][0]["id"], "quests");

        let cf_opts = invoke(
            &webview,
            "resources_modpack_filters",
            json!({ "args": { "platform": "curseforge" } }),
        )
        .unwrap();
        assert_eq!(cf_opts["platform"], "curseforge");
        assert_eq!(cf_opts["sorts"].as_array().unwrap().len(), 10);
        assert_eq!(cf_opts["categories"][0]["id"], "4472");

        let mr_page = invoke(
            &webview,
            "resources_modpack_search",
            json!({
                "args": {
                    "query": "fo",
                    "game_versions": ["1.21.1"],
                    "loaders": ["fabric"],
                    "categories": ["quests"],
                    "sort": "updated",
                    "modrinth": {
                        "environments": ["client_only"],
                        "open_source": true,
                        "licenses": ["MIT"],
                        "archived": "exclude"
                    }
                }
            }),
        )
        .unwrap();
        assert_eq!(mr_page["total_hits"], 0);

        let cf_page = invoke(
            &webview,
            "resources_modpack_search",
            json!({
                "args": {
                    "platform": "curseforge",
                    "game_versions": ["1.21.1"],
                    "loaders": ["neoforge"],
                    "sort": "name",
                    "sort_order": "asc",
                    "curseforge": { "category_ids": [4472] }
                }
            }),
        )
        .unwrap();
        assert_eq!(cf_page["hits"][0]["project_id"], "925200");

        let exact_page = invoke(
            &webview,
            "resources_modpack_search",
            json!({
                "args": {
                    "platform": "curseforge",
                    "curseforge": { "project_id": 925200 }
                }
            }),
        )
        .unwrap();
        assert_eq!(exact_page["hits"][0]["project_id"], "925200");

        let vers = invoke(
            &webview,
            "resources_modpack_versions",
            json!({
                "args": {
                    "platform": "curseforge",
                    "project_id": "925200",
                    "game_version": "1.21.1",
                    "loader": "neoforge"
                }
            }),
        )
        .unwrap();
        assert_eq!(vers["versions"][0]["id"], "77");
        assert_eq!(vers["versions"][0]["channel"], "release");
    }

    #[test]
    fn resources_modpack_search_inspect_and_install_over_ipc() {
        let dir = tempfile::tempdir().unwrap();
        let sha1 = |body: &[u8]| {
            let probe = dir.path().join("probe");
            std::fs::write(&probe, body).unwrap();
            tauri::async_runtime::block_on(tmcl_net::sha1_file(&probe)).unwrap()
        };
        let server =
            tauri::async_runtime::block_on(TestServer::start([("/cdn/a.jar", JAR.to_vec())]));
        let pack = modpack_bytes(&server.url("/cdn/a.jar"), &sha1(JAR));
        server.route("/cdn/pack.mrpack", pack.clone());
        let file_ref = |path: &str, body: &[u8]| {
            server.route(path, body.to_vec());
            json!({ "sha1": sha1(body), "size": body.len(), "url": server.url(path) })
        };
        let mut index_ref = file_ref("/game/index.json", br#"{"objects": {}}"#);
        index_ref["id"] = json!("fake-index");
        let version_json = json!({ "id": "fake", "type": "release", "mainClass": "Main",
            "arguments": { "game": [], "jvm": [] }, "assetIndex": index_ref,
            "assets": "fake-index", "libraries": [],
            "downloads": { "client": file_ref("/game/client.jar", b"client") } });
        let entry = file_ref("/game/fake.json", version_json.to_string().as_bytes());
        let manifest = json!({ "latest": { "release": "fake", "snapshot": "fake" },
            "versions": [{ "id": "fake", "type": "release", "url": entry["url"],
                "time": "", "releaseTime": "", "sha1": entry["sha1"] }] });
        server.route("/game/manifest.json", manifest.to_string().into_bytes());

        let version = json!({ "id": "mp1", "project_id": "MP", "name": "1.0",
            "version_number": "1.0", "version_type": "release", "game_versions": ["fake"],
            "date_published": "2024-01-01T00:00:00Z", "loaders": ["fabric"], "dependencies": [],
            "files": [{ "hashes": { "sha1": sha1(&pack) }, "url": server.url("/cdn/pack.mrpack"),
                "filename": "Pack A 1.0.mrpack", "primary": true, "size": pack.len() }] });
        let hit = json!({ "project_id": "MP", "project_type": "modpack", "slug": "pack-a",
            "title": "Pack A", "client_side": "required", "server_side": "optional" });
        for (path, body) in [
            ("/v2/version/mp1".to_owned(), version.clone()),
            (
                modrinth_target("/v2/project/MP/version", &[("include_changelog", "false")]),
                json!([version]),
            ),
            (
                modrinth_target(
                    "/v2/search",
                    &[
                        ("query", "pack"),
                        ("facets", r#"[["project_type:modpack"]]"#),
                        ("index", "downloads"),
                        ("limit", "20"),
                    ],
                ),
                json!({ "hits": [hit], "offset": 0, "limit": 20, "total_hits": 1 }),
            ),
        ] {
            server.route(path, body.to_string().into_bytes());
        }
        let data = DataPaths::at(dir.path().join("data"));
        let mut state = AppState::with_data(Ok(data.clone()));
        state.modrinth = tmcl_resources::modrinth::ModrinthClient::with_base(
            &tmcl_net::HttpClient::new().unwrap(),
            &server.url("/v2"),
        );
        state.game.manifest_url = server.url("/game/manifest.json");
        let (app, webview) = mock_app_with(state);
        let finished_rx = finished_events(&app);

        let body = json!({ "args": { "query": "pack", "sort": "downloads" } });
        let page = invoke(&webview, "resources_modpack_search", body).unwrap();
        assert_eq!(page["hits"][0]["project_id"], "MP");
        let body = json!({ "args": { "project_id": "MP" } });
        let list = invoke(&webview, "resources_modpack_versions", body).unwrap();
        assert_eq!(list["versions"][0]["id"], "mp1");

        let local = dir.path().join("local.mrpack");
        std::fs::write(&local, &pack).unwrap();
        let body = json!({ "args": { "path": local } });
        let info = invoke(&webview, "resources_modpack_inspect", body).unwrap();
        assert_eq!(info["name"], "Pack A");
        assert_eq!(info["game_version"], "fake");
        assert_eq!(info["loader"], Value::Null);
        assert_eq!(info["file_count"], 1);

        let body = json!({ "args": { "source": { "kind": "modrinth", "version_id": "mp1" } } });
        let finished = run_task(&webview, &finished_rx, "resources_modpack_install", body);
        assert_eq!(finished.state, TaskState::Succeeded, "{:?}", finished.error);
        let list = invoke(&webview, "instance_list", json!({})).unwrap();
        assert_eq!(list["instances"][0]["name"], "Pack A");
        let id = list["instances"][0]["id"].as_str().unwrap().to_owned();
        let game = data.instance_game_dir(&id);
        assert_eq!(std::fs::read(game.join("mods/a.jar")).unwrap(), JAR);
        assert!(game.join("config/a.toml").is_file());
        let cache = data.cache_dir().join("modpacks");
        assert_eq!(std::fs::read_dir(&cache).unwrap().count(), 0);

        let body = json!({ "args": { "source": { "kind": "file", "path": local },
            "name": "Local" } });
        let finished = run_task(&webview, &finished_rx, "resources_modpack_install", body);
        assert_eq!(finished.state, TaskState::Succeeded, "{:?}", finished.error);
        assert!(local.is_file());

        std::fs::write(&local, b"not a zip").unwrap();
        for (source, code) in [
            (
                json!({ "kind": "file", "path": local }),
                ErrorCode::ResourcesModpackInvalid,
            ),
            (
                json!({ "kind": "url", "url": "ftp://x/a.mrpack" }),
                ErrorCode::ResourcesModpackInvalid,
            ),
            (
                json!({ "kind": "modrinth", "version_id": "missing" }),
                ErrorCode::ResourcesVersionNotFound,
            ),
        ] {
            let body = json!({ "args": { "source": source } });
            let finished = run_task(&webview, &finished_rx, "resources_modpack_install", body);
            assert_eq!(finished.state, TaskState::Failed);
            assert_eq!(finished.error.unwrap().code, code);
        }
        assert_eq!(instance_ids(&webview).len(), 2);
    }

    #[test]
    fn resources_modpack_export_over_ipc() {
        let (app, webview, _server, dir, config) = resources_app();
        let finished_rx = finished_events(&app);
        let id = config["id"].clone();
        let game = DataPaths::at(dir.path().join("data")).instance_game_dir(id.as_str().unwrap());
        std::fs::create_dir_all(game.join("mods")).unwrap();
        std::fs::create_dir_all(game.join("saves/w")).unwrap();
        std::fs::write(game.join("mods/local.jar"), b"local").unwrap();
        std::fs::write(game.join("saves/w/level.dat"), b"dat").unwrap();

        let dest = dir.path().join("out.mrpack");
        let body = json!({ "args": { "instance_id": id, "dest": dest, "include": ["mods"],
            "name": " ", "version": "2.0" } });
        let finished = run_task(&webview, &finished_rx, "resources_modpack_export", body);
        assert_eq!(finished.state, TaskState::Succeeded);
        let body = json!({ "args": { "path": dest } });
        let info = invoke(&webview, "resources_modpack_inspect", body).unwrap();
        assert_eq!(info["name"], config["name"]);
        assert_eq!(info["version"], "2.0");
        assert_eq!(info["game_version"], config["game_version"]);

        let body = json!({ "args": { "instance_id": "missing", "dest": dest, "include": [] } });
        let err: AppError =
            serde_json::from_value(invoke(&webview, "resources_modpack_export", body).unwrap_err())
                .unwrap();
        assert_eq!(err.code, ErrorCode::InstanceNotFound);
    }

    #[test]
    fn resources_manage_over_ipc() {
        let (app, webview, _server, dir, config) = resources_app();
        let finished_rx = finished_events(&app);
        let id = config["id"].clone();
        let game = DataPaths::at(dir.path().join("data")).instance_game_dir(id.as_str().unwrap());
        std::fs::create_dir_all(game.join("mods")).unwrap();
        std::fs::write(game.join("mods/a.jar"), JAR).unwrap();
        std::fs::write(game.join("mods/local.jar"), b"local").unwrap();
        let dir_args = json!({ "args": { "instance_id": id, "kind": "mod" } });

        let list = invoke(&webview, "resources_installed", dir_args.clone()).unwrap();
        assert_eq!(list["lookup_error"], Value::Null);
        assert_eq!(list["resources"][0]["file_name"], "a.jar");
        assert_eq!(list["resources"][0]["source"]["title"], "Mod A");
        assert_eq!(list["resources"][0]["source"]["version_id"], "v1");
        assert_eq!(list["resources"][1]["file_name"], "local.jar");
        assert_eq!(list["resources"][1]["source"], Value::Null);

        let updates = invoke(&webview, "resources_check_updates", dir_args.clone()).unwrap();
        assert_eq!(updates["updates"][0]["file_name"], "a.jar");
        assert_eq!(updates["updates"][0]["latest"]["id"], "v2");
        let finished = run_task(&webview, &finished_rx, "resources_update", dir_args);
        assert_eq!(finished.state, TaskState::Succeeded, "{:?}", finished.error);
        assert_eq!(std::fs::read(game.join("mods/a-2.jar")).unwrap(), JAR_V2);
        assert!(!game.join("mods/a.jar").exists());

        let file = |name: &str, extra: Value| {
            let mut args = json!({ "instance_id": id, "kind": "mod", "file_name": name });
            args.as_object_mut()
                .unwrap()
                .extend(extra.as_object().unwrap().clone());
            json!({ "args": args })
        };
        let renamed = invoke(
            &webview,
            "resources_set_enabled",
            file("local.jar", json!({ "enabled": false })),
        )
        .unwrap();
        assert_eq!(renamed["file_name"], "local.jar.disabled");
        assert!(game.join("mods/local.jar.disabled").is_file());
        invoke(
            &webview,
            "resources_remove",
            file("local.jar.disabled", json!({})),
        )
        .unwrap();
        let err: AppError = serde_json::from_value(
            invoke(
                &webview,
                "resources_remove",
                file("local.jar.disabled", json!({})),
            )
            .unwrap_err(),
        )
        .unwrap();
        assert_eq!(err.code, ErrorCode::ResourcesFileNotFound);

        let worlds = json!({ "args": { "instance_id": id } });
        let list = invoke(&webview, "resources_worlds", worlds.clone()).unwrap();
        assert_eq!(list["worlds"], json!([]));
        std::fs::create_dir_all(game.join("saves/World")).unwrap();
        let list = invoke(&webview, "resources_worlds", worlds).unwrap();
        assert_eq!(list["worlds"], json!(["World"]));
        let missing = json!({ "args": { "instance_id": "missing" } });
        let err: AppError =
            serde_json::from_value(invoke(&webview, "resources_worlds", missing).unwrap_err())
                .unwrap();
        assert_eq!(err.code, ErrorCode::InstanceNotFound);
    }

    #[test]
    fn resources_import_over_ipc() {
        let (_app, webview, _server, dir, config) = resources_app();
        let id = config["id"].clone();
        let game = DataPaths::at(dir.path().join("data")).instance_game_dir(id.as_str().unwrap());
        let picked = dir.path().join("picked.jar");
        std::fs::write(&picked, JAR).unwrap();
        let args = json!({ "args": { "instance_id": id, "kind": "mod",
            "paths": [picked.display().to_string(), dir.path().join("x.txt").display().to_string()] } });

        let result = invoke(&webview, "resources_import", args.clone()).unwrap();
        assert_eq!(result["imported"], json!(["picked.jar"]));
        assert_eq!(result["skipped"][0]["reason"], "not_found");
        assert_eq!(std::fs::read(game.join("mods/picked.jar")).unwrap(), JAR);
        let again = invoke(&webview, "resources_import", args).unwrap();
        assert_eq!(again["imported"], json!([]));
        assert_eq!(again["skipped"][0]["reason"], "exists");

        let missing = json!({ "args": { "instance_id": "missing", "kind": "mod", "paths": [] } });
        let err: AppError =
            serde_json::from_value(invoke(&webview, "resources_import", missing).unwrap_err())
                .unwrap();
        assert_eq!(err.code, ErrorCode::InstanceNotFound);
    }

    /// 只有签名与 IHDR 头的 PNG，足以通过皮肤尺寸校验。
    fn skin_png(width: u32, height: u32) -> Vec<u8> {
        let mut bytes = b"\x89PNG\r\n\x1a\n\0\0\0\x0dIHDR".to_vec();
        bytes.extend_from_slice(&width.to_be_bytes());
        bytes.extend_from_slice(&height.to_be_bytes());
        bytes.extend_from_slice(&[8, 6, 0, 0, 0]);
        bytes
    }

    fn error_code(result: Result<Value, Value>) -> ErrorCode {
        serde_json::from_value::<AppError>(result.unwrap_err())
            .unwrap()
            .code
    }

    #[test]
    fn skin_library_over_ipc() {
        let dir = tempfile::tempdir().unwrap();
        let paths = DataPaths::at(dir.path().join("data"));
        let (_app, webview) = mock_app_with(AppState::with_data(Ok(paths.clone())));
        let list = invoke(&webview, "skin_library_list", json!({})).unwrap();
        assert_eq!(list, json!({ "skins": [] }));

        let bad = dir.path().join("big.png");
        std::fs::write(&bad, skin_png(128, 128)).unwrap();
        let body = json!({ "args": { "path": bad.display().to_string(), "variant": "classic" } });
        let err = invoke(&webview, "skin_library_import", body);
        assert_eq!(error_code(err), ErrorCode::SkinInvalidImage);

        let source = dir.path().join("My Skin.png");
        std::fs::write(&source, skin_png(64, 64)).unwrap();
        let body = json!({ "args": { "path": source.display().to_string(), "variant": "slim" } });
        let entry = invoke(&webview, "skin_library_import", body).unwrap();
        assert_eq!(entry["name"], "My Skin");
        assert_eq!(entry["variant"], "slim");
        assert_eq!(entry["height"], 64);
        let id = entry["id"].as_str().unwrap().to_owned();
        assert!(paths.skins_dir().join(format!("{id}.png")).is_file());
        let list = invoke(&webview, "skin_library_list", json!({})).unwrap();
        assert_eq!(list["skins"], json!([entry]));

        match invoke_body(
            &webview,
            "skin_library_read",
            json!({ "args": { "id": id } }),
        )
        .unwrap()
        {
            InvokeResponseBody::Raw(bytes) => assert_eq!(bytes, skin_png(64, 64)),
            other => panic!("应返回二进制，实际为 {other:?}"),
        }
        let body = json!({ "args": { "id": id, "name": "Alex", "variant": "classic" } });
        let updated = invoke(&webview, "skin_library_update", body).unwrap();
        assert_eq!(
            (&updated["name"], &updated["variant"]),
            (&json!("Alex"), &json!("classic"))
        );

        invoke(
            &webview,
            "skin_library_remove",
            json!({ "args": { "id": id } }),
        )
        .unwrap();
        for cmd in ["skin_library_remove", "skin_library_read"] {
            let err = invoke(&webview, cmd, json!({ "args": { "id": id } }));
            assert_eq!(error_code(err), ErrorCode::SkinNotFound, "{cmd}");
        }
        let body = json!({ "args": { "id": "../x", "name": "a", "variant": "slim" } });
        let err = invoke(&webview, "skin_library_update", body);
        assert_eq!(error_code(err), ErrorCode::SkinNotFound);
    }

    #[test]
    fn skin_library_location_over_ipc() {
        let dir = tempfile::tempdir().unwrap();
        let paths = DataPaths::at(dir.path().join("data"));
        let (_app, webview) = mock_app_with(AppState::with_data(Ok(paths.clone())));
        let default = json!({ "dir": paths.skins_dir().display().to_string(), "custom": false });
        assert_eq!(
            invoke(&webview, "skin_library_location", json!({})).unwrap(),
            default
        );

        let source = dir.path().join("a.png");
        std::fs::write(&source, skin_png(64, 64)).unwrap();
        let body = json!({ "args": { "path": source.display().to_string(), "variant": "slim" } });
        let entry = invoke(&webview, "skin_library_import", body).unwrap();

        // 换到“网盘”文件夹并复制现有皮肤；设置命令写入的其他字段保持不变。
        let shared = dir.path().join("cloud").join("TMCL skins");
        let body =
            json!({ "args": { "dir": shared.display().to_string(), "copy_existing": true } });
        let moved = invoke(&webview, "skin_library_set_location", body).unwrap();
        assert_eq!(
            moved,
            json!({ "dir": shared.display().to_string(), "custom": true })
        );
        let list = invoke(&webview, "skin_library_list", json!({})).unwrap();
        assert_eq!(list["skins"], json!([entry]));
        assert!(
            paths
                .skins_dir()
                .join(format!("{}.png", entry["id"].as_str().unwrap()))
                .is_file()
        );
        let config = tmcl_common::Config::load(&paths.config_file())
            .unwrap()
            .config;
        assert_eq!(
            config.skins.library_dir.as_deref(),
            Some(shared.display().to_string().as_str())
        );

        // 不复制：新位置是空的。
        let empty = dir.path().join("empty");
        let body =
            json!({ "args": { "dir": empty.display().to_string(), "copy_existing": false } });
        invoke(&webview, "skin_library_set_location", body).unwrap();
        let list = invoke(&webview, "skin_library_list", json!({})).unwrap();
        assert_eq!(list, json!({ "skins": [] }));

        let body = json!({ "args": { "dir": "relative/skins", "copy_existing": false } });
        let err = invoke(&webview, "skin_library_set_location", body);
        assert_eq!(error_code(err), ErrorCode::CommonInternal);

        // 恢复默认。
        let body = json!({ "args": { "copy_existing": false } });
        assert_eq!(
            invoke(&webview, "skin_library_set_location", body).unwrap(),
            default
        );
        let list = invoke(&webview, "skin_library_list", json!({})).unwrap();
        assert_eq!(list["skins"], json!([entry]));
    }

    #[test]
    fn skin_file_read_over_ipc() {
        let dir = tempfile::tempdir().unwrap();
        let (_app, webview) = mock_app_with(AppState::with_data(Ok(DataPaths::at(dir.path()))));
        let good = dir.path().join("drop.png");
        std::fs::write(&good, skin_png(64, 32)).unwrap();
        let body = json!({ "args": { "path": good } });
        match invoke_body(&webview, "skin_file_read", body).unwrap() {
            InvokeResponseBody::Raw(bytes) => assert_eq!(bytes, skin_png(64, 32)),
            other => panic!("应返回二进制，实际为 {other:?}"),
        }
        let bad = dir.path().join("big.png");
        std::fs::write(&bad, skin_png(128, 128)).unwrap();
        let body = json!({ "args": { "path": bad } });
        assert_eq!(
            error_code(invoke(&webview, "skin_file_read", body)),
            ErrorCode::SkinInvalidImage
        );
    }

    #[test]
    fn skin_texture_over_ipc() {
        let hash = "ab".repeat(32);
        let server = tauri::async_runtime::block_on(TestServer::start([
            (format!("/texture/{hash}"), skin_png(64, 32)),
            ("/texture/0bad".to_owned(), b"<html>".to_vec()),
        ]));
        let dir = tempfile::tempdir().unwrap();
        let mut state = AppState::with_data(Ok(DataPaths::at(dir.path())));
        state.textures_base = server.url("");
        let (_app, webview) = mock_app_with(state);
        let url = format!("http://textures.minecraft.net/texture/{hash}");
        match invoke_body(&webview, "skin_texture", json!({ "args": { "url": url } })).unwrap() {
            InvokeResponseBody::Raw(bytes) => assert_eq!(bytes, skin_png(64, 32)),
            other => panic!("应返回二进制，实际为 {other:?}"),
        }
        let body = json!({ "args": { "url": "http://textures.minecraft.net/texture/0bad" } });
        assert_eq!(
            error_code(invoke(&webview, "skin_texture", body)),
            ErrorCode::SkinInvalidImage
        );
        let body = json!({ "args": { "url": format!("{}/texture/{hash}", server.url("")) } });
        assert_eq!(
            error_code(invoke(&webview, "skin_texture", body)),
            ErrorCode::CommonInternal
        );

        let add = |url: &str| {
            let body = json!({ "args": { "url": url, "name": "Steve", "variant": "slim" } });
            invoke(&webview, "skin_library_add_texture", body)
        };
        let entry = add(&url).unwrap();
        assert_eq!(
            (&entry["name"], &entry["variant"], &entry["height"]),
            (&json!("Steve"), &json!("slim"), &json!(32))
        );
        let id = entry["id"].as_str().unwrap();
        let file = DataPaths::at(dir.path())
            .skins_dir()
            .join(format!("{id}.png"));
        assert!(file.is_file());
        // 已在库中：返回已有条目，不重复保存。
        assert_eq!(add(&url).unwrap(), entry);
        let list = invoke(&webview, "skin_library_list", json!({})).unwrap();
        assert_eq!(list["skins"], json!([entry]));
        let bad = "http://textures.minecraft.net/texture/0bad";
        assert_eq!(error_code(add(bad)), ErrorCode::SkinInvalidImage);
        let other = format!("{}/texture/{hash}", server.url(""));
        assert_eq!(error_code(add(&other)), ErrorCode::CommonInternal);
    }

    #[test]
    fn skin_site_over_ipc() {
        let server = authlib_server();
        let dir = tempfile::tempdir().unwrap();
        let (state, _) = state_with_memory_secrets(dir.path());
        let (_app, webview) = mock_app_with(state);
        let body = json!({ "args": { "api_url": server.url("/"),
            "username": "steve@example.com", "password": "secret" } });
        let authlib = invoke(&webview, "auth_add_authlib", body).unwrap();
        let offline = invoke(
            &webview,
            "auth_add_offline",
            json!({ "args": { "name": "Dev" } }),
        )
        .unwrap();

        // 元数据没有 `meta.links.homepage`，退回站点根。
        let body = json!({ "args": { "account_id": authlib["id"] } });
        let site = invoke(&webview, "skin_site_url", body).unwrap();
        assert_eq!(site, json!({ "url": server.url("/") }));

        for cmd in ["skin_site_url", "skin_open_site"] {
            let body = json!({ "args": { "account_id": offline["id"] } });
            assert_eq!(
                error_code(invoke(&webview, cmd, body)),
                ErrorCode::CommonInternal
            );
            let body = json!({ "args": { "account_id": "missing" } });
            assert_eq!(
                error_code(invoke(&webview, cmd, body)),
                ErrorCode::AuthAccountNotFound
            );
        }
    }

    /// 带一个令牌未过期的正版账号的状态，皮肤接口指向本地服务器（不区分请求方法）。
    fn skin_ms_app() -> (
        tauri::App<MockRuntime>,
        tauri::WebviewWindow<MockRuntime>,
        TestServer,
        tempfile::TempDir,
        String,
    ) {
        let profile = r#"{"id":"0b6f4c2a9d3e4f8a8b1c2d3e4f5a6b7c","name":"Steve",
            "skins":[{"id":"s1","state":"ACTIVE","url":"http://textures.minecraft.net/texture/aa","variant":"SLIM"}],
            "capes":[{"id":"c1","state":"ACTIVE","url":"http://textures.minecraft.net/texture/cc","alias":"Migrator"}]}"#;
        let server = tauri::async_runtime::block_on(TestServer::start(
            [
                "/minecraft/profile",
                "/minecraft/profile/skins",
                "/minecraft/profile/capes/active",
            ]
            .map(|path| (path, profile.as_bytes().to_vec())),
        ));
        let dir = tempfile::tempdir().unwrap();
        let (mut state, secrets) = state_with_memory_secrets(dir.path());
        state.ms = tmcl_auth::MsClient::new(
            "00000000-0000-0000-0000-000000000000",
            tmcl_auth::Endpoints::default(),
        );
        state.minecraft_api = server.url("");
        let session = tmcl_auth::MicrosoftSession {
            refresh_token: "test-refresh".into(),
            access_token: "test-mc".into(),
            expires_at: u64::MAX,
            profile: tmcl_auth::minecraft::McProfile {
                id: "0b6f4c2a9d3e4f8a8b1c2d3e4f5a6b7c".into(),
                name: "Steve".into(),
            },
        };
        let account = state
            .with_db(|_, db| tmcl_auth::store::save_session(db, secrets.as_ref(), &session))
            .unwrap();
        let (app, webview) = mock_app_with(state);
        (app, webview, server, dir, account.id)
    }

    #[test]
    fn skin_profile_upload_and_cape_over_ipc() {
        let (_app, webview, server, dir, id) = skin_ms_app();
        let profile = invoke(
            &webview,
            "skin_profile",
            json!({ "args": { "account_id": id } }),
        )
        .unwrap();
        assert_eq!(profile["skins"][0]["variant"], "slim");
        assert_eq!(profile["skins"][0]["active"], true);
        assert_eq!(profile["capes"][0]["alias"], "Migrator");

        let source = dir.path().join("skin.png");
        std::fs::write(&source, skin_png(64, 64)).unwrap();
        let body =
            json!({ "args": { "path": source.display().to_string(), "variant": "classic" } });
        let skin = invoke(&webview, "skin_library_import", body).unwrap();
        let body = json!({ "args": { "account_id": id, "skin_id": skin["id"] } });
        assert_eq!(invoke(&webview, "skin_upload", body).unwrap(), profile);
        let body = json!({ "args": { "account_id": id, "cape_id": "c1" } });
        assert_eq!(invoke(&webview, "skin_set_cape", body).unwrap(), profile);
        let body = json!({ "args": { "account_id": id } });
        assert_eq!(invoke(&webview, "skin_set_cape", body).unwrap(), profile);
        let paths: Vec<String> = server.requests().into_iter().map(|r| r.path).collect();
        assert_eq!(
            paths,
            [
                "/minecraft/profile",
                "/minecraft/profile/skins",
                "/minecraft/profile/capes/active",
                "/minecraft/profile/capes/active",
            ]
        );

        let body = json!({ "args": { "account_id": id, "skin_id": "0".repeat(64) } });
        assert_eq!(
            error_code(invoke(&webview, "skin_upload", body)),
            ErrorCode::SkinNotFound
        );
        server.fail("/minecraft/profile", [Fault::Status(401)]);
        let err: AppError = serde_json::from_value(
            invoke(
                &webview,
                "skin_profile",
                json!({ "args": { "account_id": id } }),
            )
            .unwrap_err(),
        )
        .unwrap();
        assert_eq!(err.code, ErrorCode::AuthMsSessionExpired);
        assert_eq!(err.params["name"], "Steve");
    }

    #[test]
    fn skin_ms_commands_reject_other_accounts() {
        let dir = tempfile::tempdir().unwrap();
        let (state, _) = state_with_memory_secrets(dir.path());
        let (_app, webview) = mock_app_with(state);
        let offline = invoke(
            &webview,
            "auth_add_offline",
            json!({ "args": { "name": "Dev" } }),
        )
        .unwrap();
        for cmd in ["skin_profile", "skin_set_cape"] {
            let body = json!({ "args": { "account_id": offline["id"] } });
            assert_eq!(
                error_code(invoke(&webview, cmd, body)),
                ErrorCode::CommonInternal
            );
            let body = json!({ "args": { "account_id": "missing" } });
            assert_eq!(
                error_code(invoke(&webview, cmd, body)),
                ErrorCode::AuthAccountNotFound
            );
        }
    }

    #[test]
    fn p2p_validation_and_idle_status_over_ipc() {
        let dir = tempfile::tempdir().unwrap();
        let (_app, webview) = mock_app_with(AppState::with_data(Ok(DataPaths::at(dir.path()))));
        let code = |err: Value| serde_json::from_value::<AppError>(err).unwrap().code;

        let status = invoke(&webview, "p2p_status", json!({})).unwrap();
        assert_eq!(
            status,
            json!({ "starting": false, "running": false, "room": null })
        );
        invoke(&webview, "p2p_stop", json!({})).unwrap();

        // 无效输入在启动任务之前就被拒绝，不会下载 EasyTier。
        let err = invoke(
            &webview,
            "p2p_join",
            json!({ "args": { "room_code": "U/YNZE-U61D-2206-HXRH", "player_name": "Alex" } }),
        )
        .unwrap_err();
        assert_eq!(code(err), ErrorCode::P2pRoomCodeInvalid);
        for name in ["", "   ", &"x".repeat(65)] {
            let err = invoke(
                &webview,
                "p2p_join",
                json!({ "args": { "room_code": "U/YNZE-U61D-2206-HXRG", "player_name": name } }),
            )
            .unwrap_err();
            assert_eq!(code(err), ErrorCode::CommonInternal, "{name:?}");
        }
        let err = invoke(
            &webview,
            "p2p_host",
            json!({ "args": { "mc_port": 0, "player_name": "Alex" } }),
        )
        .unwrap_err();
        assert_eq!(code(err), ErrorCode::CommonInternal);
        assert!(
            !dir.path().join("cache").exists()
                || std::fs::read_dir(dir.path().join("cache"))
                    .unwrap()
                    .next()
                    .is_none()
        );
    }

    #[test]
    fn sakura_key_nodes_and_start_over_ipc() {
        let user = br#"{"id":10,"name":"DemoUser","speed":"10 Mbps","tunnels":2,"realname":1,
            "group":{"name":"g","level":0,"expires":0},"traffic":[0,1024]}"#;
        let nodes = r#"{"5":{"name":"BGP","host":"a.test","description":"","vip":0,"flag":4},
            "7":{"name":"多线","host":"b.test","description":"","vip":0,"flag":516}}"#;
        let terms = r##"{"updated":"2024/02/13","alert":"","content":"# 服务条款"}"##;
        let tunnels = r#"[{"id":3,"name":"mine","type":"tcp","node":5,"local_ip":"127.0.0.1",
            "local_port":22,"remote":"1234","online":false,"note":null}]"#;
        let server = tauri::async_runtime::block_on(TestServer::start([
            ("/user/info", user.to_vec()),
            ("/nodes", nodes.as_bytes().to_vec()),
            ("/system/policy?type=tos", terms.as_bytes().to_vec()),
            ("/tunnels", tunnels.as_bytes().to_vec()),
            ("/tunnel/delete", br#"{"deleted":[3],"failed":[]}"#.to_vec()),
        ]));
        let dir = tempfile::tempdir().unwrap();
        let (mut state, secrets) = state_with_memory_secrets(dir.path());
        state.sakura_api = server.url("");
        let (app, webview) = mock_app_with(state);
        let finished_rx = finished_events(&app);
        let code = |err: Value| serde_json::from_value::<AppError>(err).unwrap().code;

        let status = invoke(&webview, "sakura_status", json!({})).unwrap();
        assert_eq!(
            status,
            json!({ "has_key": false, "room": null, "running": false, "starting": false })
        );
        let err = invoke(&webview, "sakura_user", json!({})).unwrap_err();
        assert_eq!(code(err), ErrorCode::SakuraKeyMissing);

        let saved = invoke(
            &webview,
            "sakura_save_key",
            json!({ "args": { "key": "test-key" } }),
        )
        .unwrap();
        assert_eq!(saved["name"], "DemoUser");
        assert_eq!(saved["verified"], true);
        assert_eq!(secrets.keys(), ["tmcl:sakura:access-key"]);
        let status = invoke(&webview, "sakura_status", json!({})).unwrap();
        assert_eq!(status["has_key"], true);

        let list = invoke(&webview, "sakura_nodes", json!({})).unwrap();
        let nodes = list["nodes"].as_array().unwrap();
        assert_eq!(nodes[0]["id"], 5);
        assert_eq!(nodes[0]["available"], true);
        assert_eq!(nodes[0]["public_game"], false);
        assert_eq!(nodes[1]["available"], false);
        assert_eq!(nodes[1]["public_game"], true);
        let terms = invoke(&webview, "sakura_terms", json!({})).unwrap();
        assert_eq!(terms["updated"], "2024/02/13");
        let list = invoke(&webview, "sakura_tunnels", json!({})).unwrap();
        assert_eq!(list["tunnels"][0]["id"], 3);
        assert_eq!(list["tunnels"][0]["note"], "");
        invoke(
            &webview,
            "sakura_delete_tunnel",
            json!({ "args": { "id": 3 } }),
        )
        .unwrap();

        // 下载信息取不到且本地没有 frpc：任务失败，不留下会话。
        let finished = run_task(
            &webview,
            &finished_rx,
            "sakura_start",
            json!({ "args": { "local_port": 25565, "node": 5, "public": false } }),
        );
        assert_eq!(finished.state, TaskState::Failed);
        assert_eq!(finished.error.unwrap().code, ErrorCode::NetHttpStatus);
        let status = invoke(&webview, "sakura_status", json!({})).unwrap();
        assert_eq!(status["room"], Value::Null);

        // 到本地测试服务器能连上；无效地址与没人监听的端口为 null。
        let addr = server
            .url("")
            .trim_start_matches("http://")
            .trim_end_matches('/')
            .to_owned();
        let ping = invoke(
            &webview,
            "sakura_ping",
            json!({ "args": { "address": addr } }),
        )
        .unwrap();
        assert!(ping["latency_ms"].is_u64());
        // 测试服务器是 HTTP，对握手是否回应取决于实现，这里只检查字段存在。
        assert!(ping["game_responding"].is_boolean());
        for address in ["no-port", "127.0.0.1:0", "127.0.0.1:1"] {
            let ping = invoke(
                &webview,
                "sakura_ping",
                json!({ "args": { "address": address } }),
            );
            assert_eq!(
                ping.unwrap(),
                json!({ "latency_ms": null, "game_responding": null })
            );
        }

        invoke(&webview, "sakura_stop", json!({})).unwrap();
        invoke(&webview, "sakura_clear_key", json!({})).unwrap();
        assert!(secrets.keys().is_empty());
    }

    #[test]
    fn crash_analyze_over_ipc_handles_files_session_log_and_missing_instance() {
        let dir = tempfile::tempdir().unwrap();
        let paths = DataPaths::at(dir.path());
        let (_app, webview) = mock_app_with(AppState::with_data(Ok(paths.clone())));

        let missing = invoke(
            &webview,
            "crash_analyze",
            json!({ "args": { "instance_id": "missing" } }),
        )
        .unwrap_err();
        assert_eq!(missing["code"], "INSTANCE_NOT_FOUND");

        let created = invoke(
            &webview,
            "instance_create",
            json!({ "args": { "name": "CrashTest", "game_version": "1.20.1" } }),
        )
        .unwrap();
        let id = created["id"].as_str().unwrap();
        let game = paths.instance_game_dir(id);
        std::fs::create_dir_all(game.join("crash-reports")).unwrap();
        std::fs::write(
            game.join("crash-reports/crash-2026-11-01_12.00.00-client.txt"),
            "Time: 2026-11-01 12:00:00\nDescription: Out of memory --accessToken secret_tok\njava.lang.OutOfMemoryError: Java heap space\n",
        )
        .unwrap();

        let res = invoke(
            &webview,
            "crash_analyze",
            json!({
                "args": {
                    "instance_id": id,
                    "session_log": "-Xmx2048M\nNative memory allocation (malloc) failed to allocate 1048576 bytes"
                }
            }),
        )
        .unwrap();
        assert_eq!(
            res["crash_report_file"],
            "crash-2026-11-01_12.00.00-client.txt"
        );
        assert_eq!(res["summary"]["minecraft_version"], "1.20.1");
        assert!(
            !res["summary"]["description"]
                .as_str()
                .unwrap()
                .contains("secret_tok")
        );
        let ids: Vec<&str> = res["diagnoses"]
            .as_array()
            .unwrap()
            .iter()
            .map(|d| d["rule_id"].as_str().unwrap())
            .collect();
        assert_eq!(ids, ["memory.native_allocation", "memory.heap_space"]);
        assert_eq!(res["diagnoses"][1]["params"]["max_heap"], "2048M");
    }
}
