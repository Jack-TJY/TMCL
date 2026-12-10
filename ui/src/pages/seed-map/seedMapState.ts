import { ref, shallowRef } from "vue";
import type { InstanceSummary } from "../../bindings/InstanceSummary";
import type { SeedDimension } from "../../bindings/SeedDimension";
import type { SeedSavedWorld } from "../../bindings/SeedSavedWorld";
import type { SeedStructureKind } from "../../bindings/SeedStructureKind";
import type { SeedVersionInfo } from "../../bindings/SeedVersionInfo";
import type { World } from "./useMapData";
import type { View } from "./viewport";

export interface ActiveSavedWorld {
  instance: string;
  instanceName: string;
  world: SeedSavedWorld;
}

const DEFAULT_VERSION = "26.3";
const DEFAULT_SEED = "0";
const DEFAULT_DIMENSION: SeedDimension = "overworld";
const DEFAULT_LAYERS: SeedStructureKind[] = ["village"];

const capabilities = ref<SeedVersionInfo[]>([]);
const capabilitiesLoaded = ref(false);
const mode = ref<"predicted" | "saved">("predicted");
const activeSave = ref<ActiveSavedWorld | null>(null);
const seed = ref(DEFAULT_SEED);
const version = ref(DEFAULT_VERSION);
const dimension = ref<SeedDimension>(DEFAULT_DIMENSION);
const world = shallowRef<World>({
  version: DEFAULT_VERSION,
  seed: DEFAULT_SEED,
  dimension: DEFAULT_DIMENSION,
});
const v = ref<View>({ x: 0, z: 0, zoom: 1, w: 0, h: 0 });
const layers = ref<SeedStructureKind[]>([...DEFAULT_LAYERS]);
const needsVersion = ref(false);
const pendingAutoCenter = ref(false);
const jumpX = ref("0");
const jumpZ = ref("0");

const pickerInstances = ref<InstanceSummary[]>([]);
const pickerInstance = ref("");
const pickerSaves = ref<SeedSavedWorld[]>([]);
const pickerDirectory = ref("");
const pickerLoaded = ref(false);

/** Session-scoped Seed Map & Save Picker state so switching routes preserves user context. */
export function useSeedMapState() {
  return {
    capabilities,
    capabilitiesLoaded,
    mode,
    activeSave,
    seed,
    version,
    dimension,
    world,
    v,
    layers,
    needsVersion,
    pendingAutoCenter,
    jumpX,
    jumpZ,
    pickerInstances,
    pickerInstance,
    pickerSaves,
    pickerDirectory,
    pickerLoaded,
  };
}

/** Reset session state to initial defaults (for unit tests). */
export function resetSeedMapState() {
  capabilities.value = [];
  capabilitiesLoaded.value = false;
  mode.value = "predicted";
  activeSave.value = null;
  seed.value = DEFAULT_SEED;
  version.value = DEFAULT_VERSION;
  dimension.value = DEFAULT_DIMENSION;
  world.value = {
    version: DEFAULT_VERSION,
    seed: DEFAULT_SEED,
    dimension: DEFAULT_DIMENSION,
  };
  v.value = { x: 0, z: 0, zoom: 1, w: 0, h: 0 };
  layers.value = [...DEFAULT_LAYERS];
  needsVersion.value = false;
  pendingAutoCenter.value = false;
  jumpX.value = "0";
  jumpZ.value = "0";
  pickerInstances.value = [];
  pickerInstance.value = "";
  pickerSaves.value = [];
  pickerDirectory.value = "";
  pickerLoaded.value = false;
}
