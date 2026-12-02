//! `tmcl-crash`：Minecraft Java 版崩溃报告与日志规则分析引擎（PLAN.md M3-03）。
//!
//! 功能模块 crate，仅依赖 `core/*`（`tmcl-common`），不依赖 `tauri` 或其他 `modules/*`。
//!
//! - [`rules`]：JSON 规则结构、Schema 校验、Class 主版本换算与正则捕获参数提取。
//! - [`analyze`]：崩溃报告与 `latest.log` 有界读取、环境摘要解析、脱敏与优先级归并。

pub mod analyze;
pub mod rules;

pub use analyze::{
    CrashAnalysis, CrashDiagnosis, CrashSummary, MAX_LOG_BYTES, analyze_game_dir,
    analyze_game_dir_with, analyze_text, analyze_text_with, read_bounded_file, sanitize,
};
pub use rules::{
    CrashCategory, CrashRule, LogSource, MatchCondition, RULE_SCHEMA_VERSION, RuleConfidence,
    RuleEngine, RuleFile, builtin_engine, builtin_rules, class_major_to_java,
};
