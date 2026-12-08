import {
  computed,
  onScopeDispose,
  ref,
  shallowReactive,
  watch,
  type ComputedRef,
  type Ref,
} from "vue";
import { toAppError } from "../../api/invoke";
import { seedSavedBounds } from "../../api/seed";
import type { AppError } from "../../bindings/AppError";
import type { SeedDimension } from "../../bindings/SeedDimension";
import type { SeedSavedBounds } from "../../bindings/SeedSavedBounds";
import type { SeedTile } from "../../bindings/SeedTile";
import { runSavedQuery } from "./request";
import { tileKey } from "./viewport";

export interface SavedWorldTarget {
  instance: string;
  world: string;
  dimension: SeedDimension;
}

const MAX_CACHED_TILES = 256;

/** Manage read-only 2D saved-world tiles and dimension bounds; `refresh()` drops
 * every in-memory tile URL so newly saved in-game builds/demolitions reload immediately. */
export function useSavedMapData(
  target: Ref<SavedWorldTarget | null>,
  tiles: ComputedRef<SeedTile[]>,
) {
  const urls = shallowReactive(new Map<string, string>());
  const placeholders = ref<{ tile: SeedTile; url: string }[]>([]);
  const bounds = ref<SeedSavedBounds | null>(null);
  const error = ref<AppError | null>(null);
  const loadingTiles = ref(false);
  const loadingBounds = ref(false);
  const revision = ref(0);

  const tileSet = computed(() => tiles.value.map(tileKey).join(";"));
  let visibleKeys = new Set<string>();
  let lastTiles: SeedTile[] = [];
  let boundsReq = 0;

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

  const trim = () => {
    for (const key of [...urls.keys()]) {
      if (urls.size <= MAX_CACHED_TILES) return;
      if (!visibleKeys.has(key)) revoke(key);
    }
  };

  async function loadBounds(current: SavedWorldTarget | null): Promise<SeedSavedBounds | null> {
    const req = ++boundsReq;
    if (!current) {
      bounds.value = null;
      loadingBounds.value = false;
      return null;
    }
    loadingBounds.value = true;
    try {
      const res = await seedSavedBounds(current);
      if (req === boundsReq) bounds.value = res;
      return req === boundsReq ? res : null;
    } catch (cause) {
      if (req === boundsReq) error.value = toAppError(cause);
      return null;
    } finally {
      if (req === boundsReq) loadingBounds.value = false;
    }
  }

  watch(
    [target, revision],
    ([t]) => {
      clearAll();
      void loadBounds(t);
    },
    { immediate: true },
  );

  watch(
    [target, tileSet, revision],
    ([t], [prevT, , prevRev], cleanup) => {
      if (!t) {
        clearAll();
        loadingTiles.value = false;
        error.value = null;
        return;
      }
      if (t !== prevT || revision.value !== prevRev) {
        clearAll();
      }
      const list = tiles.value;
      visibleKeys = new Set(list.map(tileKey));
      const missing = list.filter((tile) => !urls.has(tileKey(tile)));
      const listZoom = list[0]?.zoom;
      const stale =
        listZoom === undefined
          ? []
          : lastTiles.filter((tile) => tile.zoom !== listZoom && urls.has(tileKey(tile)));
      placeholders.value = missing.length
        ? stale.map((tile) => ({ tile, url: urls.get(tileKey(tile))! }))
        : [];
      error.value = null;
      loadingTiles.value = missing.length > 0;
      const expected = new Set(list.map(tileKey));
      lastTiles = list;

      if (!missing.length) return;

      const ctrl = new AbortController();
      const timer = setTimeout(() => {
        void (async () => {
          for (let i = 0; i < missing.length && !ctrl.signal.aborted; i += 16) {
            await runSavedQuery(
              {
                instance: t.instance,
                world: t.world,
                dimension: t.dimension,
                tiles: missing.slice(i, i + 16),
              },
              ctrl.signal,
              (msg) => {
                const key = tileKey(msg.tile);
                if (!urls.has(key)) {
                  urls.set(
                    key,
                    URL.createObjectURL(
                      new Blob([Uint8Array.from(msg.png)], { type: "image/png" }),
                    ),
                  );
                }
                trim();
              },
            );
          }
        })()
          .catch((cause) => {
            if (!ctrl.signal.aborted) error.value = toAppError(cause);
          })
          .finally(() => {
            if (ctrl.signal.aborted) return;
            loadingTiles.value = false;
            if ([...expected].every((key) => urls.has(key))) placeholders.value = [];
          });
      }, 60);

      cleanup(() => {
        clearTimeout(timer);
        ctrl.abort();
      });
    },
    { immediate: true, flush: "sync" },
  );

  onScopeDispose(() => {
    ++boundsReq;
    clearAll();
  });

  function refresh() {
    revision.value++;
  }

  return {
    urls,
    placeholders,
    bounds,
    error,
    busy: computed(() => loadingTiles.value || loadingBounds.value),
    refresh,
    reloadBounds: () => loadBounds(target.value),
  };
}
