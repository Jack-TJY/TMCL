//! 崩溃报告与运行日志采集、基础摘要解析、隐私脱敏与诊断归并。

use std::cmp::Reverse;
use std::collections::{BTreeMap, HashSet};
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::sync::LazyLock;
use std::time::SystemTime;

use regex::Regex;
use serde::{Deserialize, Serialize};
use tmcl_common::diagnostics::Scrubber;
use tmcl_common::{AppError, AppResult, redact};
use ts_rs::TS;

use crate::rules::{CrashCategory, LogSource, RuleConfidence, RuleEngine, builtin_engine};

/// 单个崩溃报告或日志文件读取上限（4 MiB），防止超大日志撑爆内存。
pub const MAX_LOG_BYTES: u64 = 4 * 1024 * 1024;

const SKIP_MODS: &[&str] = &[
    "minecraft",
    "java",
    "forge",
    "neoforge",
    "fml",
    "mcp",
    "fabricloader",
    "quilt_loader",
    "mixinextras",
];

/// 从崩溃报告或最新日志提取的基础环境摘要（全部字段均已脱敏）。
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
pub struct CrashSummary {
    pub time: Option<String>,
    pub description: Option<String>,
    pub minecraft_version: Option<String>,
    pub operating_system: Option<String>,
    pub java_version: Option<String>,
    pub exception: Option<String>,
    pub mods: Vec<String>,
}

/// 单条规则命中诊断结果（仅含机器可读 ID 与插值参数，无界面死文案）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
pub struct CrashDiagnosis {
    pub rule_id: String,
    pub category: CrashCategory,
    pub confidence: RuleConfidence,
    pub priority: u32,
    pub params: BTreeMap<String, String>,
    pub matched_line: Option<String>,
}

/// 一次崩溃日志分析的完整输出。
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
pub struct CrashAnalysis {
    pub crash_report_file: Option<String>,
    pub summary: CrashSummary,
    pub diagnoses: Vec<CrashDiagnosis>,
}

static SCRUBBER: LazyLock<(Scrubber, Vec<Regex>)> = LazyLock::new(|| {
    let mut s = Scrubber::new();
    if let Some(home) = std::env::home_dir() {
        s = s.with_home(&home);
    }
    let pats = [
        r#"(?i)(--uuid(?:\s+|=)["']?)[0-9a-f-]{32,36}"#,
        r#"(?i)(\btoken:)[^\s)"',;]+"#,
    ];
    (
        s,
        pats.into_iter()
            .filter_map(|p| Regex::new(p).ok())
            .collect(),
    )
});

/// 调用 `tmcl_common::redact` 与路径/邮箱/UUID 脱敏器清理一段日志文本。
pub fn sanitize(text: &str) -> String {
    let mut out = SCRUBBER.0.scrub(&redact(text));
    for re in &SCRUBBER.1 {
        if re.is_match(&out) {
            out = re.replace_all(&out, "${1}***").into_owned();
        }
    }
    out
}

/// 使用内置规则库直接分析崩溃报告与 `latest.log` 文本。
pub fn analyze_text(crash_report: Option<&str>, latest_log: Option<&str>) -> CrashAnalysis {
    analyze_text_with(builtin_engine(), crash_report, latest_log)
}

/// 使用指定规则引擎分析崩溃报告与 `latest.log` 文本。
pub fn analyze_text_with(
    engine: &RuleEngine,
    crash_report: Option<&str>,
    latest_log: Option<&str>,
) -> CrashAnalysis {
    let mut by_id: BTreeMap<String, CrashDiagnosis> = BTreeMap::new();
    let sources = [
        (LogSource::CrashReport, crash_report),
        (LogSource::LatestLog, latest_log),
    ];
    for (src, text) in sources.into_iter().filter_map(|(s, t)| Some((s, t?))) {
        for hit in engine.match_source(src, text) {
            if let Some(prev) = by_id.get_mut(&hit.rule_id) {
                for (k, v) in hit.params {
                    prev.params.entry(k).or_insert(v);
                }
                prev.matched_line = prev.matched_line.take().or(hit.matched_line);
            } else {
                by_id.insert(hit.rule_id.clone(), hit);
            }
        }
    }
    let mut diagnoses: Vec<_> = by_id.into_values().collect();
    diagnoses.sort_by_key(|d| (Reverse(d.priority), d.rule_id.clone()));
    CrashAnalysis {
        crash_report_file: None,
        summary: parse_summary(crash_report, latest_log),
        diagnoses,
    }
}

/// 读取实例 `game_dir` 下最新的 `crash-reports/*` 与 `logs/latest.log` 并使用内置规则库分析。
pub fn analyze_game_dir(game_dir: &Path) -> AppResult<CrashAnalysis> {
    analyze_game_dir_with(builtin_engine(), game_dir)
}

/// 读取实例 `game_dir` 并使用指定规则引擎分析。
pub fn analyze_game_dir_with(engine: &RuleEngine, game_dir: &Path) -> AppResult<CrashAnalysis> {
    let report = find_latest_report(&game_dir.join("crash-reports"))?;
    let report_text = report
        .as_ref()
        .map(|(_, p)| read_bounded_file(p, MAX_LOG_BYTES))
        .transpose()?;
    let log_path = game_dir.join("logs").join("latest.log");
    let log_text = log_path
        .is_file()
        .then(|| read_bounded_file(&log_path, MAX_LOG_BYTES))
        .transpose()?;
    let mut res = analyze_text_with(engine, report_text.as_deref(), log_text.as_deref());
    res.crash_report_file = report.map(|(n, _)| sanitize(&n));
    Ok(res)
}

fn find_latest_report(dir: &Path) -> AppResult<Option<(String, PathBuf)>> {
    let entries = match std::fs::read_dir(dir) {
        Ok(e) => e,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(AppError::from(e).with_param("path", dir.display())),
    };
    let mut best: Option<(Option<SystemTime>, String, PathBuf)> = None;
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

/// 读取文件，超出 `max_bytes` 时保留首部 1/4 与尾部 3/4 完整行，兼顾头部异常摘要与尾部崩溃栈。
pub fn read_bounded_file(path: &Path, max_bytes: u64) -> AppResult<String> {
    let map_io = |e: std::io::Error| AppError::from(e).with_param("path", path.display());
    let mut file = File::open(path).map_err(map_io)?;
    let len = file.metadata().map_err(map_io)?.len();
    if len <= max_bytes {
        let mut buf = Vec::new();
        file.read_to_end(&mut buf).map_err(map_io)?;
        return Ok(String::from_utf8_lossy(&buf).into_owned());
    }
    let (hlen, tlen) = (
        (max_bytes / 4) as usize,
        (max_bytes - max_bytes / 4) as usize,
    );
    let (mut hbuf, mut tbuf) = (vec![0u8; hlen], vec![0u8; tlen]);
    file.read_exact(&mut hbuf).map_err(map_io)?;
    file.seek(SeekFrom::Start(len - tlen as u64))
        .map_err(map_io)?;
    file.read_exact(&mut tbuf).map_err(map_io)?;
    let (hs, ts) = (
        String::from_utf8_lossy(&hbuf),
        String::from_utf8_lossy(&tbuf),
    );
    Ok(format!(
        "{}\n{}",
        hs.rfind('\n').map_or(&*hs, |i| &hs[..i]),
        ts.split_once('\n').map_or("", |(_, r)| r)
    ))
}

fn set_pfx(line: &str, pfx: &str, slot: &mut Option<String>) -> bool {
    let Some(v) = line.strip_prefix(pfx).map(str::trim) else {
        return false;
    };
    if slot.is_none() && !v.is_empty() {
        *slot = Some(sanitize(v));
    }
    true
}

fn parse_summary(crash_report: Option<&str>, latest_log: Option<&str>) -> CrashSummary {
    let (mut s, mut seen) = (CrashSummary::default(), HashSet::new());
    if let Some(report) = crash_report {
        let (mut after_desc, mut in_fabric) = (false, false);
        for raw in report.lines() {
            let t = raw.trim();
            if after_desc && s.exception.is_none() && !t.is_empty() && !t.starts_with("//") {
                if !t.starts_with("-- ") && !raw.starts_with('\t') {
                    s.exception = Some(sanitize(t));
                }
                after_desc = false;
            }
            set_pfx(t, "Time:", &mut s.time);
            after_desc |= set_pfx(t, "Description:", &mut s.description);
            set_pfx(t, "Minecraft Version:", &mut s.minecraft_version);
            set_pfx(t, "Operating System:", &mut s.operating_system);
            set_pfx(t, "Java Version:", &mut s.java_version);
            if let Some(v) = t.strip_prefix("Suspected Mods:").map(str::trim)
                && !v.is_empty()
                && !matches!(v.to_ascii_lowercase().as_str(), "none" | "unknown")
            {
                v.split(',')
                    .for_each(|m| push_mod(&mut s.mods, &mut seen, None, m));
            }
            if matches!(t, "Fabric Mods:" | "Quilt Mods:") {
                in_fabric = true;
            } else if in_fabric && let Some(rest) = raw.strip_prefix("\t\t") {
                if !rest.starts_with('\t')
                    && let Some((id, _)) = rest.split_once(':')
                {
                    push_mod(&mut s.mods, &mut seen, Some(id.trim()), rest.trim());
                }
            } else if in_fabric && !t.is_empty() {
                in_fabric = false;
            }
            if t.contains('|') {
                let c: Vec<&str> = t
                    .split('|')
                    .map(str::trim)
                    .filter(|x| !x.is_empty())
                    .collect();
                let p = (c.len() >= 4 && c[0].ends_with(".jar"))
                    .then(|| (c[2], c[3]))
                    .or_else(|| {
                        (c.len() >= 4
                            && c[0].bytes().all(|b| b.is_ascii_uppercase())
                            && c[0] != "STATE")
                            .then(|| (c[1], c[2]))
                    });
                if let Some((id, ver)) = p {
                    push_mod(&mut s.mods, &mut seen, Some(id), &format!("{id}: {ver}"));
                }
            }
        }
    }
    if let Some(log) = latest_log {
        parse_log_fallbacks(log, &mut s);
    }
    s
}

fn push_mod(mods: &mut Vec<String>, seen: &mut HashSet<String>, id: Option<&str>, raw: &str) {
    if !id.is_some_and(|i| i.is_empty() || SKIP_MODS.iter().any(|b| i.eq_ignore_ascii_case(b))) {
        let clean = sanitize(raw.trim());
        if !clean.is_empty() && seen.insert(clean.clone()) {
            mods.push(clean);
        }
    }
}

fn parse_log_fallbacks(log: &str, s: &mut CrashSummary) {
    static MC_RE: LazyLock<Option<Regex>> =
        LazyLock::new(|| Regex::new(r"Loading Minecraft ([0-9][0-9A-Za-z.+-]*)").ok());
    static EXC_RE: LazyLock<Option<Regex>> = LazyLock::new(|| {
        Regex::new(r#"(?:Exception in thread "[^"]+"\s+|Caused by:\s+)?([A-Za-z0-9_$.]+(?:Exception|Error)(?::\s*[^\r\n]*)?)"#).ok()
    });
    if s.minecraft_version.is_none()
        && let Some(c) = MC_RE.as_ref().and_then(|r| r.captures(log))
    {
        set_pfx(&c[1], "", &mut s.minecraft_version);
    }
    for line in log.lines().map(str::trim) {
        set_pfx(line, "OS:", &mut s.operating_system);
        set_pfx(line, "JRE version:", &mut s.java_version);
        if s.exception.is_none() && line.contains("EXCEPTION_ACCESS_VIOLATION") {
            set_pfx(line.trim_start_matches('#'), "", &mut s.exception);
        }
    }
    if s.exception.is_none()
        && let Some(c) = EXC_RE.as_ref().and_then(|r| r.captures(log))
    {
        set_pfx(&c[1], "", &mut s.exception);
    }
}
