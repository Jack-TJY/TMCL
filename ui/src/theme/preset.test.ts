import { describe, expect, it, vi } from "vitest";
import type { AppearanceThemeImported } from "../bindings/AppearanceThemeImported";
import { DEFAULT_BACKGROUND } from "./background";
import { applyImportedTheme, themeFileName, withThemeExtension } from "./preset";

const sampleImported = (layout_updated: boolean): AppearanceThemeImported => ({
  layout_updated,
  settings: {
    theme: "dark",
    appearance: {
      accent: "#0078D4",
      window_material: false,
      material: "mica",
      material_opacity: 20,
      background: { ...DEFAULT_BACKGROUND, kind: "color", color: "#112233", blur: 10 },
    },
    memory: { min_mb: 1024, max_mb: 4096 },
    download: { max_concurrency: 16, source: "auto" },
    p2p: { use_default_nodes: true, custom_nodes: [] },
  },
});

describe("theme preset helpers", () => {
  it("formats default file name and ensures .tmcltheme extension", () => {
    expect(themeFileName(new Date(2026, 11, 1, 8, 5, 9))).toBe(
      "tmcl-theme-20261201-080509.tmcltheme",
    );
    expect(withThemeExtension("D:/themes/ocean")).toBe("D:/themes/ocean.tmcltheme");
    expect(withThemeExtension("D:/themes/ocean.TMCLTHEME")).toBe("D:/themes/ocean.TMCLTHEME");
  });

  it("applies imported theme and reloads layout only when updated", async () => {
    const settingsStore = {
      settings: {
        theme: "light" as const,
        appearance: { ...sampleImported(false).settings.appearance, accent: null },
      },
    };
    const layoutStore = { editing: true, cancelEdit: vi.fn(), load: vi.fn().mockResolvedValue(0) };

    await applyImportedTheme(sampleImported(false), settingsStore, layoutStore);
    expect(settingsStore.settings.theme).toBe("dark");
    expect(settingsStore.settings.appearance.accent).toBe("#0078D4");
    expect(layoutStore.load).not.toHaveBeenCalled();

    await applyImportedTheme(sampleImported(true), settingsStore, layoutStore);
    expect(layoutStore.cancelEdit).toHaveBeenCalledTimes(1);
    expect(layoutStore.load).toHaveBeenCalledTimes(1);
  });
});
