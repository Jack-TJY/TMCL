// 外观方案（`.tmcltheme`）前端辅助（PLAN.md M3-05）：默认文件名、扩展名补全与导入后状态同步。
import { THEME_EXTENSION } from "../api/dialog";
import type { AppearanceThemeImported } from "../bindings/AppearanceThemeImported";
import type { LauncherSettings } from "../bindings/LauncherSettings";

/** 生成导出的默认外观方案文件名，例如 `tmcl-theme-20261201-205000.tmcltheme`。 */
export function themeFileName(now = new Date()): string {
  const pad = (n: number) => String(n).padStart(2, "0");
  const date = `${now.getFullYear()}${pad(now.getMonth() + 1)}${pad(now.getDate())}`;
  const time = `${pad(now.getHours())}${pad(now.getMinutes())}${pad(now.getSeconds())}`;
  return `tmcl-theme-${date}-${time}.${THEME_EXTENSION}`;
}

/** 确保保存路径以 `.tmcltheme` 结尾。 */
export function withThemeExtension(path: string): string {
  const suffix = `.${THEME_EXTENSION}`;
  return path.toLowerCase().endsWith(suffix) ? path : `${path}${suffix}`;
}

/** 把后端已落盘的外观方案结果同步到设置与主页布局 store，使界面立即生效。 */
export async function applyImportedTheme(
  imported: AppearanceThemeImported,
  settingsStore: { settings: Pick<LauncherSettings, "theme" | "appearance"> },
  layoutStore: {
    editing: boolean;
    cancelEdit: () => void;
    load: () => Promise<unknown>;
  },
): Promise<void> {
  settingsStore.settings.theme = imported.settings.theme;
  settingsStore.settings.appearance = structuredClone(imported.settings.appearance);
  if (imported.layout_updated) {
    if (layoutStore.editing) layoutStore.cancelEdit();
    await layoutStore.load();
  }
}
