// 崩溃诊断格式化纯函数（PLAN.md M3-03）：显式映射全部 17 条内置规则、8 种原因分类与提取参数标签，
// 保证 scripts/i18n-check.mjs 的静态字符串字面量扫描零漏报，同时对自定义或未知规则优雅回退。
import type { CrashCategory } from "../../bindings/CrashCategory";
import type { CrashDiagnosis } from "../../bindings/CrashDiagnosis";
import type { CrashSummary } from "../../bindings/CrashSummary";
import type { RuleConfidence } from "../../bindings/RuleConfidence";

export type TranslateFn = (key: string, params?: Record<string, unknown>) => string;

export interface RuleI18nEntry {
  titleKey: string;
  suggestionKey: string;
}

/** 全部 17 条内置崩溃规则的显式翻译键表。 */
export const RULE_I18N_MAP: Record<string, RuleI18nEntry> = {
  "java.unsupported_class_version": {
    titleKey: "crash.rules.java_unsupported_class_version.title",
    suggestionKey: "crash.rules.java_unsupported_class_version.suggestion",
  },
  "java.legacy_forge_appclassloader": {
    titleKey: "crash.rules.java_legacy_forge_appclassloader.title",
    suggestionKey: "crash.rules.java_legacy_forge_appclassloader.suggestion",
  },
  "memory.native_allocation": {
    titleKey: "crash.rules.memory_native_allocation.title",
    suggestionKey: "crash.rules.memory_native_allocation.suggestion",
  },
  "memory.heap_space": {
    titleKey: "crash.rules.memory_heap_space.title",
    suggestionKey: "crash.rules.memory_heap_space.suggestion",
  },
  "memory.metaspace": {
    titleKey: "crash.rules.memory_metaspace.title",
    suggestionKey: "crash.rules.memory_metaspace.suggestion",
  },
  "memory.direct_buffer": {
    titleKey: "crash.rules.memory_direct_buffer.title",
    suggestionKey: "crash.rules.memory_direct_buffer.suggestion",
  },
  "dep.fabric_missing": {
    titleKey: "crash.rules.dep_fabric_missing.title",
    suggestionKey: "crash.rules.dep_fabric_missing.suggestion",
  },
  "dep.forge_missing": {
    titleKey: "crash.rules.dep_forge_missing.title",
    suggestionKey: "crash.rules.dep_forge_missing.suggestion",
  },
  "loader.language_provider_mismatch": {
    titleKey: "crash.rules.loader_language_provider_mismatch.title",
    suggestionKey: "crash.rules.loader_language_provider_mismatch.suggestion",
  },
  "dep.fabric_api_class_missing": {
    titleKey: "crash.rules.dep_fabric_api_class_missing.title",
    suggestionKey: "crash.rules.dep_fabric_api_class_missing.suggestion",
  },
  "conflict.duplicate_mods": {
    titleKey: "crash.rules.conflict_duplicate_mods.title",
    suggestionKey: "crash.rules.conflict_duplicate_mods.suggestion",
  },
  "conflict.fabric_incompatible": {
    titleKey: "crash.rules.conflict_fabric_incompatible.title",
    suggestionKey: "crash.rules.conflict_fabric_incompatible.suggestion",
  },
  "conflict.mixin_apply_failed": {
    titleKey: "crash.rules.conflict_mixin_apply_failed.title",
    suggestionKey: "crash.rules.conflict_mixin_apply_failed.suggestion",
  },
  "graphics.driver_access_violation": {
    titleKey: "crash.rules.graphics_driver_access_violation.title",
    suggestionKey: "crash.rules.graphics_driver_access_violation.suggestion",
  },
  "opengl.glfw_driver_unsupported": {
    titleKey: "crash.rules.opengl_glfw_driver_unsupported.title",
    suggestionKey: "crash.rules.opengl_glfw_driver_unsupported.suggestion",
  },
  "opengl.glfw_context_unavailable": {
    titleKey: "crash.rules.opengl_glfw_context_unavailable.title",
    suggestionKey: "crash.rules.opengl_glfw_context_unavailable.suggestion",
  },
  "config.corrupted_mod_config": {
    titleKey: "crash.rules.config_corrupted_mod_config.title",
    suggestionKey: "crash.rules.config_corrupted_mod_config.suggestion",
  },
};

/** 8 种崩溃分类的标签与通用回退建议翻译键。 */
export const CATEGORY_KEY_MAP: Record<
  CrashCategory,
  { labelKey: string; fallbackSuggestionKey: string }
> = {
  java_version: {
    labelKey: "crash.category.java_version.label",
    fallbackSuggestionKey: "crash.category.java_version.fallbackSuggestion",
  },
  out_of_memory: {
    labelKey: "crash.category.out_of_memory.label",
    fallbackSuggestionKey: "crash.category.out_of_memory.fallbackSuggestion",
  },
  missing_dependency: {
    labelKey: "crash.category.missing_dependency.label",
    fallbackSuggestionKey: "crash.category.missing_dependency.fallbackSuggestion",
  },
  mod_conflict: {
    labelKey: "crash.category.mod_conflict.label",
    fallbackSuggestionKey: "crash.category.mod_conflict.fallbackSuggestion",
  },
  loader_mismatch: {
    labelKey: "crash.category.loader_mismatch.label",
    fallbackSuggestionKey: "crash.category.loader_mismatch.fallbackSuggestion",
  },
  graphics_driver: {
    labelKey: "crash.category.graphics_driver.label",
    fallbackSuggestionKey: "crash.category.graphics_driver.fallbackSuggestion",
  },
  opengl_error: {
    labelKey: "crash.category.opengl_error.label",
    fallbackSuggestionKey: "crash.category.opengl_error.fallbackSuggestion",
  },
  corrupted_config_or_world: {
    labelKey: "crash.category.corrupted_config_or_world.label",
    fallbackSuggestionKey: "crash.category.corrupted_config_or_world.fallbackSuggestion",
  },
};

/** 置信度文案与标签颜色映射。 */
export const CONFIDENCE_KEY_MAP: Record<
  RuleConfidence,
  { labelKey: string; tagType: "error" | "warning" | "default" }
> = {
  high: { labelKey: "crash.confidence.high", tagType: "error" },
  medium: { labelKey: "crash.confidence.medium", tagType: "warning" },
  low: { labelKey: "crash.confidence.low", tagType: "default" },
};

/** 提取参数的展示顺序与本地化标签键（跳过底层 class major 等冗余内部参数）。 */
export const PARAM_KEY_ORDER: readonly { key: string; i18nKey: string }[] = [
  { key: "required_java", i18nKey: "crash.params.required_java" },
  { key: "current_java", i18nKey: "crash.params.current_java" },
  { key: "dependency", i18nKey: "crash.params.dependency" },
  { key: "required_version", i18nKey: "crash.params.required_version" },
  { key: "actual_version", i18nKey: "crash.params.actual_version" },
  { key: "mod", i18nKey: "crash.params.mod" },
  { key: "mod_id", i18nKey: "crash.params.mod_id" },
  { key: "mod_a", i18nKey: "crash.params.mod_a" },
  { key: "mod_b", i18nKey: "crash.params.mod_b" },
  { key: "files", i18nKey: "crash.params.files" },
  { key: "mod_file", i18nKey: "crash.params.mod_file" },
  { key: "provider", i18nKey: "crash.params.provider" },
  { key: "max_heap", i18nKey: "crash.params.max_heap" },
  { key: "allocator", i18nKey: "crash.params.allocator" },
  { key: "bytes", i18nKey: "crash.params.bytes" },
  { key: "gpu_vendor", i18nKey: "crash.params.gpu_vendor" },
  { key: "driver_dll", i18nKey: "crash.params.driver_dll" },
  { key: "glfw_code", i18nKey: "crash.params.glfw_code" },
  { key: "reason", i18nKey: "crash.params.reason" },
  { key: "config_file", i18nKey: "crash.params.config_file" },
  { key: "config_type", i18nKey: "crash.params.config_type" },
  { key: "mixin_config", i18nKey: "crash.params.mixin_config" },
  { key: "mixin", i18nKey: "crash.params.mixin" },
  { key: "missing_class", i18nKey: "crash.params.missing_class" },
  { key: "class", i18nKey: "crash.params.class" },
];

const HIDDEN_PARAMS = new Set([
  "required_class_major",
  "max_supported_class_major",
  "mod_a_id",
  "mod_b_id",
  "offset",
]);

export interface FormattedDiagnosis {
  ruleId: string;
  title: string;
  suggestion: string;
  categoryLabel: string;
  confidenceLabel: string;
  confidenceType: "error" | "warning" | "default";
  paramChips: string[];
  matchedLine: string | null;
}

function formatGpuVendor(vendor: string): string {
  const lower = vendor.toLowerCase();
  if (lower === "amd") return "AMD";
  if (lower === "nvidia") return "NVIDIA";
  if (lower === "intel") return "Intel";
  return vendor;
}

/** 把提取参数表格式化为人类可读的标签数组；可选捕获组缺失时自动跳过，不会残留占位符。 */
export function formatParamChips(
  params: Record<string, string | undefined>,
  t: TranslateFn,
): string[] {
  const chips: string[] = [];
  const used = new Set<string>();

  for (const { key, i18nKey } of PARAM_KEY_ORDER) {
    const raw = params[key]?.trim();
    if (!raw) continue;
    // 若已提取可读名称 `mod`，且与 `mod_id` 相同，则避免重复展示两个近似标签。
    if (key === "mod_id" && params.mod?.trim() && params.mod.trim() === raw) {
      used.add(key);
      continue;
    }
    const value = key === "gpu_vendor" ? formatGpuVendor(raw) : raw;
    chips.push(t(i18nKey, { value }));
    used.add(key);
  }

  for (const [key, raw] of Object.entries(params)) {
    const clean = raw?.trim();
    if (!clean || used.has(key) || HIDDEN_PARAMS.has(key)) continue;
    chips.push(`${key}: ${clean}`);
  }
  return chips;
}

/** 将单条后端 `CrashDiagnosis` 转为本地化展示对象；未知自定义规则回退到分类标签与分类通用建议。 */
export function formatDiagnosis(diagnosis: CrashDiagnosis, t: TranslateFn): FormattedDiagnosis {
  const cat = CATEGORY_KEY_MAP[diagnosis.category];
  const categoryLabel = t(cat.labelKey);
  const ruleEntry = RULE_I18N_MAP[diagnosis.rule_id];
  const title = ruleEntry ? t(ruleEntry.titleKey) : `${categoryLabel} (${diagnosis.rule_id})`;
  const suggestion = ruleEntry ? t(ruleEntry.suggestionKey) : t(cat.fallbackSuggestionKey);
  const conf = CONFIDENCE_KEY_MAP[diagnosis.confidence];

  return {
    ruleId: diagnosis.rule_id,
    title,
    suggestion,
    categoryLabel,
    confidenceLabel: t(conf.labelKey),
    confidenceType: conf.tagType,
    paramChips: formatParamChips(diagnosis.params, t),
    matchedLine: diagnosis.matched_line?.trim() || null,
  };
}

/** 组装环境摘要标签（Minecraft 版本、Java 版本、操作系统、崩溃报告文件名、涉及模组数）。 */
export function formatSummaryChips(
  summary: CrashSummary,
  crashReportFile: string | null,
  t: TranslateFn,
): string[] {
  const chips: string[] = [];
  if (summary.minecraft_version) {
    chips.push(t("crash.panel.minecraft", { version: summary.minecraft_version }));
  }
  if (summary.java_version) {
    chips.push(t("crash.panel.java", { version: summary.java_version }));
  }
  if (summary.operating_system) {
    chips.push(t("crash.panel.os", { os: summary.operating_system }));
  }
  if (crashReportFile) {
    chips.push(t("crash.panel.reportFile", { file: crashReportFile }));
  }
  if (summary.mods.length > 0) {
    chips.push(t("crash.panel.modCount", { count: summary.mods.length }));
  }
  return chips;
}
