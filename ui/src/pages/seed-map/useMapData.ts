import {
  computed,
  onScopeDispose,
  ref,
  shallowReactive,
  watch,
  type Ref,
  type ComputedRef,
} from "vue";
import { toAppError } from "../../api/invoke";
import type { AppError } from "../../bindings/AppError";
import type { SeedDimension } from "../../bindings/SeedDimension";
import type { SeedStructureKind } from "../../bindings/SeedStructureKind";
import type { SeedTile } from "../../bindings/SeedTile";
import type { SeedVersionInfo } from "../../bindings/SeedVersionInfo";
import { useStructures } from "./useStructures";
import { runQuery } from "./request";
import { tileKey, type View } from "./viewport";
export const layerKinds: SeedStructureKind[] = [
  "village",
  "stronghold",
  "desert_pyramid",
  "jungle_pyramid",
  "ocean_monument",
  "mansion",
  "igloo",
  "swamp_hut",
  "pillager_outpost",
  "shipwreck",
  "ancient_city",
  "trail_ruins",
  "trial_chambers",
  "buried_treasure",
  "abandoned_camp",
  "fortress",
  "bastion",
  "mineshaft",
  "ocean_ruin",
  "ruined_portal",
  "ruined_portal_nether",
  "end_city",
];
export type World = { version: string; seed: string; dimension?: SeedDimension };

/** Layers the backend reports as predictable for this version and dimension. */
export function availableLayers(
  capabilities: SeedVersionInfo[],
  version: string,
  dimension: SeedDimension = "overworld",
): SeedStructureKind[] {
  const capability = capabilities.find((candidate) => candidate.version === version);
  const group = capability?.structures.find((candidate) => candidate.dimension === dimension);
  return group ? group.kinds : [];
}
/** Keep decoded image URLs only for visible tiles. Revisits use the backend disk cache. */
const MAX_CACHED_TILES = 512;

/** Keep decoded image URLs for visible tiles and recently visited zoom levels. */
export function useMapData(
  world: Ref<World>,
  tiles: ComputedRef<SeedTile[]>,
  layers: Ref<SeedStructureKind[]>,
  view: Ref<View>,
) {
  const urls = shallowReactive(new Map<string, string>());
  const tileError = ref<AppError | null>(null),
    retry = ref(0),
    loadingTiles = ref(false);
  const placeholders = ref<{ tile: SeedTile; url: string }[]>([]);
  const structure = useStructures(world, view, layers, retry);
  const tileSet = computed(() => tiles.value.map(tileKey).join(";"));
  let visibleKeys = new Set<string>();
  let lastTiles: SeedTile[] = [];
  const revoke = (key: string) => {
    const url = urls.get(key);
    if (url) {
      urls.delete(key);
      URL.revokeObjectURL(url);
    }
  };
  const clearAll = () => {
    for (const key of [...urls.keys()]) revoke(key);
    placeholders.value = [];
    lastTiles = [];
  };
  // Keep decoded tiles across zoom levels (bounded), so returning to a level is
  // instant; only a world change drops the cache.
  const trim = () => {
    for (const key of [...urls.keys()]) {
      if (urls.size <= MAX_CACHED_TILES) return;
      if (!visibleKeys.has(key)) revoke(key);
    }
  };
  watch(
    [world, tileSet, retry],
    ([w], [previous], cleanup) => {
      const list = tiles.value;
      if (w !== previous) clearAll();
      visibleKeys = new Set(list.map(tileKey));
      const missing = list.filter((t) => !urls.has(tileKey(t)));
      const listZoom = list[0]?.zoom;
      const stale =
        listZoom === undefined
          ? []
          : lastTiles.filter((t) => t.zoom !== listZoom && urls.has(tileKey(t)));
      placeholders.value = missing.length
        ? stale.map((tile) => ({ tile, url: urls.get(tileKey(tile))! }))
        : [];
      tileError.value = null;
      loadingTiles.value = missing.length > 0;
      const expected = new Set(list.map(tileKey));
      lastTiles = list;
      const ctrl = new AbortController();
      const timer = setTimeout(() => {
        void (async () => {
          for (let i = 0; i < missing.length && !ctrl.signal.aborted; i += 16) {
            await runQuery(
              { ...w, query: { type: "tiles", tiles: missing.slice(i, i + 16) } },
              ctrl.signal,
              (msg) => {
                if (msg.type !== "tile") throw new Error("Unexpected tile response");
                const key = tileKey(msg.tile);
                if (!urls.has(key))
                  urls.set(
                    key,
                    URL.createObjectURL(
                      new Blob([Uint8Array.from(msg.png)], { type: "image/png" }),
                    ),
                  );
                trim();
              },
            );
          }
        })()
          .catch((e) => {
            if (!ctrl.signal.aborted) tileError.value = toAppError(e);
          })
          .finally(() => {
            if (ctrl.signal.aborted) return;
            loadingTiles.value = false;
            // Only drop the coarse placeholder once the new level is complete.
            if ([...expected].every((key) => urls.has(key))) placeholders.value = [];
          });
      }, 90);
      cleanup(() => {
        clearTimeout(timer);
        ctrl.abort();
      });
    },
    { immediate: true, flush: "sync" },
  );
  onScopeDispose(clearAll);
  return {
    urls,
    placeholders,
    markers: structure.pins,
    partial: structure.partial,
    error: computed(() => tileError.value ?? structure.error.value),
    busy: computed(() => loadingTiles.value || structure.loading.value),
    retry: () => retry.value++,
  };
}
