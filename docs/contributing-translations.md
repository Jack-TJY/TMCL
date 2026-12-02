# 贡献界面翻译指南（Contributing Translations）

本文说明如何为糖块启动器（The MineCraft Launcher，TMCL）新增或维护界面翻译（对应 [PLAN.md](PLAN.md) M0-07、M3-05）。

## 1. 目录结构与拆分规则

界面文案按语言（BCP 47 标签）与模块拆分在 `ui/src/locales/` 下，避免多人改同一文件产生冲突：

```text
ui/src/locales/
├─ index.ts                # 集中语言注册表（SUPPORTED_LOCALES、LOCALE_NAMES、FALLBACK_LOCALE）
├─ zh-CN/                  # 简体中文
│  ├─ common.json          # 通用文案（如 common.language.label）
│  ├─ errors.json          # 后端错误码文案（如 errors.COMMON_IO）
│  ├─ appearance.json      # 外观模块（如 appearance.preset.label）
│  ├─ widget-<id>.json     # 主页组件文案（每个组件独立文件）
│  └─ <模块>.json
└─ en-US/                  # 英文（模块文件集合与 key 结构须完全一致）
```

JSON 文件名（不含 `.json`）即翻译 key 的第一段。开发功能时只改所属模块的 `<模块>.json`，`common.json` 与 `errors.json` 只追加不重排（[AGENTS.md §5.2](../AGENTS.md)）。

## 2. 新增界面语言步骤

只需两步即可接入新语言，无需修改 `ui/src/i18n.ts` 或设置页代码：

1. **复制并翻译目录**：选用合法的 BCP 47 标签（仅含字母、数字与 `-`，≤ 35 字符，如 `ja-JP`、`zh-TW`），将 `ui/src/locales/en-US/` 完整复制为 `ui/src/locales/<lang>/` 并翻译全部 `.json`。
2. **登记到 `ui/src/locales/index.ts`**：在 `SUPPORTED_LOCALES` 中加入标签，并在 `LOCALE_NAMES` 中以**该语言自身书写**填写名称（如 `"ja-JP": "日本語"`）。

登记后 `loadLocaleMessages()` 会自动加载该语言全部模块，设置页下拉框自动显示该语言；首次启动时 `resolveLocale()` 先精确匹配系统语言，再按主语言子标签匹配，最后回退 `FALLBACK_LOCALE`（`en-US`）。

## 3. 插值占位符、`errors.json` 与命名规范

- **占位符一致**：同一 key 在所有语言中的 `{参数}` 名称集合必须完全一致（可调整语序，不得遗漏或翻译花括号内的标识符）。
- **错误码 `errors.json`**：后端只返回 `AppError { code, params, detail }`，前端以 `errors.<CODE>` 渲染。`errors.json` 的顶层 key 必须与 `ui/src/bindings/ErrorCode.ts`（[contracts/errors.md](contracts/errors.md)）一一对应；带可选参数的文案在参数为空时仍须通顺。
- **无冗余 key**：非 `errors.*` 的 key 必须在 `ui/src/` 源码中被引用。
- **产品名称与合规**（[AGENTS.md §15](../AGENTS.md)）：中文正式名「糖块启动器」，英文正式名「The MineCraft Launcher」，默认应用名与缩写为 `TMCL`；首次完整提及用“糖块启动器（The MineCraft Launcher，TMCL）”，后文可用 `TMCL`。关于页与说明须保留“非官方启动器，与 Mojang Studios、Microsoft 无关”及离线模式“仅限本地测试”的含义。

## 4. 本地验证

在仓库根目录运行 `pnpm i18n:check`（提交前建议运行 `pnpm format && pnpm check:ui`），脚本会自动校验：
1. `ui/src/locales/index.ts` 的 `SUPPORTED_LOCALES`、`LOCALE_NAMES` 与 `ui/src/locales/<lang>/` 目录一一对应；
2. 所有已登记语言的模块文件、key 集合与 `{参数}` 占位符集合一致；
3. `errors.json` 与 `ErrorCode.ts` 一一对应，且无未使用的前端 key。
