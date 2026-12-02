# 贡献主页组件指南（Contributing Home Widgets）

糖块启动器（The MineCraft Launcher，TMCL）首页由 12 列栅格组件组成。本文依据 [主页组件契约](contracts/widgets.md) 说明如何开发并登记新组件。

## 1. 目录结构与新建步骤

新建组件只需新增独立目录、补齐多语文案并在 `registry.ts` 加一行，无需修改首页代码：

- `ui/src/widgets/<id>/index.ts`：默认导出 `defineWidget(...)`，`<id>` 须匹配 `/^[a-z0-9-]{1,64}$/` 且与目录名一致（**发布后不得改名**，提交 scope 用 `widget-<id>`）。
- `ui/src/widgets/<id>/MyWidget.vue`：组件界面，由 `index.ts` 通过 `() => import("./MyWidget.vue")` **异步按需加载**。
- `ui/src/locales/<lang>/widget-<id>.json`：在 `ui/src/locales/index.ts` 已登记的每种语言下各建一份，key 前缀为 `widget-<id>.`。

## 2. `defineWidget`、尺寸与 `settingsSchema`

```ts
import { Pulse24Regular } from "@vicons/fluent";
import { defineWidget } from "../types";

export default defineWidget({
  id: "server-ping",
  titleKey: "widget-server-ping.title",
  descriptionKey: "widget-server-ping.description",
  icon: Pulse24Regular, // @vicons/fluent 24Regular 图标
  defaultSize: { w: 4, h: 3 },
  minSize: { w: 3, h: 2 },
  maxSize: { w: 8, h: 6 }, // 可省略（默认宽上限 12、高不限）
  settingsSchema: [
    { key: "showLatency", type: "boolean", labelKey: "widget-server-ping.settings.showLatency", default: true },
  ],
  component: () => import("./ServerPing.vue"),
});
```

- **尺寸约束**：12 列栅格，须满足 `1 ≤ minSize ≤ defaultSize ≤ maxSize` 且 `w ≤ 12`。最小窗口 `960×600` 下每列约 `60 px`，`minSize` 下内容不得横向溢出（单行文字加 `min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap;`，列表可纵向滚动，可按 `props.size` 切换紧凑态）。
- **设置项 `settingsSchema`**：外框自动渲染设置面板，并在传入 `props.settings` 前补齐默认值、丢弃未知字段与裁剪越界数值。支持四种 `type`：
  - `boolean`（`default: boolean`）
  - `number`（`default, min, max, step?`）
  - `select`（`default: string, options: { value, labelKey }[]`）
  - `instance`（`default: null`，值为实例 ID 或 `null` 表示最近游玩实例）

## 3. 分层红线与透明主题约定

- **Props**：组件通过 `defineProps<WidgetProps>()` 接收 `{ uid, settings, size, editing }`。同一组件可添加多个实例（按 `uid` 区分，勿用模块级可变单例）；`editing` 为 `true` 时外框已加 `inert` 与拖拽遮罩。
- **数据来源红线**：**严禁**直接调用 `fetch`、文件系统或 `@tauri-apps/*`，也不可自行修改布局或设置；数据只能经 `ui/src/api/*` 封装或已有 Pinia Store（如 `stores/tasks.ts`、`components/game-log/sessions.ts`）获取，错误通过 `formatError(toAppError(err))` 展示。
- **外观与透明主题**：`WidgetFrame.vue` 已提供 `.tmcl-card` 外框（`8 px` 圆角、`var(--tmcl-card)` 底色与 `1px solid var(--tmcl-stroke)` 描边），自动适配窗口材质与毛玻璃卡片透明度。组件内部**切勿写死不透明底色**，文字与交互色统一使用 `--tmcl-text`、`--tmcl-text-secondary`、`--tmcl-accent`、`--tmcl-subtle`、`--tmcl-subtle-pressed`。

## 4. 注册与测试验证

1. 在 `ui/src/widgets/registry.ts` 的 import 段与 `WIDGETS` 数组中**按组件 `id` 字母序各加一行**（保留 `// prettier-ignore`）。
2. 将纯逻辑抽离到 `ui/src/widgets/<id>/*.test.ts` 编写单元测试；`ui/src/widgets/registry.test.ts` 会自动校验字母排序、ID 唯一性及所有已登记语言的 `widget-<id>.*` 文案完整性。
3. 运行 `pnpm format && pnpm check:ui` 确认格式、Lint、类型检查、`i18n:check` 与 Vitest 测试全部通过。
