import { beforeEach, describe, expect, it, vi } from "vitest";
import type { SeedMapQueryArgs } from "./seed";
import type { SeedMapResult } from "../bindings/SeedMapResult";
import type { SeedSavedTileResult } from "../bindings/SeedSavedTileResult";
const call = vi.hoisted(() => vi.fn());
vi.mock("@tauri-apps/api/core", () => ({
  invoke: call,
  Channel: class {
    onmessage?: (m: unknown) => void;
  },
}));
import {
  querySavedSeedMap,
  querySeedMap,
  seedListSaves,
  seedSavedBounds,
  seedVersions,
} from "./seed";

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

describe("saved world map commands", () => {
  beforeEach(() => {
    call.mockReset();
  });

  it("queries saved dimension bounds with default overworld dimension", async () => {
    const bounds = {
      chunk_bounds: { min_x: -2, min_z: 1, max_x: 3, max_z: 4 },
      allocated_chunks: 12,
      region_files: 2,
    };
    call.mockResolvedValueOnce(bounds);
    await expect(seedSavedBounds({ instance: "inst-1", world: "WorldA" })).resolves.toEqual(bounds);
    expect(call).toHaveBeenCalledWith("seed_saved_bounds", {
      args: { instance: "inst-1", world: "WorldA", dimension: "overworld" },
    });
  });

  it("streams saved surface RGBA tiles over an isolated channel", async () => {
    const tile = { x: 0, z: 0, zoom: 0 };
    const msg: SeedSavedTileResult = { tile, png: [137, 80, 78, 71], generated_pixels: 256 };
    call.mockImplementation((_cmd, { results }) => {
      results.onmessage(msg);
      return Promise.resolve({ task_id: "saved-t1" });
    });
    const onTile = vi.fn();
    await expect(
      querySavedSeedMap(
        { instance: "inst-1", world: "WorldA", dimension: "the_nether", tiles: [tile] },
        onTile,
      ),
    ).resolves.toEqual({ task_id: "saved-t1" });
    expect(call).toHaveBeenCalledWith("seed_saved_map", {
      args: {
        instance: "inst-1",
        world: "WorldA",
        dimension: "the_nether",
        tiles: [tile],
      },
      results: expect.any(Object),
    });
    expect(onTile).toHaveBeenCalledExactlyOnceWith(msg);
  });
});
