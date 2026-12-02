import { beforeEach, describe, expect, it, vi } from "vitest";

const path = vi.hoisted(() => ({
  downloadDir: vi.fn(),
  documentDir: vi.fn(),
  homeDir: vi.fn(),
  join: vi.fn(async (...parts: string[]) => parts.join("/")),
}));
const dialog = vi.hoisted(() => ({ open: vi.fn(), save: vi.fn() }));
vi.mock("@tauri-apps/api/path", () => path);
vi.mock("@tauri-apps/plugin-dialog", () => dialog);

import { inUserDir, pickThemeFile, pickThemeSavePath, THEME_EXTENSION } from "./dialog";

describe("inUserDir", () => {
  beforeEach(() => {
    path.downloadDir.mockReset();
    path.documentDir.mockReset();
    path.homeDir.mockReset();
  });

  it("prefers the Downloads directory", async () => {
    path.downloadDir.mockResolvedValue("C:/Users/me/Downloads");
    await expect(inUserDir("a.zip")).resolves.toBe("C:/Users/me/Downloads/a.zip");
  });

  it("falls back to Documents, then home", async () => {
    path.downloadDir.mockRejectedValue(new Error("unknown path"));
    path.documentDir.mockResolvedValue("/home/me/Documents");
    await expect(inUserDir("a.zip")).resolves.toBe("/home/me/Documents/a.zip");

    path.documentDir.mockRejectedValue(new Error("unknown path"));
    path.homeDir.mockResolvedValue("/home/me");
    await expect(inUserDir("a.zip")).resolves.toBe("/home/me/a.zip");
  });

  it("returns the bare file name when no directory is known", async () => {
    for (const dir of [path.downloadDir, path.documentDir, path.homeDir]) {
      dir.mockRejectedValue(new Error("unknown path"));
    }
    await expect(inUserDir("a.zip")).resolves.toBe("a.zip");
  });
});

describe("theme file dialogs", () => {
  beforeEach(() => {
    dialog.open.mockReset();
    dialog.save.mockReset();
    path.downloadDir.mockResolvedValue("C:/Users/me/Downloads");
  });

  it("opens and saves .tmcltheme files with filter", async () => {
    dialog.open.mockResolvedValueOnce("C:/themes/cool.tmcltheme");
    await expect(pickThemeFile("Theme")).resolves.toBe("C:/themes/cool.tmcltheme");
    expect(dialog.open).toHaveBeenCalledWith({
      multiple: false,
      directory: false,
      filters: [{ name: "Theme", extensions: [THEME_EXTENSION] }],
    });

    dialog.save.mockResolvedValueOnce("C:/Users/me/Downloads/out.tmcltheme");
    await expect(pickThemeSavePath("Theme", "out.tmcltheme")).resolves.toBe(
      "C:/Users/me/Downloads/out.tmcltheme",
    );
    expect(dialog.save).toHaveBeenCalledWith({
      filters: [{ name: "Theme", extensions: [THEME_EXTENSION] }],
      defaultPath: "C:/Users/me/Downloads/out.tmcltheme",
    });
  });
});
