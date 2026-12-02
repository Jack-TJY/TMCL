// `appearance_*` 命令封装：自定义背景图片与外观方案（`.tmcltheme`）导入导出。
import type { AppearanceExportThemeArgs } from "../bindings/AppearanceExportThemeArgs";
import type { AppearanceImportThemeArgs } from "../bindings/AppearanceImportThemeArgs";
import type { AppearanceImported } from "../bindings/AppearanceImported";
import type { AppearanceThemeImported } from "../bindings/AppearanceThemeImported";
import { invoke } from "./invoke";

/** 背景图片支持的格式，供文件对话框筛选。 */
export const BACKGROUND_EXTENSIONS = ["png", "jpg", "jpeg", "webp"];

/** 把当前主题、外观设置与主页布局导出为 `.tmcltheme`（`dest` 为绝对路径）。 */
export function appearanceExportTheme(args: AppearanceExportThemeArgs): Promise<void> {
  return invoke<void>("appearance_export_theme", { args });
}

/** 把用户选中的图片复制到数据目录，返回写入 `appearance.background.image` 的文件名。 */
export function appearanceImportBackground(path: string): Promise<AppearanceImported> {
  return invoke<AppearanceImported>("appearance_import_background", { args: { path } });
}

/** 从 `.tmcltheme`（绝对路径）导入外观方案并写入配置与主页布局。 */
export function appearanceImportTheme(
  args: AppearanceImportThemeArgs,
): Promise<AppearanceThemeImported> {
  return invoke<AppearanceThemeImported>("appearance_import_theme", { args });
}

/** 读取背景图片内容。 */
export function appearanceReadBackground(image: string): Promise<ArrayBuffer> {
  return invoke<ArrayBuffer>("appearance_read_background", { args: { image } });
}
