import { describe, expect, it } from "vitest";
import type { CrashDiagnosis } from "../../bindings/CrashDiagnosis";
import { i18n } from "../../i18n";
import {
  CATEGORY_KEY_MAP,
  formatDiagnosis,
  formatParamChips,
  formatSummaryChips,
  RULE_I18N_MAP,
} from "./crashDiagnosis";

const BUILTIN_RULE_IDS = [
  "java.unsupported_class_version",
  "java.legacy_forge_appclassloader",
  "memory.native_allocation",
  "memory.heap_space",
  "memory.metaspace",
  "memory.direct_buffer",
  "dep.fabric_missing",
  "dep.forge_missing",
  "loader.language_provider_mismatch",
  "dep.fabric_api_class_missing",
  "conflict.duplicate_mods",
  "conflict.fabric_incompatible",
  "conflict.mixin_apply_failed",
  "graphics.driver_access_violation",
  "opengl.glfw_driver_unsupported",
  "opengl.glfw_context_unavailable",
  "config.corrupted_mod_config",
] as const;

const t = (key: string, params?: Record<string, unknown>) =>
  (i18n.global as unknown as { t: (k: string, p?: Record<string, unknown>) => string }).t(
    key,
    params,
  );

describe("crashDiagnosis formatting", () => {
  it("covers all 17 built-in crash rules in both locales without raw placeholders", () => {
    expect(Object.keys(RULE_I18N_MAP).sort()).toEqual([...BUILTIN_RULE_IDS].sort());
    expect(Object.keys(CATEGORY_KEY_MAP)).toHaveLength(8);

    for (const locale of ["zh-CN", "en-US"] as const) {
      i18n.global.locale.value = locale;
      for (const ruleId of BUILTIN_RULE_IDS) {
        const diag: CrashDiagnosis = {
          rule_id: ruleId,
          category: "java_version",
          confidence: "high",
          priority: 90,
          params: {},
          matched_line: "java.lang.Error: sample",
        };
        const formatted = formatDiagnosis(diag, t);
        expect(formatted.title).not.toContain("crash.rules.");
        expect(formatted.suggestion).not.toContain("crash.rules.");
        expect(formatted.title).not.toMatch(/\{[\w.]+\}/);
        expect(formatted.suggestion).not.toMatch(/\{[\w.]+\}/);
      }
    }
  });

  it("formats optional extracted params cleanly and skips missing or internal ones", () => {
    i18n.global.locale.value = "en-US";
    const chips = formatParamChips(
      {
        required_java: "21",
        required_class_major: "65",
        gpu_vendor: "nvidia",
        mod: "Sodium",
        mod_id: "Sodium",
        custom_hint: "abc",
      },
      t,
    );
    expect(chips).toEqual([
      "Required Java: Java 21",
      "Mod: Sodium",
      "GPU vendor: NVIDIA",
      "custom_hint: abc",
    ]);
  });

  it("falls back gracefully for custom or unknown rule IDs", () => {
    i18n.global.locale.value = "zh-CN";
    const formatted = formatDiagnosis(
      {
        rule_id: "community.custom_shader_crash",
        category: "opengl_error",
        confidence: "medium",
        priority: 70,
        params: { reason: "Shader compile error" },
        matched_line: null,
      },
      t,
    );
    expect(formatted.title).toBe("OpenGL 图形错误 (community.custom_shader_crash)");
    expect(formatted.suggestion).toContain("OpenGL");
    expect(formatted.confidenceType).toBe("warning");
    expect(formatted.paramChips).toEqual(["详情：Shader compile error"]);
    expect(formatted.matchedLine).toBeNull();
  });

  it("formats environment summary chips", () => {
    i18n.global.locale.value = "en-US";
    const chips = formatSummaryChips(
      {
        time: null,
        description: null,
        minecraft_version: "1.20.1",
        operating_system: "Windows 11",
        java_version: "17.0.8",
        exception: null,
        mods: ["sodium: 0.5.8", "iris: 1.7.0"],
      },
      "crash-2026-11-01.txt",
      t,
    );
    expect(chips).toEqual([
      "Minecraft 1.20.1",
      "Java 17.0.8",
      "OS: Windows 11",
      "Report: crash-2026-11-01.txt",
      "2 mods listed",
    ]);
  });
});
