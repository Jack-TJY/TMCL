# modules/crash

`tmcl-crash`：Minecraft Java 版崩溃报告（`crash-reports/`）与运行日志（`logs/latest.log`）分析模块（PLAN.md M3-03）。

- 功能模块 crate，仅依赖 `core/*`（`tmcl-common`），不依赖 `tauri` 或其他 `modules/*`。
- `rules/`：按问题域拆分的内置 JSON 规则库，支持社区贡献与外部规则扩展。
- 分析输出仅包含机器可读的规则 ID、分类、置信度、结构化插值参数与已脱敏的关键日志行，界面文案由前端 i18n 渲染。
