<script setup lang="ts">
import { computed, onActivated, onBeforeUnmount, onMounted, ref, watch } from "vue";
import { useI18n } from "vue-i18n";
import { seedVersions } from "../../api/seed";
import type { SeedDimension } from "../../bindings/SeedDimension";
import type { SeedSavedWorld } from "../../bindings/SeedSavedWorld";
import type { SeedTile } from "../../bindings/SeedTile";
import { formatError } from "../../i18n";
import SeedSavePicker from "./SeedSavePicker.vue";
import { useSeedMapState } from "./seedMapState";
import StructureIcon from "./StructureIcon.vue";
import { availableLayers, layerKinds, useMapData } from "./useMapData";
import { useSavedMapData, type SavedWorldTarget } from "./useSavedMapData";
import type { Pin } from "./useStructures";
import {
  SAVED_MAX_ZOOM,
  SAVED_MIN_ZOOM,
  SIZE,
  blockAt,
  boundsCenter,
  clamp,
  jumpPoint,
  tileKey,
  tilesInView,
  zoomAt,
} from "./viewport";

defineOptions({ name: "SeedMapPage" });

const ALL_DIMENSIONS: SeedDimension[] = ["overworld", "the_nether", "the_end"];

const { t } = useI18n();
const {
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
} = useSeedMapState();
const map = ref<HTMLElement | null>(null);

const minZoom = computed(() => (mode.value === "saved" ? SAVED_MIN_ZOOM : 0));
const maxZoom = computed(() => (mode.value === "saved" ? SAVED_MAX_ZOOM : 12));

const available = computed(() => {
  const offered = availableLayers(capabilities.value, world.value.version, world.value.dimension);
  // Before the capability list arrives, keep the full icon set so the page is
  // usable (and SSR/test renders show a complete legend).
  if (offered.length || capabilities.value.length) return offered;
  return layerKinds;
});

const dimensions = computed<SeedDimension[]>(() => {
  if (mode.value === "saved") return ALL_DIMENSIONS;
  const capability = capabilities.value.find((candidate) => candidate.version === version.value);
  return capability ? capability.structures.map((group) => group.dimension) : ["overworld"];
});

function dimensionLabel(value: SeedDimension) {
  return t(
    value === "the_nether"
      ? "seedMap.dimensionNether"
      : value === "the_end"
        ? "seedMap.dimensionEnd"
        : "seedMap.dimensionOverworld",
  );
}

function switchDimension(next: SeedDimension) {
  dimension.value = next;
  // Switch the world identity first so stale query results are discarded.
  world.value = { version: version.value, seed: seed.value, dimension: next };
  layers.value = availableLayers(capabilities.value, version.value, next).slice(0, 1);
  cursor.value = null;
  if (mode.value === "saved") pendingAutoCenter.value = true;
}

function onVersionChange(event: Event) {
  applyVersion((event.target as HTMLSelectElement).value);
}

function setMode(next: "predicted" | "saved") {
  if (next === "saved" && !activeSave.value) return;
  if (mode.value === next) return;
  mode.value = next;
  const lo = next === "saved" ? SAVED_MIN_ZOOM : 0;
  const hi = next === "saved" ? SAVED_MAX_ZOOM : 12;
  if (v.value.zoom < lo || v.value.zoom > hi) {
    v.value = { ...v.value, zoom: Math.max(lo, Math.min(hi, v.value.zoom)) };
  }
  if (next === "predicted" && !dimensions.value.includes(dimension.value)) {
    switchDimension(dimensions.value[0] ?? "overworld");
  }
  cursor.value = null;
}

function selectSave(save: SeedSavedWorld, instanceId = "", instanceName = "") {
  seed.value = save.seed;
  invalid.value = "";
  const match = capabilities.value.find(
    (entry) => entry.version === save.version || entry.label === save.version,
  );
  needsVersion.value = !match;
  if (match) applyVersion(match.version);
  if (instanceId) {
    activeSave.value = { instance: instanceId, instanceName, world: save };
    pendingAutoCenter.value = true;
    mode.value = "saved";
    v.value = { ...v.value, zoom: 0 };
  }
}

function applyVersion(next: string) {
  needsVersion.value = false;
  version.value = next;
  if (mode.value === "predicted" && !dimensions.value.includes(dimension.value)) {
    dimension.value = dimensions.value[0] ?? "overworld";
  }
  const offered = availableLayers(capabilities.value, version.value, dimension.value);
  layers.value = layers.value.filter((kind) => offered.includes(kind));
  if (!layers.value.length) layers.value = offered.slice(0, 1);
  world.value = { version: version.value, seed: seed.value, dimension: dimension.value };
  cursor.value = null;
}

async function loadCapabilities() {
  if (capabilitiesLoaded.value) return;
  try {
    capabilities.value = await seedVersions();
    capabilitiesLoaded.value = true;
    if (activeSave.value) {
      const saveVer = activeSave.value.world.version;
      const match = capabilities.value.find(
        (entry) => entry.version === saveVer || entry.label === saveVer,
      );
      needsVersion.value = !match;
      if (match) applyVersion(match.version);
      return;
    }
    const preferred =
      capabilities.value.find((candidate) => candidate.version === version.value) ??
      capabilities.value.at(-1);
    if (!preferred) return;
    version.value = preferred.version;
    if (!preferred.structures.some((group) => group.dimension === dimension.value)) {
      dimension.value = preferred.structures[0]?.dimension ?? "overworld";
    }
    const offered = availableLayers(capabilities.value, version.value, dimension.value);
    layers.value = layers.value.filter((kind) => offered.includes(kind));
    if (!layers.value.length) layers.value = offered.slice(0, 1);
    world.value = { version: version.value, seed: seed.value, dimension: dimension.value };
  } catch {
    invalid.value = "seedMap.versionsFailed";
  }
}

function onDimensionChange(event: Event) {
  switchDimension((event.target as HTMLSelectElement).value as SeedDimension);
}

const visible = computed(() => tilesInView(v.value, mode.value === "saved" ? SAVED_MAX_ZOOM : 12));
const predictedVisible = computed(() => (mode.value === "predicted" ? visible.value : []));
const savedVisible = computed(() => (mode.value === "saved" ? visible.value : []));
const activeLayers = computed(() => (mode.value === "predicted" ? layers.value : []));

const predictedMap = useMapData(world, predictedVisible, activeLayers, v);

const savedTarget = computed<SavedWorldTarget | null>(() =>
  mode.value === "saved" && activeSave.value
    ? {
        instance: activeSave.value.instance,
        world: activeSave.value.world.dir,
        dimension: dimension.value,
      }
    : null,
);
const savedMap = useSavedMapData(savedTarget, savedVisible);

watch(
  () => savedMap.bounds.value,
  (b) => {
    if (!pendingAutoCenter.value || !b) return;
    pendingAutoCenter.value = false;
    if (b.chunk_bounds) {
      const center = boundsCenter(b.chunk_bounds);
      v.value = { ...v.value, x: center.x, z: center.z };
    }
  },
);

function jumpToGenerated() {
  const b = savedMap.bounds.value?.chunk_bounds;
  if (!b) return;
  const center = boundsCenter(b);
  v.value = { ...v.value, x: center.x, z: center.z };
  cursor.value = null;
}

function refreshSave() {
  savedMap.refresh();
}

const savedWorldTitle = computed(() => {
  if (!activeSave.value) return "";
  const w = activeSave.value.world;
  const worldLabel = w.name || w.dir;
  return activeSave.value.instanceName
    ? `${activeSave.value.instanceName} / ${worldLabel}`
    : worldLabel;
});

const activeUrls = computed(() => (mode.value === "saved" ? savedMap.urls : predictedMap.urls));
const activePlaceholders = computed(
  () =>
    (mode.value === "saved" ? savedMap.placeholders.value : predictedMap.placeholders?.value) ?? [],
);
const activeMarkers = computed(() => (mode.value === "saved" ? [] : predictedMap.markers.value));
const activeBusy = computed(() =>
  mode.value === "saved" ? savedMap.busy.value : predictedMap.busy.value,
);
const activeError = computed(() =>
  mode.value === "saved" ? savedMap.error.value : predictedMap.error.value,
);
function retryActive() {
  if (mode.value === "saved") savedMap.refresh();
  else predictedMap.retry();
}

const step = computed(() => 2 ** v.value.zoom);
const scaleLabel = computed(() =>
  step.value >= 1
    ? t("seedMap.scale", { n: step.value })
    : t("seedMap.scaleZoomed", { n: Math.round(1 / step.value) }),
);

function tileStyle(tile: SeedTile) {
  const factor = 2 ** tile.zoom;
  const size = (SIZE * factor) / step.value;
  return {
    ...pos(tile.x * SIZE * factor, tile.z * SIZE * factor),
    width: `${size}px`,
    height: `${size}px`,
  };
}
const pos = (x: number, z: number) => ({
  left: (x - v.value.x) / step.value + v.value.w / 2 + "px",
  top: (z - v.value.z) / step.value + v.value.h / 2 + "px",
});

const cursor = ref<{ x: number; z: number } | null>(null),
  invalid = ref("");
const selectedPinKey = ref(""),
  inspectingPin = ref(false);
const selectedPin = computed(() =>
  activeMarkers.value.find((pin) => pin.key === selectedPinKey.value),
);
const tabPin = computed(() => selectedPin.value?.key ?? activeMarkers.value[0]?.key);

function pinLabel(pin: Pin) {
  return t(pin.count > 1 ? "seedMap.cluster" : "seedMap.marker", {
    kind: t(`seedMap.layer.${pin.kind}`),
    n: pin.count,
    x: pin.chunk_x,
    z: pin.chunk_z,
  });
}
function focusPin(pin: Pin) {
  selectedPinKey.value = pin.key;
  inspectingPin.value = true;
}
// One tab stop for the whole overlay, even in a densely marked viewport.
function pinKey(e: KeyboardEvent) {
  if (e.key === "Escape") {
    map.value?.focus({ preventScroll: true });
  } else if (["ArrowLeft", "ArrowRight", "Home", "End"].includes(e.key)) {
    const pins = Array.from(map.value?.querySelectorAll<HTMLElement>(".pin") ?? []);
    if (!pins.length) return;
    const i = pins.indexOf(e.currentTarget as HTMLElement);
    const next =
      e.key === "Home"
        ? 0
        : e.key === "End"
          ? pins.length - 1
          : (i + (e.key === "ArrowLeft" ? -1 : 1) + pins.length) % pins.length;
    pins[next].focus({ preventScroll: true });
  } else return;
  e.preventDefault();
  e.stopPropagation();
}
function expandPin(pin: Pin) {
  if (pin.count <= 1) return;
  v.value = { ...v.value, x: pin.chunk_x * 16, z: pin.chunk_z * 16, zoom: v.value.zoom - 1 };
  map.value?.focus({ preventScroll: true });
}
function apply() {
  needsVersion.value = false;
  if (!seed.value.trim() || new TextEncoder().encode(seed.value).length > 1024) {
    invalid.value = "seedMap.badSeed";
    return;
  }
  invalid.value = "";
  setMode("predicted");
  world.value = { version: version.value, seed: seed.value, dimension: dimension.value };
  layers.value = layers.value.filter((k) => available.value.includes(k));
  cursor.value = null;
}
function jump() {
  const point = jumpPoint(jumpX.value, jumpZ.value);
  if (!point) {
    invalid.value = "seedMap.badPoint";
    return;
  }
  invalid.value = "";
  v.value = { ...v.value, ...point };
  cursor.value = null;
}
function origin() {
  jumpX.value = jumpZ.value = "0";
  jump();
}
function zoom(delta: number, x = v.value.w / 2, y = v.value.h / 2) {
  v.value = zoomAt(v.value, delta, x, y, minZoom.value, maxZoom.value);
  cursor.value = null;
}
function local(e: MouseEvent) {
  const rect = map.value!.getBoundingClientRect();
  return { x: e.clientX - rect.left, z: e.clientY - rect.top };
}
function wheel(e: WheelEvent) {
  if (!e.deltaY) return;
  const p = local(e);
  zoom(Math.sign(e.deltaY), p.x, p.z);
}
let drag: { id: number; x: number; z: number } | null = null;
function start(e: PointerEvent) {
  if (e.button !== 0 || drag) return;
  map.value!.focus({ preventScroll: true });
  map.value!.setPointerCapture(e.pointerId);
  drag = { id: e.pointerId, x: e.clientX, z: e.clientY };
}
function move(e: PointerEvent) {
  if (drag?.id === e.pointerId) {
    v.value = {
      ...v.value,
      x: clamp(v.value.x + (drag.x - e.clientX) * step.value),
      z: clamp(v.value.z + (drag.z - e.clientY) * step.value),
    };
    drag.x = e.clientX;
    drag.z = e.clientY;
  }
  const p = local(e);
  cursor.value = blockAt(v.value, p.x, p.z);
}
function end(e: PointerEvent) {
  if (drag?.id === e.pointerId) drag = null;
}
function key(e: KeyboardEvent) {
  const dirs: Record<string, [number, number]> = {
    ArrowLeft: [-1, 0],
    ArrowRight: [1, 0],
    ArrowUp: [0, -1],
    ArrowDown: [0, 1],
  };
  if (e.key === "+" || e.key === "=") zoom(-1);
  else if (e.key === "-") zoom(1);
  else if (dirs[e.key]) {
    const [dx, dz] = dirs[e.key];
    v.value = {
      ...v.value,
      x: clamp(v.value.x + dx * 64 * step.value),
      z: clamp(v.value.z + dz * 64 * step.value),
    };
    cursor.value = null;
  } else return;
  e.preventDefault();
}
let observer: ResizeObserver | undefined;
let measureMap: (() => void) | undefined;
onMounted(() => {
  void loadCapabilities();
  const el = map.value!;
  measureMap = () => {
    if (!el.clientWidth || !el.clientHeight) return;
    if (v.value.w === el.clientWidth && v.value.h === el.clientHeight) return;
    v.value = { ...v.value, w: el.clientWidth, h: el.clientHeight };
  };
  observer = new ResizeObserver(measureMap);
  observer.observe(el);
  measureMap();
});
onActivated(() => {
  measureMap?.();
});
onBeforeUnmount(() => observer?.disconnect());
</script>
<template>
  <section class="seed-page">
    <header>
      <h1 class="page-title">{{ t("seedMap.title") }}</h1>
      <p>
        {{ t("seedMap.subtitle") }} ·
        {{ mode === "saved" ? t("seedMap.savedSubtitle") : t("seedMap.predicted") }}
      </p>
    </header>
    <SeedSavePicker @select="selectSave" />
    <div v-if="activeSave" class="mode-bar" role="group" :aria-label="t('seedMap.modeLabel')">
      <div class="mode-switch">
        <button
          type="button"
          :class="{ active: mode === 'saved' }"
          :aria-pressed="mode === 'saved'"
          @click="setMode('saved')"
        >
          {{ t("seedMap.modeSaved") }}
        </button>
        <button
          type="button"
          :class="{ active: mode === 'predicted' }"
          :aria-pressed="mode === 'predicted'"
          @click="setMode('predicted')"
        >
          {{ t("seedMap.modePredicted") }}
        </button>
      </div>
      <span class="saved-target">{{ t("seedMap.savedTarget", { world: savedWorldTitle }) }}</span>
      <template v-if="mode === 'saved'">
        <button
          type="button"
          :disabled="!savedMap.bounds.value?.chunk_bounds"
          @click="jumpToGenerated"
        >
          {{ t("seedMap.jumpToGenerated") }}
        </button>
        <button type="button" @click="refreshSave">{{ t("seedMap.refreshSave") }}</button>
      </template>
    </div>
    <p v-if="needsVersion && mode === 'predicted'" class="tip" role="status">
      {{ t("seedMap.saveVersionUnknown") }}
    </p>
    <form class="bar" @submit.prevent="apply">
      <label class="seed-input"
        >{{ t("seedMap.seed")
        }}<input
          v-model="seed"
          :disabled="mode === 'saved'"
          maxlength="1024"
          spellcheck="false"
          autocomplete="off" /></label
      ><label
        >{{ t("seedMap.version")
        }}<select :disabled="mode === 'saved'" :value="version" @change="onVersionChange">
          <option v-for="cap in capabilities" :key="cap.version" :value="cap.version">
            {{ cap.label }}
          </option>
        </select></label
      ><label
        >{{ t("seedMap.dimension")
        }}<select
          :disabled="needsVersion && mode === 'predicted'"
          :value="dimension"
          @change="onDimensionChange"
        >
          <option v-for="value in dimensions" :key="value" :value="value">
            {{ dimensionLabel(value) }}
          </option>
        </select></label
      ><button v-if="mode === 'predicted'" class="primary" type="submit">
        {{ t("seedMap.apply") }}
      </button>
    </form>
    <div class="map-shell" :class="{ 'saved-shell': mode === 'saved' }">
      <div
        ref="map"
        class="map"
        :class="{ 'saved-mode': mode === 'saved' }"
        tabindex="0"
        role="region"
        :aria-label="t('seedMap.title')"
        @pointerdown="start"
        @pointermove="move"
        @pointerup="end"
        @pointercancel="end"
        @lostpointercapture="end"
        @pointerleave="cursor = null"
        @wheel.prevent="wheel"
        @keydown="key"
      >
        <template v-for="p in activePlaceholders" :key="'ph/' + tileKey(p.tile)">
          <img
            :src="p.url"
            alt=""
            draggable="false"
            class="tile placeholder"
            :style="tileStyle(p.tile)"
          />
        </template>
        <template v-for="tile in visible" :key="tileKey(tile)">
          <img
            v-if="activeUrls.has(tileKey(tile))"
            :src="activeUrls.get(tileKey(tile))"
            alt=""
            draggable="false"
            class="tile"
            :style="tileStyle(tile)"
          />
        </template>
        <component
          :is="m.count > 1 ? 'button' : 'span'"
          v-for="m in activeMarkers"
          :key="m.key"
          :type="m.count > 1 ? 'button' : undefined"
          :role="m.count === 1 ? 'img' : undefined"
          class="pin"
          :class="{ cluster: m.count > 1 }"
          :tabindex="m.key === tabPin ? 0 : -1"
          :data-kind="m.kind"
          :style="pos(m.chunk_x * 16, m.chunk_z * 16)"
          :title="pinLabel(m)"
          :aria-label="pinLabel(m)"
          @focus="focusPin(m)"
          @blur="inspectingPin = false"
          @keydown="pinKey"
          @pointerdown="m.count > 1 && $event.stopPropagation()"
          @click="expandPin(m)"
        >
          <StructureIcon :kind="m.kind" /><span
            v-if="m.count > 1"
            class="cluster-count"
            aria-hidden="true"
            >×{{ m.count }}</span
          >
        </component>
        <span class="cross" aria-hidden="true">+</span>
      </div>
      <div class="zoom">
        <button
          type="button"
          :disabled="v.zoom <= minZoom"
          :aria-label="t('seedMap.zoomIn')"
          :title="t('seedMap.zoomIn')"
          @click="zoom(-1)"
        >
          +</button
        ><button
          type="button"
          :disabled="v.zoom >= maxZoom"
          :aria-label="t('seedMap.zoomOut')"
          :title="t('seedMap.zoomOut')"
          @click="zoom(1)"
        >
          −
        </button>
      </div>
      <div class="badges">
        <span v-if="mode === 'saved'" class="badge saved-pill">{{ t("seedMap.savedBadge") }}</span>
        <span v-if="activeBusy" class="badge" role="status">{{ t("seedMap.working") }}</span>
      </div>
    </div>
    <div v-if="mode === 'saved'" class="saved-legend">
      <span class="legend-item"
        ><i class="swatch generated" aria-hidden="true" />{{
          t("seedMap.savedGeneratedLegend")
        }}</span
      >
      <span class="legend-item"
        ><i class="swatch ungenerated" aria-hidden="true" />{{
          t("seedMap.savedUngeneratedLegend")
        }}</span
      >
      <span v-if="savedMap.bounds.value" class="saved-stats">{{
        t("seedMap.savedStats", {
          chunks: savedMap.bounds.value.allocated_chunks,
          regions: savedMap.bounds.value.region_files,
        })
      }}</span>
    </div>
    <p
      v-if="
        mode === 'saved' && savedMap.bounds.value && savedMap.bounds.value.allocated_chunks === 0
      "
      class="tip"
      role="status"
    >
      {{ t("seedMap.savedDimensionEmpty") }}
    </p>
    <div class="readout">
      <b>{{ t("seedMap.center") }}: X {{ Math.floor(v.x) }} · Z {{ Math.floor(v.z) }}</b
      ><span v-if="cursor"
        >{{ t("seedMap.pointer") }}: X {{ Math.floor(cursor.x) }} · Z
        {{ Math.floor(cursor.z) }}</span
      ><span>{{ scaleLabel }}</span>
    </div>
    <p v-if="inspectingPin && selectedPin" class="pin-info">{{ pinLabel(selectedPin) }}</p>
    <form class="bar jump" @submit.prevent="jump">
      <label>X<input v-model="jumpX" inputmode="text" aria-label="X" /></label
      ><label>Z<input v-model="jumpZ" inputmode="text" aria-label="Z" /></label
      ><button type="submit">{{ t("seedMap.jump") }}</button
      ><button type="button" @click="origin">{{ t("seedMap.origin") }}</button>
    </form>
    <fieldset v-if="mode === 'predicted' && available.length">
      <legend>{{ t("seedMap.layers") }}</legend>
      <label v-for="k in available" :key="k"
        ><input v-model="layers" type="checkbox" :value="k" /><StructureIcon :kind="k" />
        {{ t(`seedMap.layer.${k}`) }}</label
      >
    </fieldset>
    <p v-if="mode === 'predicted' && dimension !== 'overworld'" class="tip">
      {{ t("seedMap.dimensionSlice") }}
    </p>
    <p v-if="v.w && !visible.length && dimension === 'overworld'">{{ t("seedMap.edge") }}</p>
    <p v-if="mode === 'predicted' && predictedMap.partial.value" class="tip">
      {{ t("seedMap.partial") }}
    </p>
    <p class="tip">{{ t("seedMap.hint") }}</p>
    <p v-if="invalid" role="alert">{{ t(invalid) }}</p>
    <p v-if="activeError" role="alert">
      {{ formatError(activeError) }} <button @click="retryActive">{{ t("seedMap.retry") }}</button>
    </p>
  </section>
</template>
<style scoped>
.seed-page {
  display: grid;
  gap: 12px;
  max-width: 1440px;
  color: var(--tmcl-text);
}
h1,
p {
  margin: 0;
}
header p,
.tip,
.readout,
.saved-legend {
  color: var(--tmcl-text-secondary);
}
.bar,
.readout,
.mode-bar,
.saved-legend {
  display: flex;
  align-items: flex-end;
  flex-wrap: wrap;
  gap: 8px 14px;
}
.mode-bar {
  align-items: center;
  padding: 6px 10px;
  border: 1px solid var(--tmcl-stroke);
  border-radius: 7px;
  background: var(--tmcl-card, Canvas);
}
.mode-switch {
  display: inline-flex;
  border: 1px solid var(--tmcl-stroke);
  border-radius: 6px;
  overflow: hidden;
}
.mode-switch button {
  border: none;
  border-radius: 0;
}
.mode-switch button.active {
  background: var(--tmcl-accent, Highlight);
  color: #fff;
  font-weight: 600;
}
.saved-target {
  font-size: 13px;
  color: var(--tmcl-text-secondary);
  margin-right: auto;
}
.bar label {
  display: grid;
  gap: 3px;
}
.seed-input {
  flex: 1;
  min-width: 150px;
}
.jump input {
  width: 100px;
}
.bar input,
select,
button {
  box-sizing: border-box;
  font: inherit;
  color: inherit;
  border: 1px solid var(--tmcl-stroke);
  background: var(--tmcl-card, Canvas);
  border-radius: 5px;
  padding: 4px 9px;
  min-height: 30px;
}
select option {
  background: Canvas;
  color: CanvasText;
}
button {
  cursor: pointer;
}
button:hover {
  background: var(--tmcl-subtle);
}
button:disabled {
  opacity: 0.45;
  cursor: default;
}
.primary {
  font-weight: 600;
}
.map-shell {
  position: relative;
  border: 1px solid var(--tmcl-stroke);
  border-radius: 9px;
  overflow: hidden;
}
.map-shell.saved-shell {
  border-color: var(--tmcl-accent, var(--tmcl-stroke));
}
.map {
  isolation: isolate;
  height: clamp(260px, 47vh, 600px);
  position: relative;
  overflow: hidden;
  touch-action: none;
  user-select: none;
  cursor: grab;
  background: repeating-conic-gradient(#293139 0 25%, #303942 0 50%) 0 0/24px 24px;
}
/* Diagonal hatch unambiguously marks ungenerated chunks (alpha = 0) vs generated terrain. */
.map.saved-mode {
  background: repeating-linear-gradient(135deg, #1a222b 0 10px, #242f3b 10px 20px);
}
.map:active {
  cursor: grabbing;
}
.map:focus-visible {
  outline: 2px solid Highlight;
  outline-offset: -3px;
}
.tile,
.pin {
  position: absolute;
}
/* Scaled previous zoom level shown until the new one finishes loading. */
.tile.placeholder {
  opacity: 0.55;
}
.tile {
  width: 256px;
  height: 256px;
  pointer-events: none;
  image-rendering: pixelated;
}
/* The icon center is the chunk anchor. The badge is out of flow so its
   digit count never shifts the glyph off that coordinate. */
.pin,
.pin.cluster {
  box-sizing: border-box;
  width: 28px;
  height: 28px;
  min-height: 0;
  padding: 0;
  display: grid;
  place-items: center;
  z-index: 1;
  transform: translate(-50%, -50%);
  background: #25333b;
  border: 1px solid #fff4d8;
  border-radius: 4px;
  box-shadow:
    0 0 0 1px #222d35,
    0 1px 3px #0009;
}
.pin.cluster {
  cursor: zoom-in;
}
.cluster-count {
  position: absolute;
  left: calc(100% - 3px);
  bottom: -2px;
  padding: 1px 3px;
  border-radius: 3px;
  background: #15212b;
  border: 1px solid #fff4d8;
  color: white;
  font: 700 10px/13px sans-serif;
  white-space: nowrap;
}
.pin:hover,
.pin:focus-visible {
  z-index: 2;
}
.pin:focus-visible {
  outline: 2px solid #fff;
  outline-offset: 2px;
  box-shadow: 0 0 0 5px #15212b;
}
.pin-info {
  font-size: 13px;
  color: var(--tmcl-text);
}
.cross {
  position: absolute;
  top: 50%;
  left: 50%;
  transform: translate(-50%, -50%);
  color: white;
  text-shadow:
    0 0 2px black,
    0 0 3px black;
  pointer-events: none;
}
.zoom,
.badges {
  position: absolute;
  top: 9px;
}
.zoom {
  right: 9px;
  display: flex;
  gap: 3px;
}
.badges {
  left: 9px;
  display: flex;
  gap: 6px;
  pointer-events: none;
}
.zoom button,
.badge {
  background: #19232de6;
  color: white;
}
.badge {
  padding: 3px 8px;
  border-radius: 4px;
  font-size: 12px;
}
.badge.saved-pill {
  border: 1px solid #7fc29b80;
  color: #d8f8e3;
}
.saved-legend {
  align-items: center;
  font-size: 13px;
}
.legend-item {
  display: inline-flex;
  align-items: center;
  gap: 6px;
}
.swatch {
  display: inline-block;
  width: 14px;
  height: 14px;
  border-radius: 3px;
  border: 1px solid var(--tmcl-stroke);
}
.swatch.generated {
  background: linear-gradient(135deg, #7db046 0 55%, #4076d6 55% 100%);
}
.swatch.ungenerated {
  background: repeating-linear-gradient(135deg, #1a222b 0 4px, #2b3847 4px 8px);
}
.saved-stats {
  margin-left: auto;
  font-variant-numeric: tabular-nums;
}
.readout {
  font-variant-numeric: tabular-nums;
  align-items: center;
}
.readout span:last-child {
  margin-left: auto;
}
fieldset {
  margin: 0;
  border: 1px solid var(--tmcl-stroke);
  border-radius: 6px;
}
fieldset label {
  display: inline-flex;
  align-items: center;
  gap: 3px;
  margin: 3px 12px 3px 0;
}
fieldset .structure-icon {
  box-sizing: content-box;
  padding: 1px;
  border-radius: 3px;
  background: #25333b;
  border: 1px solid #fff4d8;
  box-shadow: 0 0 0 1px #222d35;
}
</style>
