import { beforeEach, describe, expect, it, vi } from "vitest";

const tauriInvoke = vi.hoisted(() => vi.fn());
vi.mock("@tauri-apps/api/core", () => ({ invoke: tauriInvoke }));

import {
  appearanceExportTheme,
  appearanceImportBackground,
  appearanceImportTheme,
  appearanceReadBackground,
} from "./appearance";

describe("appearance commands", () => {
  beforeEach(() => {
    tauriInvoke.mockReset();
  });

  it("invokes background and theme preset commands", async () => {
    tauriInvoke.mockResolvedValueOnce({ image: "bg-1.png" });
    expect(await appearanceImportBackground("/a.png")).toEqual({ image: "bg-1.png" });
    expect(tauriInvoke).toHaveBeenLastCalledWith("appearance_import_background", {
      args: { path: "/a.png" },
    });

    const buf = new ArrayBuffer(4);
    tauriInvoke.mockResolvedValueOnce(buf);
    expect(await appearanceReadBackground("bg-1.png")).toBe(buf);
    expect(tauriInvoke).toHaveBeenLastCalledWith("appearance_read_background", {
      args: { image: "bg-1.png" },
    });

    tauriInvoke.mockResolvedValueOnce(null);
    await appearanceExportTheme({ dest: "/out.tmcltheme" });
    expect(tauriInvoke).toHaveBeenLastCalledWith("appearance_export_theme", {
      args: { dest: "/out.tmcltheme" },
    });

    tauriInvoke.mockResolvedValueOnce({ settings: { theme: "dark" }, layout_updated: true });
    const imported = await appearanceImportTheme({ path: "/in.tmcltheme" });
    expect(imported.layout_updated).toBe(true);
    expect(tauriInvoke).toHaveBeenLastCalledWith("appearance_import_theme", {
      args: { path: "/in.tmcltheme" },
    });
  });
});
