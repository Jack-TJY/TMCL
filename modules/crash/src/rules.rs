//! JSON 崩溃规则定义、校验与正则匹配引擎。

use std::cmp::Reverse;
use std::collections::{BTreeMap, HashSet};
use std::sync::LazyLock;

use regex::Regex;
use serde::{Deserialize, Serialize};
use tmcl_common::{AppError, AppResult, ErrorCode};
use ts_rs::TS;

use crate::analyze::{CrashDiagnosis, sanitize};

/// 当前支持的规则库 JSON `schema` 版本。
pub const RULE_SCHEMA_VERSION: u32 = 1;

const BUILTIN_FILES: &[&str] = &[
    include_str!("../rules/java.json"),
    include_str!("../rules/memory.json"),
    include_str!("../rules/dependencies.json"),
    include_str!("../rules/conflicts.json"),
    include_str!("../rules/graphics.json"),
    include_str!("../rules/world_config.json"),
];

/// 崩溃原因分类（机器可读枚举，供前端筛选与渲染）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum CrashCategory {
    JavaVersion,
    OutOfMemory,
    MissingDependency,
    ModConflict,
    LoaderMismatch,
    GraphicsDriver,
    OpenglError,
    CorruptedConfigOrWorld,
}

/// 规则命中的置信度。
#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, TS,
)]
#[serde(rename_all = "snake_case")]
pub enum RuleConfidence {
    Low,
    Medium,
    #[default]
    High,
}

/// 规则适用的日志来源。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum LogSource {
    CrashReport,
    LatestLog,
    #[default]
    Any,
}

/// 单条匹配条件：子串或正则表达式（命名捕获组会提取到诊断参数 `params`）。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MatchCondition {
    Contains(String),
    Regex(String),
}

/// JSON 规则定义。仅包含规则元数据与提取规则，不硬编码面向最终用户的文案。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CrashRule {
    pub id: String,
    pub category: CrashCategory,
    pub priority: u32,
    #[serde(default)]
    pub confidence: RuleConfidence,
    #[serde(default)]
    pub source: LogSource,
    #[serde(default)]
    pub all: Vec<MatchCondition>,
    #[serde(default)]
    pub any: Vec<MatchCondition>,
    #[serde(default)]
    pub none: Vec<MatchCondition>,
    #[serde(default)]
    pub extract: Vec<String>,
    #[serde(default)]
    pub defaults: BTreeMap<String, String>,
    #[serde(default)]
    pub note: Option<String>,
}

/// 单个规则文件（`rules/*.json`）的反序列化结构。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RuleFile {
    pub schema: u32,
    pub rules: Vec<CrashRule>,
}

#[derive(Debug)]
enum CompiledCond {
    Contains(String),
    Regex(Regex),
}

#[derive(Debug)]
struct CompiledRule {
    def: CrashRule,
    all: Vec<CompiledCond>,
    any: Vec<CompiledCond>,
    none: Vec<CompiledCond>,
    extract: Vec<Regex>,
}

/// 编译后的规则匹配引擎，支持内置规则集与外部自定义 JSON 规则扩展。
#[derive(Debug, Default)]
pub struct RuleEngine {
    defs: Vec<CrashRule>,
    compiled: Vec<CompiledRule>,
}

static BUILTIN_ENGINE: LazyLock<RuleEngine> =
    LazyLock::new(|| RuleEngine::load_builtin().unwrap_or_default());

/// 返回全局编译好的内置规则引擎。
pub fn builtin_engine() -> &'static RuleEngine {
    &BUILTIN_ENGINE
}

/// 返回按优先级降序排列的全部内置规则定义。
pub fn builtin_rules() -> &'static [CrashRule] {
    builtin_engine().rules()
}

/// 将 JVM class file 主版本号换算为对应的 Java 主版本（如 `52 -> 8`、`61 -> 17`、`65 -> 21`）。
pub fn class_major_to_java(class_major: u32) -> Option<u32> {
    (45..=100).contains(&class_major).then(|| class_major - 44)
}

impl RuleEngine {
    /// 加载并校验全部内置规则文件。
    pub fn load_builtin() -> AppResult<Self> {
        let mut engine = Self::default();
        for json in BUILTIN_FILES {
            engine.extend_from_json_str(json)?;
        }
        Ok(engine)
    }

    /// 从单个 JSON 规则文件字符串构建规则引擎。
    pub fn from_json_str(json: &str) -> AppResult<Self> {
        let mut engine = Self::default();
        engine.extend_from_json_str(json)?;
        Ok(engine)
    }

    /// 追加外部 JSON 规则并重新按优先级排序；校验 schema、唯一 ID、非空条件与正则表达式合法性。
    pub fn extend_from_json_str(&mut self, json: &str) -> AppResult<()> {
        let file: RuleFile = serde_json::from_str(json)?;
        if file.schema != RULE_SCHEMA_VERSION {
            return Err(AppError::new(ErrorCode::CommonConfigSchemaUnsupported)
                .with_param("schema", file.schema)
                .with_param("supported", RULE_SCHEMA_VERSION));
        }
        let mut ids: HashSet<String> = self.defs.iter().map(|r| r.id.clone()).collect();
        for rule in file.rules {
            if rule.id.trim().is_empty() || !ids.insert(rule.id.clone()) {
                return Err(rule_err(&rule.id, "empty or duplicate crash rule id"));
            }
            if rule.all.is_empty() && rule.any.is_empty() {
                return Err(rule_err(&rule.id, "missing `all` or `any` condition"));
            }
            self.compiled.push(compile_rule(rule)?);
        }
        self.compiled
            .sort_by_key(|r| (Reverse(r.def.priority), r.def.id.clone()));
        self.defs = self.compiled.iter().map(|c| c.def.clone()).collect();
        Ok(())
    }

    /// 当前引擎加载的全部规则定义（已按优先级排序）。
    pub fn rules(&self) -> &[CrashRule] {
        &self.defs
    }

    pub(crate) fn match_source(&self, source: LogSource, text: &str) -> Vec<CrashDiagnosis> {
        self.compiled
            .iter()
            .filter_map(|r| eval_rule(r, source, text))
            .collect()
    }
}

fn rule_err(id: &str, msg: impl AsRef<str>) -> AppError {
    AppError::new(ErrorCode::CommonJson)
        .with_param("rule_id", id)
        .with_detail(msg)
}

fn compile_list(id: &str, xs: &[MatchCondition]) -> AppResult<Vec<CompiledCond>> {
    xs.iter()
        .map(|c| match c {
            MatchCondition::Contains(s) if !s.is_empty() => Ok(CompiledCond::Contains(s.clone())),
            MatchCondition::Regex(p) if !p.is_empty() => Regex::new(p)
                .map(CompiledCond::Regex)
                .map_err(|e| rule_err(id, e.to_string())),
            _ => Err(rule_err(id, "empty condition pattern")),
        })
        .collect()
}

fn compile_rule(def: CrashRule) -> AppResult<CompiledRule> {
    let (all, any, none) = (
        compile_list(&def.id, &def.all)?,
        compile_list(&def.id, &def.any)?,
        compile_list(&def.id, &def.none)?,
    );
    let extract = def
        .extract
        .iter()
        .map(|p| Regex::new(p).map_err(|e| rule_err(&def.id, e.to_string())))
        .collect::<AppResult<_>>()?;
    Ok(CompiledRule {
        def,
        all,
        any,
        none,
        extract,
    })
}

fn eval_rule(r: &CompiledRule, source: LogSource, text: &str) -> Option<CrashDiagnosis> {
    if (r.def.source != LogSource::Any && r.def.source != source)
        || r.none.iter().any(|c| eval_cond(c, text, None).is_some())
    {
        return None;
    }
    let (mut params, mut best) = (r.def.defaults.clone(), None::<(bool, usize)>);
    let mut rec = |h: (bool, usize)| {
        if best.is_none_or(|(re, _)| !re && h.0) {
            best = Some(h);
        }
    };
    for c in &r.all {
        rec(eval_cond(c, text, Some(&mut params))?);
    }
    if !r.any.is_empty()
        && r.any
            .iter()
            .filter_map(|c| eval_cond(c, text, Some(&mut params)))
            .inspect(|&h| rec(h))
            .count()
            == 0
    {
        return None;
    }
    for re in &r.extract {
        capture_named(re, text, &mut params);
    }
    enrich_params(&mut params);
    Some(CrashDiagnosis {
        rule_id: r.def.id.clone(),
        category: r.def.category,
        confidence: r.def.confidence,
        priority: r.def.priority,
        params: params.into_iter().map(|(k, v)| (k, sanitize(&v))).collect(),
        matched_line: best
            .and_then(|(_, off)| line_at_offset(text, off))
            .map(sanitize),
    })
}

fn eval_cond(
    c: &CompiledCond,
    text: &str,
    p: Option<&mut BTreeMap<String, String>>,
) -> Option<(bool, usize)> {
    match (c, p) {
        (CompiledCond::Contains(s), _) => text.find(s.as_str()).map(|i| (false, i)),
        (CompiledCond::Regex(re), Some(p)) => capture_named(re, text, p).map(|i| (true, i)),
        (CompiledCond::Regex(re), None) => re.find(text).map(|m| (true, m.start())),
    }
}

fn capture_named(re: &Regex, text: &str, params: &mut BTreeMap<String, String>) -> Option<usize> {
    let caps = re.captures(text)?;
    for name in re.capture_names().flatten() {
        if let Some(m) = caps.name(name) {
            params.insert(name.to_owned(), m.as_str().trim().to_owned());
        }
    }
    Some(caps.get(0)?.start())
}

fn line_at_offset(text: &str, off: usize) -> Option<&str> {
    let s = text[..off].rfind('\n').map_or(0, |i| i + 1);
    let e = text[off..].find('\n').map_or(text.len(), |i| off + i);
    Some(text[s..e].trim()).filter(|l| !l.is_empty())
}

fn enrich_params(params: &mut BTreeMap<String, String>) {
    let map_j = |p: &BTreeMap<String, String>, k: &str| {
        p.get(k)?.parse().ok().and_then(class_major_to_java)
    };
    if !params.contains_key("required_java")
        && let Some(j) = map_j(params, "required_class_major")
    {
        params.insert("required_java".to_owned(), j.to_string());
    }
    if !params.contains_key("current_java")
        && let Some(j) = map_j(params, "max_supported_class_major")
    {
        params.insert("current_java".to_owned(), j.to_string());
    }
    if !params.contains_key("gpu_vendor")
        && let Some(d) = params.get("driver_dll").map(|s| s.to_ascii_lowercase())
    {
        let map = [
            ("atio", "amd"),
            ("atig", "amd"),
            ("amdxc", "amd"),
            ("nvoglv", "nvidia"),
            ("ig", "intel"),
            ("xe", "intel"),
        ];
        if let Some((_, v)) = map.into_iter().find(|(pfx, _)| d.starts_with(pfx)) {
            params.insert("gpu_vendor".to_owned(), v.to_owned());
        }
    }
}
