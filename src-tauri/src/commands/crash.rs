//! `crash_*` 命令：分析实例崩溃报告与最新运行日志（PLAN.md M3-03）。

use std::path::Path;
use std::time::SystemTime;

use serde::Deserialize;
use tauri::State;
use tmcl_common::{AppError, AppResult, ErrorCode};
use tmcl_crash::{CrashAnalysis, MAX_LOG_BYTES, analyze_text, read_bounded_file, sanitize};
use tmcl_instance::InstanceStore;
use tmcl_instance::store::is_valid_id;
use ts_rs::TS;

use crate::state::AppState;

/// `crash_analyze` 的参数。
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, TS)]
pub struct CrashAnalyzeArgs {
    /// 要分析的实例 ID。
    pub instance_id: String,
    /// 当前会话捕获的控制台输出（可选），与 `logs/latest.log` 合并以覆盖启动早期崩溃。
    #[serde(default)]
    #[ts(optional)]
    pub session_log: Option<String>,
}

/// 分析实例最新的 `crash-reports/*`、`logs/latest.log` 及可选的会话控制台日志。
///
/// 实例不存在或 ID 非法时返回 `INSTANCE_NOT_FOUND`；若 `instance.json` 可读，
/// 会在报告与日志未提取到 `minecraft_version` 时用实例版本回填。
#[tauri::command]
pub async fn crash_analyze(
    state: State<'_, AppState>,
    args: CrashAnalyzeArgs,
) -> Result<CrashAnalysis, AppError> {
    let paths = state.data()?.clone();
    if !is_valid_id(&args.instance_id) || !paths.instance_dir(&args.instance_id).is_dir() {
        return Err(AppError::new(ErrorCode::InstanceNotFound).with_param("id", &args.instance_id));
    }
    let loader_summary = state
        .with_db(|p, db| InstanceStore::new(p, db).get(&args.instance_id))
        .ok()
        .map(|cfg| {
            let loader = cfg
                .loader
                .map(|l| format!("{} {}", l.kind.as_str(), l.version));
            (cfg.game_version, loader)
        });
    let game_dir = paths.instance_game_dir(&args.instance_id);
    let session_log = args.session_log;

    tauri::async_runtime::spawn_blocking(move || {
        analyze_instance(
            &game_dir,
            session_log.as_deref(),
            loader_summary.as_ref().map(|(v, _)| v.as_str()),
            loader_summary.as_ref().and_then(|(_, l)| l.as_deref()),
        )
    })
    .await
    .map_err(|e| AppError::new(ErrorCode::CommonInternal).with_detail(e.to_string()))?
}

fn analyze_instance(
    game_dir: &Path,
    session_log: Option<&str>,
    fallback_mc: Option<&str>,
    instance_loader: Option<&str>,
) -> AppResult<CrashAnalysis> {
    let report = find_latest_report(&game_dir.join("crash-reports"))?;
    let report_text = report
        .as_ref()
        .map(|(_, p)| read_bounded_file(p, MAX_LOG_BYTES))
        .transpose()?;
    let log_path = game_dir.join("logs").join("latest.log");
    let file_log = log_path
        .is_file()
        .then(|| read_bounded_file(&log_path, MAX_LOG_BYTES))
        .transpose()?;
    let merged_log = merge_logs(file_log, session_log);

    let mut analysis = analyze_text(report_text.as_deref(), merged_log.as_deref());
    if let Some(heap) = merged_log.as_deref().and_then(extract_xmx_arg) {
        for diag in &mut analysis.diagnoses {
            if diag.rule_id == "memory.heap_space" && !diag.params.contains_key("max_heap") {
                diag.params.insert("max_heap".to_owned(), sanitize(&heap));
            }
        }
    }
    analysis.crash_report_file = report.map(|(name, _)| sanitize(&name));
    if analysis.summary.minecraft_version.is_none()
        && let Some(mc) = fallback_mc.map(str::trim).filter(|s| !s.is_empty())
    {
        analysis.summary.minecraft_version = Some(sanitize(mc));
    }
    if let (Some(mc), Some(loader)) = (&mut analysis.summary.minecraft_version, instance_loader) {
        let clean_loader = sanitize(loader.trim());
        if !clean_loader.is_empty() && !mc.contains(&clean_loader) {
            mc.push_str(" (");
            mc.push_str(&clean_loader);
            mc.push(')');
        }
    }
    Ok(analysis)
}

fn find_latest_report(dir: &Path) -> AppResult<Option<(String, std::path::PathBuf)>> {
    let entries = match std::fs::read_dir(dir) {
        Ok(e) => e,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(AppError::from(e).with_param("path", dir.display())),
    };
    let mut best: Option<(Option<SystemTime>, String, std::path::PathBuf)> = None;
    for entry in entries.filter_map(Result::ok) {
        let Ok(name) = entry.file_name().into_string() else {
            continue;
        };
        if !entry.file_type().is_ok_and(|t| t.is_file())
            || !(name.ends_with(".txt") || name.ends_with(".log"))
        {
            continue;
        }
        let mtime = entry.metadata().ok().and_then(|m| m.modified().ok());
        if best
            .as_ref()
            .is_none_or(|(bm, bn, _)| (mtime, &name) > (*bm, bn))
        {
            best = Some((mtime, name, entry.path()));
        }
    }
    Ok(best.map(|(_, name, path)| (name, path)))
}

fn merge_logs(file_log: Option<String>, session_log: Option<&str>) -> Option<String> {
    let session = session_log
        .filter(|s| !s.trim().is_empty())
        .map(|s| bound_str(s, MAX_LOG_BYTES as usize));
    match (file_log, session) {
        (Some(f), Some(s)) => {
            Some(bound_str(&format!("{f}\n{s}"), MAX_LOG_BYTES as usize).into_owned())
        }
        (Some(f), None) => Some(f),
        (None, Some(s)) => Some(s.into_owned()),
        (None, None) => None,
    }
}

fn extract_xmx_arg(text: &str) -> Option<String> {
    let mut rest = text;
    while let Some(pos) = rest.find("-Xmx") {
        let after = &rest[pos + 4..];
        let digits_len = after.bytes().take_while(u8::is_ascii_digit).count();
        if digits_len > 0
            && let Some(&unit) = after.as_bytes().get(digits_len)
            && matches!(unit, b'k' | b'K' | b'm' | b'M' | b'g' | b'G')
        {
            return Some(after[..=digits_len].to_owned());
        }
        rest = after;
    }
    None
}

fn bound_str(text: &str, max_bytes: usize) -> std::borrow::Cow<'_, str> {
    if text.len() <= max_bytes {
        return std::borrow::Cow::Borrowed(text);
    }
    let head_end = text.floor_char_boundary(max_bytes / 4);
    let tail_start = text.ceil_char_boundary(text.len() - (max_bytes - max_bytes / 4));
    let head = text[..head_end]
        .rfind('\n')
        .map_or(&text[..head_end], |i| &text[..i]);
    let tail_slice = &text[tail_start..];
    let tail = match tail_slice.split_once('\n') {
        Some((_, r)) if !r.is_empty() => r,
        _ => tail_slice,
    };
    std::borrow::Cow::Owned(format!("{head}\n{tail}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn merges_session_console_crash_without_latest_log() {
        let dir = tempfile::tempdir().unwrap();
        let console = "Exception in thread \"main\" java.lang.UnsupportedClassVersionError: \
            net/minecraft/bundler/Main has been compiled by a more recent version of the Java Runtime \
            (class file version 65.0), this version of the Java Runtime only recognizes class file versions up to 61.0";
        let res = analyze_instance(
            dir.path(),
            Some(console),
            Some("1.20.6"),
            Some("fabric 0.16.5"),
        )
        .unwrap();
        assert_eq!(
            res.summary.minecraft_version.as_deref(),
            Some("1.20.6 (fabric 0.16.5)")
        );
        assert_eq!(res.diagnoses[0].rule_id, "java.unsupported_class_version");
        assert_eq!(
            res.diagnoses[0]
                .params
                .get("required_java")
                .map(String::as_str),
            Some("21")
        );
    }

    #[test]
    fn bounds_oversized_utf8_session_log() {
        let huge = format!("HEAD\n{}TAIL_MARKER\n", "中a".repeat(400));
        let bounded = bound_str(&huge, 128);
        assert!(bounded.len() <= 129);
        assert!(bounded.starts_with("HEAD"));
        assert!(bounded.contains("TAIL_MARKER"));
    }
}
