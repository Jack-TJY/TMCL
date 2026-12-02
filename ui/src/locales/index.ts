// 界面语言注册表（PLAN.md M3-05）：新增语言只需添加 `locales/<语言>/<模块>.json` 目录，
// 并在下方 `SUPPORTED_LOCALES` 与 `LOCALE_NAMES` 中登记。
import type { LocaleMessageValue } from "vue-i18n";

/** 支持的界面语言（BCP 47 标签）。 */
export const SUPPORTED_LOCALES = ["zh-CN", "en-US"] as const;
export type Locale = (typeof SUPPORTED_LOCALES)[number];

/** 语言选择器中显示的名称，始终用该语言自身书写，因此不进入翻译文件。 */
export const LOCALE_NAMES: Record<Locale, string> = {
  "zh-CN": "简体中文",
  "en-US": "English",
};

/** 系统语言不受支持时使用的回退语言。 */
export const FALLBACK_LOCALE: Locale = "en-US";

export type LocaleMessages = Record<string, LocaleMessageValue>;

/** 判断是否为支持的界面语言标签。 */
export function isLocale(value: unknown): value is Locale {
  return SUPPORTED_LOCALES.includes(value as Locale);
}

/** 把 `./<语言>/<模块>.json` 组装成 `{ <语言>: { <模块>: {...} } }`。 */
export function loadLocaleMessages(): Record<Locale, LocaleMessages> {
  const files = import.meta.glob<LocaleMessageValue>("./*/*.json", {
    eager: true,
    import: "default",
  });
  const messages = Object.fromEntries(SUPPORTED_LOCALES.map((l) => [l, {}])) as Record<
    Locale,
    LocaleMessages
  >;
  for (const [path, content] of Object.entries(files)) {
    const [, locale, module] = path.match(/^\.\/([^/]+)\/([^/]+)\.json$/) ?? [];
    if (isLocale(locale)) messages[locale][module] = content;
  }
  return messages;
}
