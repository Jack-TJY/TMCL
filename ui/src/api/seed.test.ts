import { beforeEach, describe, expect, it, vi } from "vitest";
import type { SeedMapQueryArgs } from "./seed";
import type { SeedMapResult } from "../bindings/SeedMapResult";
const call = vi.hoisted(() => vi.fn());
vi.mock("@tauri-apps/api/core", () => ({
  invoke: call,
  Channel: class {
    onmessage?: (m: SeedMapResult) => void;
  },
}));
import { querySeedMap, seedListSaves, seedVersions } from "./seed";

describe("seed_list_saves", () => {
  it("requests the instance by ID and preserves exact seeds and unknown versions", async () => {
    const saves = [
      { dir: "old", name: "Old world", seed: "-9223372036854775808", version: null },
      { dir: "new", name: "New world", seed: "9223372036854775807", version: "26.3" },
    ];
    call.mockResolvedValueOnce(saves);
    await expect(seedListSaves("test-instance")).resolves.toEqual(saves);
    expect(call).toHaveBeenCalledWith("seed_list_saves", { args: { instance: "test-instance" } });
  });
});

describe("seed_map_query", () => {
  it("returns the backend version capability list", async () => {
    call.mockResolvedValueOnce([{ version: "26.3", label: "26.3", structures: [] }]);
    await expect(seedVersions()).resolves.toEqual([
      { version: "26.3", label: "26.3", structures: [] },
    ]);
    expect(call).toHaveBeenCalledWith("seed_versions", undefined);
  });

  beforeEach(() => {
    call.mockReset();
  });
  it("keeps precise seed text and routes early replies only to their request", async () => {
    const tile = { x: -1, z: 0, zoom: 0 };
    const a: SeedMapQueryArgs = {
      version: "26.3",
      seed: "9223372036854775807",
      query: { type: "tiles", tiles: [tile] },
    };
    const result: SeedMapResult = { type: "tile", tile, png: [137, 80, 78, 71] };
    call.mockImplementation((_cmd, { results }) => {
      results.onmessage(result);
      return Promise.resolve({ task_id: "t" });
    });
    const first = vi.fn();
    const second = vi.fn();
    await expect(querySeedMap(a, first)).resolves.toEqual({ task_id: "t" });
    await querySeedMap(a, second);
    const [, payload] = call.mock.calls[1];
    expect(payload.args).toEqual({ dimension: "overworld", ...a });
    expect(payload.results).toBeTypeOf("object");
    expect(call.mock.calls[0][1].results).not.toBe(call.mock.calls[1][1].results);
    expect(first).toHaveBeenCalledExactlyOnceWith(result);
    expect(second).toHaveBeenCalledExactlyOnceWith(result);
  });
});
