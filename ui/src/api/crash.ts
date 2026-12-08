// `crash_*` 命令封装（PLAN.md M3-03）。
import type { CrashAnalysis } from "../bindings/CrashAnalysis";
import type { CrashAnalyzeArgs } from "../bindings/CrashAnalyzeArgs";
import { invoke } from "./invoke";

/** 分析实例最新的崩溃报告、`latest.log` 与可选的会话控制台日志。 */
export function crashAnalyze(args: CrashAnalyzeArgs): Promise<CrashAnalysis> {
  return invoke<CrashAnalysis>("crash_analyze", { args });
}
