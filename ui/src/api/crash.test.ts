import { beforeEach, describe, expect, it, vi } from "vitest";

const tauriInvoke = vi.hoisted(() => vi.fn());
vi.mock("@tauri-apps/api/core", () => ({ invoke: tauriInvoke }));

import { crashAnalyze } from "./crash";

describe("crash commands", () => {
  beforeEach(() => {
    tauriInvoke.mockReset();
    tauriInvoke.mockResolvedValue({
      crash_report_file: "crash-2026-11-01_12.00.00-client.txt",
      summary: {
        time: "2026-11-01 12:00:00",
        description: "Out of memory",
        minecraft_version: "1.20.1",
        operating_system: "Windows 11",
        java_version: "17.0.8",
        exception: "java.lang.OutOfMemoryError: Java heap space",
        mods: [],
      },
      diagnoses: [],
    });
  });

  it("invokes crash_analyze with instance_id and optional session_log", async () => {
    const result = await crashAnalyze({
      instance_id: "inst-1",
      session_log: "java.lang.OutOfMemoryError: Java heap space",
    });
    expect(tauriInvoke).toHaveBeenLastCalledWith("crash_analyze", {
      args: {
        instance_id: "inst-1",
        session_log: "java.lang.OutOfMemoryError: Java heap space",
      },
    });
    expect(result.crash_report_file).toBe("crash-2026-11-01_12.00.00-client.txt");
  });
});
