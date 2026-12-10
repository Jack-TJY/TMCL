import { computed, effectScope, ref } from "vue";
import { describe, expect, it, vi } from "vitest";
import type { SeedSavedMapQueryArgs } from "../../api/seed";
import type { SeedSavedTileResult } from "../../bindings/SeedSavedTileResult";

const boundsMock = vi.hoisted(() => vi.fn());
const savedQueryMock = vi.hoisted(() => vi.fn());

vi.mock("../../api/seed", () => ({
  seedSavedBounds: boundsMock,
}));
vi.mock("./request", () => ({
  runSavedQuery: savedQueryMock,
}));

import { useSavedMapData, type SavedWorldTarget } from "./useSavedMapData";

describe("useSavedMapData", () => {
  it("stays idle when inactive, streams tiles when active, and drops cached URLs on refresh", async () => {
    vi.useFakeTimers();
    const scope = effectScope();
    let seq = 0;
    const create = vi.spyOn(URL, "createObjectURL").mockImplementation(() => `blob:saved-${++seq}`);
    const revoke = vi.spyOn(URL, "revokeObjectURL").mockImplementation(() => {});
    try {
      boundsMock.mockResolvedValue({
        chunk_bounds: { min_x: 0, min_z: 0, max_x: 1, max_z: 1 },
        allocated_chunks: 4,
        region_files: 1,
      });
      savedQueryMock.mockImplementation(
        async (
          args: SeedSavedMapQueryArgs,
          _signal: AbortSignal,
          apply: (m: SeedSavedTileResult) => void,
        ) => {
          for (const tile of args.tiles) {
            apply({ tile, png: [137, 80, 78, 71], generated_pixels: 256 });
          }
        },
      );

      const target = ref<SavedWorldTarget | null>(null);
      const tiles = computed(() => [{ x: 0, z: 0, zoom: 0 }]);
      const state = scope.run(() => useSavedMapData(target, tiles))!;

      await vi.runAllTimersAsync();
      expect(boundsMock).not.toHaveBeenCalled();
      expect(savedQueryMock).not.toHaveBeenCalled();
      expect(state.urls.size).toBe(0);

      target.value = { instance: "inst-1", world: "MySave", dimension: "overworld" };
      await vi.runAllTimersAsync();
      expect(boundsMock).toHaveBeenCalledTimes(1);
      expect(savedQueryMock).toHaveBeenCalledTimes(1);
      expect(state.bounds.value?.allocated_chunks).toBe(4);
      expect(state.urls.get("0/0/0")).toBe("blob:saved-1");

      // Refreshing after building/demolishing in-game must revoke stale URL and re-read disk!
      state.refresh();
      await vi.runAllTimersAsync();
      expect(revoke).toHaveBeenCalledWith("blob:saved-1");
      expect(boundsMock).toHaveBeenCalledTimes(2);
      expect(savedQueryMock).toHaveBeenCalledTimes(2);
      expect(state.urls.get("0/0/0")).toBe("blob:saved-2");
    } finally {
      scope.stop();
      create.mockRestore();
      revoke.mockRestore();
      vi.restoreAllMocks();
      vi.useRealTimers();
    }
  });
});
